use rv_core::IoError;
use std::{
    ffi::{OsStr, OsString},
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Clone, Copy)]
pub struct ExpansionShell<'a> {
    /// Vimのshell設定。実行時にUnixの規則で実行ファイルと引数へ分解する。
    pub program: &'a Path,
    pub command_flag: &'a OsStr,
    pub xquote: &'a OsStr,
    pub xescape: &'a OsStr,
}
impl<'a> From<&'a Path> for ExpansionShell<'a> {
    fn from(program: &'a Path) -> Self {
        Self {
            program,
            command_flag: OsStr::new("-c"),
            xquote: OsStr::new(""),
            xescape: OsStr::new(""),
        }
    }
}

pub(super) enum ExpandedPaths {
    Paths(Vec<PathBuf>),
    Literal(PathBuf),
    Skipped,
    Warned {
        paths: Vec<PathBuf>,
        warning: IoError,
    },
}
impl ExpandedPaths {
    fn into_legacy(self) -> Result<Option<Vec<PathBuf>>, IoError> {
        match self {
            Self::Paths(paths) => Ok(Some(paths)),
            Self::Literal(path) => Ok(Some(vec![path])),
            Self::Skipped => Ok(None),
            Self::Warned { warning, .. } => Err(warning),
        }
    }
}

/// Vimの通常glob相当（不存在を除外）。順序と重複はシェルの結果を保つ。
pub fn shell_expand_paths(
    pattern: &Path,
    cwd: &Path,
    shell: &Path,
    keep_dollar: bool,
) -> Result<Vec<PathBuf>, IoError> {
    expand_filename_candidates(pattern, cwd, shell, keep_dollar, false)
}

pub fn expand_filename_candidates(
    pattern: &Path,
    cwd: &Path,
    shell: &Path,
    keep_dollar: bool,
    allow_missing: bool,
) -> Result<Vec<PathBuf>, IoError> {
    expand_filename_candidates_controlled(
        pattern,
        cwd,
        shell,
        keep_dollar,
        allow_missing,
        super::process::ExpansionControl::default(),
    )
}

pub fn expand_filename_candidates_controlled(
    pattern: &Path,
    cwd: &Path,
    shell: &Path,
    keep_dollar: bool,
    allow_missing: bool,
    control: super::process::ExpansionControl<'_>,
) -> Result<Vec<PathBuf>, IoError> {
    expand_filename_candidates_for_ex(
        pattern,
        cwd,
        shell.into(),
        keep_dollar,
        allow_missing,
        control,
        ExpansionMode::Strict,
    )
    .and_then(ExpandedPaths::into_legacy)
    .map(|paths| paths.expect("non-silent expansion"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ExpansionMode {
    Strict,
    Ex,
    Completion,
}
impl From<bool> for ExpansionMode {
    fn from(silent_backtick: bool) -> Self {
        if silent_backtick {
            Self::Ex
        } else {
            Self::Strict
        }
    }
}

pub(super) fn expand_filename_candidates_for_ex(
    pattern: &Path,
    cwd: &Path,
    shell: ExpansionShell<'_>,
    keep_dollar: bool,
    allow_missing: bool,
    control: super::process::ExpansionControl<'_>,
    mode: ExpansionMode,
) -> Result<ExpandedPaths, IoError> {
    let silent_backtick = mode == ExpansionMode::Ex;
    let deadline = control.start();
    deadline.check()?;
    if matches!(
        super::filename::prepare_filename_pattern(pattern, |_| None)?,
        super::filename::EnvironmentExpansion::Internal(_)
    ) {
        let paths = super::glob::glob_paths_controlled(pattern, cwd, deadline.remaining()?)?;
        deadline.check()?;
        return Ok(if paths.is_empty() && allow_missing {
            ExpandedPaths::Literal(literal_pattern(pattern))
        } else {
            ExpandedPaths::Paths(paths)
        });
    }
    let bytes = pattern.as_os_str().as_bytes();
    let backtick = bytes.len() > 2 && bytes.starts_with(b"`") && bytes.ends_with(b"`");
    if shell.program.as_os_str().is_empty() {
        let warning = IoError("shell設定が空です".into());
        if silent_backtick && allow_missing && !backtick {
            return Ok(ExpandedPaths::Warned {
                paths: vec![literal_pattern(pattern)],
                warning,
            });
        }
        return Err(warning);
    }
    let shell_name = shell
        .program
        .file_name()
        .unwrap_or(OsStr::new(""))
        .as_bytes();
    if backtick && bytes.get(1) == Some(&b'=') {
        return Err(IoError("式展開は未対応です".into()));
    }
    let zsh = shell_name.ends_with(b"zsh");
    if shell_name.ends_with(b"csh") {
        return Err(IoError("このシェルのglob出力形式は未対応です".into()));
    }
    let mut script = if backtick {
        b"(".to_vec()
    } else if zsh {
        b"print -N ".to_vec()
    } else {
        b"vimglob() { while [ $# -ge 1 ]; do echo \"$1\"; shift; done }; vimglob ".to_vec()
    };
    let pattern_start = script.len();
    if backtick {
        script.extend_from_slice(&bytes[1..bytes.len() - 1]);
        script.push(b')');
    } else {
        let special = b"\t \"&'$;<>()\\|";
        let mut in_tick = false;
        let mut at = 0;
        while at < bytes.len() {
            let mut c = bytes[at];
            if c == b'`' {
                in_tick = !in_tick;
            } else if c == b'\\' && at + 1 < bytes.len() {
                at += 1;
                c = bytes[at];
                if in_tick || special.contains(&c) || c == b'`' {
                    script.push(b'\\');
                }
            } else if !in_tick && (!keep_dollar || c != b'$') && special.contains(&c) {
                script.push(b'\\');
            }
            script.push(c);
            at += 1;
        }
    }
    let temporary = if shell.xquote.is_empty() {
        None
    } else {
        Some(
            tempfile::Builder::new()
                .prefix("v")
                .tempdir()
                .map_err(|error| IoError(error.to_string()))?,
        )
    };
    let output_path = temporary
        .as_ref()
        .map(|directory| directory.path().join("0"));
    if let Some(path) = &output_path {
        let mut redirected = Vec::new();
        if backtick {
            redirected.extend_from_slice(&script);
            redirected.push(b'>');
            redirected.extend_from_slice(path.as_os_str().as_bytes());
        } else {
            redirected.extend_from_slice(&script[..pattern_start]);
            redirected.push(b'>');
            redirected.extend_from_slice(path.as_os_str().as_bytes());
            redirected.push(b' ');
            redirected.extend_from_slice(&script[pattern_start..]);
        }
        script = wrap_shell_script(&redirected, shell.xquote, shell.xescape);
    }
    let mut command = command_from_script(
        shell,
        OsStr::from_bytes(&script),
        cwd,
        (zsh && !backtick).then_some(OsStr::new("-G")),
    )?;
    command.stdin(Stdio::null());
    let remaining = deadline.remaining()?;
    let mut output = match super::process::run_expansion_process_inner(
        &mut command,
        remaining.timeout,
        remaining.cancelled,
    ) {
        Ok(output) => output,
        Err(super::process::ExpansionProcessError::Spawn(_)) if allow_missing && !backtick => {
            deadline.check()?;
            return Ok(ExpandedPaths::Literal(literal_pattern(pattern)));
        }
        Err(super::process::ExpansionProcessError::Spawn(_)) if backtick && silent_backtick => {
            deadline.check()?;
            return Ok(ExpandedPaths::Skipped);
        }
        Err(error) => return Err(error.into_io()),
    };
    if !output.status.success() {
        deadline.check()?;
        if mode == ExpansionMode::Completion {
            return Ok(ExpandedPaths::Paths(Vec::new()));
        }
        if backtick && silent_backtick {
            return Ok(ExpandedPaths::Skipped);
        }
        if allow_missing && !backtick {
            return Ok(ExpandedPaths::Literal(literal_pattern(pattern)));
        }
        return Err(IoError(format!(
            "ファイル名展開のシェルが失敗しました: {}",
            output.status
        )));
    }
    if let Some(path) = &output_path {
        deadline.check()?;
        output.stdout = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && allow_missing => {
                return Ok(ExpandedPaths::Literal(literal_pattern(pattern)));
            }
            Err(error) => return Err(IoError(error.to_string())),
        };
    }
    let nul = zsh && !backtick && output.stdout.contains(&0);
    let mut paths = Vec::new();
    let separator = if nul { 0 } else { b'\n' };
    let bytes = output
        .stdout
        .strip_suffix(&[separator])
        .unwrap_or(&output.stdout);
    for row in bytes.split(|&b| b == separator) {
        deadline.check()?;
        let row = if nul { row } else { row.trim_ascii_start() };
        if row.is_empty() && !allow_missing {
            continue;
        }
        let mut path = PathBuf::from(OsString::from_vec(row.to_vec()));
        if !allow_missing && !cwd.join(&path).exists() {
            continue;
        }
        if !row.is_empty() && cwd.join(&path).is_dir() && !row.ends_with(b"/") {
            path.as_mut_os_string().push("/");
        }
        paths.push(path);
    }
    deadline.check()?;
    if allow_missing {
        let literal = literal_pattern(pattern);
        if output.stdout.is_empty()
            || (!backtick
                && paths.as_slice() == [literal.as_path()]
                && !cwd.join(&literal).exists())
        {
            return Ok(ExpandedPaths::Literal(literal));
        }
    }
    Ok(ExpandedPaths::Paths(paths))
}

pub(super) fn literal_pattern(pattern: &Path) -> PathBuf {
    let bytes = pattern.as_os_str().as_bytes();
    let mut literal = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'\\' && at + 1 < bytes.len() {
            at += 1;
        }
        literal.push(bytes[at]);
        at += 1;
    }
    OsString::from_vec(literal).into()
}

pub(super) fn expand_tilde_login(
    login: &OsStr,
    cwd: &Path,
    shell: ExpansionShell<'_>,
    control: super::ExpansionControl<'_>,
) -> Result<Option<OsString>, IoError> {
    let deadline = control.start();
    deadline.check()?;
    // A login can include extra bytes when 'isfname' is customized. A
    // filename modifier must not turn them into shell source.
    if shell.program.as_os_str().is_empty()
        || login
            .as_bytes()
            .iter()
            .any(|&byte| byte.is_ascii_control() || matches!(byte, b'`' | b'\\'))
    {
        return Ok(None);
    }
    let mut pattern = OsString::from("~");
    pattern.push(login);
    let expanded = expand_filename_candidates_for_ex(
        Path::new(&pattern),
        cwd,
        shell,
        false,
        false,
        deadline.remaining()?,
        ExpansionMode::Completion,
    );
    deadline.check()?;
    Ok(match expanded {
        Ok(ExpandedPaths::Paths(paths)) if paths.len() == 1 => {
            paths.into_iter().next().map(PathBuf::into_os_string)
        }
        _ => None,
    })
}

pub fn single_filename(mut candidates: Vec<PathBuf>) -> Result<PathBuf, IoError> {
    if candidates.len() != 1 {
        return Err(IoError(
            if candidates.is_empty() {
                "ファイル名が見つかりません"
            } else {
                "ファイル名が複数に展開されました"
            }
            .into(),
        ));
    }
    let path = candidates.pop().expect("one filename");
    if path.as_os_str().is_empty() {
        return Err(IoError("ファイル名の展開結果が空です".into()));
    }
    Ok(path)
}

/// `:!`用のshell/shcf/shq/sxq/sxeをargvへ組み立てる。端末とstdioは呼出側が所有する。
pub fn prepare_shell_command(
    shell: ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    cwd: &Path,
) -> Result<Command, IoError> {
    let quoted = quote_shell_script(shellquote, script);
    let wrapped = wrap_shell_script(&quoted, shell.xquote, shell.xescape);
    command_from_script(shell, OsStr::from_bytes(&wrapped), cwd, None)
}

pub(crate) fn quote_shell_script(shellquote: &OsStr, script: &OsStr) -> Vec<u8> {
    [
        shellquote.as_bytes(),
        script.as_bytes(),
        shellquote.as_bytes(),
    ]
    .concat()
}

fn command_from_script(
    shell: ExpansionShell<'_>,
    script: &OsStr,
    cwd: &Path,
    extra_argument: Option<&OsStr>,
) -> Result<Command, IoError> {
    if shell.program.as_os_str().is_empty() {
        return Err(IoError(rv_engine::EMPTY_SHELL_DIAGNOSTIC.into()));
    }
    let mut argv = shell_option_words(shell.program.as_os_str());
    if let Some(argument) = extra_argument {
        argv.push(argument.into());
    }
    let flags = shell.command_flag.as_bytes();
    let mut at = 0;
    while at < flags.len() {
        let end = flags[at..]
            .iter()
            .position(|byte| matches!(byte, b' ' | b'\t'))
            .map_or(flags.len(), |offset| at + offset);
        argv.push(OsString::from_vec(flags[at..end].to_vec()));
        at = end;
        while at < flags.len() && matches!(flags[at], b' ' | b'\t') {
            at += 1;
        }
    }
    argv.push(script.into());
    let (program, arguments) = argv.split_first().expect("script argument");
    let mut command = Command::new(program);
    command.args(arguments).current_dir(cwd);
    Ok(command)
}

fn shell_option_words(value: &OsStr) -> Vec<OsString> {
    let bytes = value.as_bytes();
    let mut words = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        while at < bytes.len() && matches!(bytes[at], b' ' | b'\t') {
            at += 1;
        }
        if at == bytes.len() {
            break;
        }
        let mut word = Vec::new();
        let mut quoted = false;
        while at < bytes.len() && (quoted || !matches!(bytes[at], b' ' | b'\t')) {
            if bytes[at] == b'"' {
                quoted = !quoted;
            } else {
                if bytes[at] == b'\\' && at + 1 < bytes.len() {
                    at += 1;
                }
                word.push(bytes[at]);
            }
            at += 1;
        }
        words.push(OsString::from_vec(word));
    }
    words
}

fn wrap_shell_script(script: &[u8], quote: &OsStr, escape: &OsStr) -> Vec<u8> {
    let quote = quote.as_bytes();
    if quote.is_empty() {
        return script.to_vec();
    }
    let mut result = quote.to_vec();
    if quote.starts_with(b"(") && !escape.is_empty() {
        let escape = rv_core::ByteText::from_bytes(escape.as_bytes());
        let escaped: Vec<_> = escape
            .as_str()
            .char_indices()
            .filter_map(|(at, c)| {
                escape.raw_byte_at(at).map_or(Some(c as u32), |byte| {
                    byte.is_ascii().then_some(u32::from(byte))
                })
            })
            .collect();
        let script = rv_core::ByteText::from_bytes(script);
        for (at, c) in script.as_str().char_indices() {
            if let Some(byte) = script.raw_byte_at(at) {
                if escaped.contains(&u32::from(byte)) {
                    result.push(b'^');
                }
                result.push(byte);
            } else {
                if c.is_ascii() && escaped.contains(&(c as u32)) {
                    result.push(b'^');
                }
                result.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
            }
        }
    } else {
        result.extend_from_slice(script);
    }
    result.extend_from_slice(if quote.starts_with(b"(") {
        b")"
    } else if quote.starts_with(b"\"(") {
        b")\""
    } else {
        quote
    });
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shell_words_preserve_native_quotes_escapes_and_raw_bytes() {
        for (input, expected) in [
            (
                b" \t/bin/sh \t-e ".as_slice(),
                vec![b"/bin/sh".as_slice(), b"-e".as_slice()],
            ),
            (
                b"\"/path with space/sh\" -e",
                vec![b"/path with space/sh".as_slice(), b"-e".as_slice()],
            ),
            (
                b"sh a\\ b \"c d\" '' \\\"x\\\"",
                vec![
                    b"sh".as_slice(),
                    b"a b".as_slice(),
                    b"c d".as_slice(),
                    b"''".as_slice(),
                    b"\"x\"".as_slice(),
                ],
            ),
            (
                b"sh \"unclosed arg",
                vec![b"sh".as_slice(), b"unclosed arg".as_slice()],
            ),
            (b"\"\"", vec![b"".as_slice()]),
            (b" \t", vec![]),
            (b"sh a\\", vec![b"sh".as_slice(), b"a\\".as_slice()]),
            (
                b"/raw-\xff \"a \xfe\"",
                vec![b"/raw-\xff".as_slice(), b"a \xfe".as_slice()],
            ),
            (
                b"sh 'a b'",
                vec![b"sh".as_slice(), b"'a".as_slice(), b"b'".as_slice()],
            ),
            (b"sh\n-e", vec![b"sh\n-e".as_slice()]),
        ] {
            let actual = shell_option_words(OsStr::from_bytes(input));
            assert_eq!(
                actual
                    .iter()
                    .map(|word| word.as_bytes())
                    .collect::<Vec<_>>(),
                expected,
                "{input:?}"
            );
        }
    }

    #[test]
    fn quote_wrapping_matches_unix_delimiters_and_single_byte_escape_rules() {
        for (quote, escape, script, expected) in [
            ("", "a", b"a".as_slice(), b"a".as_slice()),
            ("'", "a", b"a", b"'a'"),
            ("(", "a", b"a", b"(^a)"),
            ("\"(", "a", b"a", b"\"(a)\""),
            ("(abc", "", b"x", b"(abcx)"),
            ("(", "()éÿ", b"(\xc3\xa9 \xff)", b"(^(\xc3\xa9 ^\xff^))"),
        ] {
            assert_eq!(
                wrap_shell_script(script, OsStr::new(quote), OsStr::new(escape)),
                expected,
                "{quote}"
            );
        }
    }
}
