use rv_core::IoError;
use std::{
    ffi::{OsStr, OsString},
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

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
    let deadline = control.start();
    deadline.check()?;
    if matches!(
        super::filename::prepare_filename_pattern(pattern, |_| None)?,
        super::filename::EnvironmentExpansion::Internal(_)
    ) {
        let paths = super::glob::glob_paths_controlled(pattern, cwd, deadline.remaining()?)?;
        deadline.check()?;
        return Ok(if paths.is_empty() && allow_missing {
            vec![literal_pattern(pattern)]
        } else {
            paths
        });
    }
    let bytes = pattern.as_os_str().as_bytes();
    let shell_name = shell.file_name().unwrap_or(OsStr::new("")).as_bytes();
    let backtick = bytes.len() > 2 && bytes.starts_with(b"`") && bytes.ends_with(b"`");
    if backtick && bytes.get(1) == Some(&b'=') {
        return Err(IoError("式展開は未対応です".into()));
    }
    let zsh = shell_name.ends_with(b"zsh");
    if shell_name.ends_with(b"csh") || !shell_name.windows(2).any(|part| part == b"sh") {
        return Err(IoError("このシェルのglob出力形式は未対応です".into()));
    }
    let mut script = if backtick {
        b"(".to_vec()
    } else if zsh {
        b"print -N ".to_vec()
    } else {
        b"vimglob() { while [ $# -ge 1 ]; do echo \"$1\"; shift; done }; vimglob ".to_vec()
    };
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
    let mut command = Command::new(shell);
    if zsh && !backtick {
        command.arg("-G");
    }
    command
        .arg("-c")
        .arg(OsString::from_vec(script))
        .current_dir(cwd)
        .stdin(Stdio::null());
    let remaining = deadline.remaining()?;
    let output = super::process::run_expansion_process(
        &mut command,
        remaining.timeout,
        remaining.cancelled,
    )?;
    if !output.status.success() {
        return Err(IoError(format!(
            "ファイル名展開のシェルが失敗しました: {}",
            output.status
        )));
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
    if allow_missing && output.stdout.is_empty() {
        return Ok(vec![literal_pattern(pattern)]);
    }
    Ok(paths)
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
