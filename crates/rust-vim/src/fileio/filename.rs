use rv_core::IoError;
use rv_engine::FilenameModifierOptions;
use std::{
    ffi::{OsStr, OsString},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

/// :pの絶対化。ホーム展開後のパスと、要求時点の絶対cwdを受け取る。
/// 存在しない親の構成要素は保持し、プロセスのcwdを変更しない。
pub fn absolute_filename(path: &Path, cwd: &Path) -> PathBuf {
    directory_suffix(
        full_filename(path, cwd, has_dot_component(path), false),
        cwd,
    )
}

pub(super) fn absolute_write_filename(path: &Path) -> PathBuf {
    std::env::current_dir().map_or_else(
        |_| path.to_path_buf(),
        |cwd| full_filename(path, &cwd, true, false),
    )
}

fn has_dot_component(path: &Path) -> bool {
    path.as_os_str()
        .as_bytes()
        .split(|&b| b == b'/')
        .any(|part| part == b"." || part == b"..")
}

fn directory_suffix(mut result: PathBuf, cwd: &Path) -> PathBuf {
    if !result.as_os_str().as_bytes().ends_with(b"/") && cwd.join(&result).is_dir() {
        result.as_mut_os_string().push("/");
    }
    result
}

pub fn match_filename_alias(
    path: PathBuf,
    candidates: &[PathBuf],
    cwd: &Path,
    ignore_case: bool,
    same_file: bool,
) -> rv_engine::ResolvedFilename {
    use std::os::unix::fs::MetadataExt;

    let absolute = absolute_filename(&path, cwd);
    let requested = same_file
        .then(|| std::fs::metadata(&absolute).ok())
        .flatten();
    for candidate in candidates {
        let full = absolute_filename(candidate, cwd);
        if full == absolute
            || (ignore_case && rv_engine::filename_matches_ignore_case(&full, &absolute))
            || requested.as_ref().is_some_and(|requested| {
                std::fs::metadata(&full).is_ok_and(|known| {
                    (known.dev(), known.ino()) == (requested.dev(), requested.ino())
                })
            })
        {
            return rv_engine::ResolvedFilename {
                value: candidate.clone(),
                absolute: full,
            };
        }
    }
    rv_engine::ResolvedFilename {
        value: path,
        absolute,
    }
}

fn full_filename(path: &Path, cwd: &Path, force: bool, retain_tilde: bool) -> PathBuf {
    let bytes = path.as_os_str().as_bytes();
    let absolute = path.is_absolute() || retain_tilde && bytes.starts_with(b"~");
    let mut result = if absolute {
        path.to_path_buf()
    } else if bytes.is_empty() || bytes == b"." {
        cwd.to_path_buf()
    } else {
        cwd.join(path)
    };
    if (!absolute || force)
        && let Some(at) = bytes.iter().rposition(|&b| b == b'/').filter(|&at| at > 0)
    {
        let (parent, leaf) = if bytes.ends_with(b"/..") {
            (bytes, &b""[..])
        } else {
            (&bytes[..at], &bytes[at + 1..])
        };
        let parent = cwd.join(OsStr::from_bytes(parent));
        if let Ok(physical) = parent.canonicalize()
            && physical.is_dir()
        {
            result = physical;
            if !leaf.is_empty() && leaf != b"." {
                result.push(OsStr::from_bytes(leaf));
            }
        }
    }
    result
}

pub(super) fn expand_home(path: &Path, home: Option<&Path>) -> PathBuf {
    let bytes = path.as_os_str().as_bytes();
    if let Some(home) = home {
        if bytes == b"~" {
            return home.to_path_buf();
        }
        if let Some(tail) = bytes.strip_prefix(b"~/") {
            let mut name = home.as_os_str().to_os_string();
            name.push("/");
            name.push(OsStr::from_bytes(tail));
            return name.into();
        }
    }
    path.to_path_buf()
}

pub(super) fn home_relative(path: &Path, home: Option<&Path>) -> Option<PathBuf> {
    let home = home?.as_os_str().as_bytes();
    if home.is_empty() {
        return None;
    }
    let bytes = path.as_os_str().as_bytes();
    let tail = bytes.strip_prefix(home)?;
    if !tail.is_empty() && !tail.starts_with(b"/") {
        return None;
    }
    let mut result = std::ffi::OsString::from("~");
    result.push(OsStr::from_bytes(tail));
    Some(result.into())
}

/// I/Oを要する先頭の:pと、その後の:./:~/Linuxの:8を消費する。
///
/// `~`の展開に必要なshellは、Editorの`shell`/`shellcmdflag`ではなく環境の
/// `$SHELL`（未設定・空なら`/bin/sh`）と`-c`を使う。Editorのオプションに従う展開は
/// `path_modifiers_controlled`が行う。
pub fn path_modifiers(
    path: &Path,
    modifiers: &str,
    cwd: &Path,
    home: Option<&Path>,
) -> (PathBuf, usize) {
    path_modifiers_with(path, modifiers, cwd, home, |path| {
        let options = FilenameModifierOptions {
            shell: std::env::var_os("SHELL")
                .filter(|shell| !shell.is_empty())
                .map_or_else(|| "/bin/sh".into(), PathBuf::from),
            command_flag: "-c".into(),
            ..Default::default()
        };
        Ok(
            expand_modifier_home(path, cwd, home, &options, Default::default())
                .unwrap_or_else(|_| expand_home(path, home)),
        )
    })
    .expect("the default modifier expansion is infallible")
}

pub(super) fn path_modifiers_controlled(
    path: &Path,
    modifiers: &str,
    cwd: &Path,
    home: Option<&Path>,
    options: &FilenameModifierOptions,
    control: super::ExpansionControl<'_>,
) -> Result<(PathBuf, usize), IoError> {
    let deadline = control.start();
    deadline.check()?;
    path_modifiers_with(path, modifiers, cwd, home, |path| {
        expand_modifier_home(path, cwd, home, options, deadline.remaining()?)
    })
}

fn expand_modifier_home(
    path: &Path,
    cwd: &Path,
    home: Option<&Path>,
    options: &FilenameModifierOptions,
    control: super::ExpansionControl<'_>,
) -> Result<PathBuf, IoError> {
    super::option::expand_environment(
        path.as_os_str(),
        &options.identifiers,
        Some(&options.filename_characters),
        super::option::EnvironmentUse::Option,
        |name| {
            if name == "HOME" {
                home.map(|path| path.as_os_str().to_owned())
            } else {
                std::env::var_os(name)
            }
        },
        |name, control| {
            let deadline = control.start();
            if let Some(home) = super::option_user_home(name, deadline.remaining()?)? {
                return Ok(Some(home));
            }
            super::shell::expand_tilde_login(
                name,
                cwd,
                super::ExpansionShell {
                    program: &options.shell,
                    command_flag: &options.command_flag,
                    xquote: &options.shell_xquote,
                    xescape: &options.shell_xescape,
                },
                deadline.remaining()?,
            )
        },
        control,
    )
    .map(PathBuf::from)
}

fn path_modifiers_with(
    path: &Path,
    modifiers: &str,
    cwd: &Path,
    home: Option<&Path>,
    mut expand_tilde: impl FnMut(&Path) -> Result<PathBuf, IoError>,
) -> Result<(PathBuf, usize), IoError> {
    let mut value = path.to_path_buf();
    let mut used = 0;
    let mut full = false;
    let mut home_form = false;
    if modifiers.starts_with(":p") {
        if value.as_os_str().as_bytes().starts_with(b"~") {
            value = expand_tilde(&value)?;
        }
        value = directory_suffix(
            full_filename(&value, cwd, has_dot_component(&value), true),
            cwd,
        );
        used += 2;
        full = true;
    }
    while let Some(modifier) = modifiers
        .as_bytes()
        .get(used..used + 2)
        .filter(|pair| pair[0] == b':' && b".~8".contains(&pair[1]))
    {
        used += 2;
        if modifier[1] == b'8' {
            continue;
        }
        let candidate = if full || home_form {
            value.clone()
        } else if value.as_os_str().as_bytes().starts_with(b"~") {
            expand_tilde(&value)?
        } else {
            full_filename(&value, cwd, false, false)
        };
        full = false;
        if modifier[1] == b'.' {
            let base = if home_form {
                home_relative(cwd, home).unwrap_or_else(|| cwd.to_path_buf())
            } else {
                cwd.to_path_buf()
            };
            if let Some(tail) = candidate
                .as_os_str()
                .as_bytes()
                .strip_prefix(base.as_os_str().as_bytes())
                && tail.starts_with(b"/")
            {
                let first = tail.iter().position(|&b| b != b'/').unwrap_or(tail.len());
                value = PathBuf::from(OsStr::from_bytes(&tail[first..]));
            }
        } else if let Some(relative) = home_relative(&candidate, home).or_else(|| {
            candidate
                .as_os_str()
                .as_bytes()
                .starts_with(b"~")
                .then_some(candidate)
        }) {
            value = relative;
            home_form = true;
        }
    }
    Ok((value, used))
}

/// 修飾子を適用した値と、元の名前の絶対的な同一性を返す。
pub fn resolve_filename_modifiers(
    path: &Path,
    modifiers: &str,
    cwd: &Path,
    home: Option<&Path>,
) -> Result<rv_engine::ResolvedFilename, rv_core::IoError> {
    let (value, used) = path_modifiers(path, modifiers, cwd, home);
    modifier_reply(path, modifiers, cwd, home, value, used)
}

pub fn resolve_filename_modifiers_controlled(
    path: &Path,
    modifiers: &str,
    cwd: &Path,
    home: Option<&Path>,
    options: &FilenameModifierOptions,
    control: super::ExpansionControl<'_>,
) -> Result<rv_engine::ResolvedFilename, IoError> {
    let (value, used) = path_modifiers_controlled(path, modifiers, cwd, home, options, control)?;
    modifier_reply(path, modifiers, cwd, home, value, used)
}

fn modifier_reply(
    path: &Path,
    modifiers: &str,
    cwd: &Path,
    home: Option<&Path>,
    value: PathBuf,
    used: usize,
) -> Result<rv_engine::ResolvedFilename, IoError> {
    if used != modifiers.len() {
        return Err(rv_core::IoError("未対応のファイル名修飾子です".into()));
    }
    Ok(rv_engine::ResolvedFilename {
        value,
        absolute: absolute_filename(&expand_home(path, home), cwd),
    })
}

/// cwd配下の起動ファイルをVimの表示名へ短縮する。
pub fn startup_filename(path: &Path, cwd: &Path) -> PathBuf {
    path_modifiers(path, ":.", cwd, None).0
}

/// 環境展開の前処理。未定義/空の値とescapeは後段の展開のため保持する。
pub fn resolve_filename_environment(
    path: &Path,
    identifiers: &rv_engine::IdentifierCharacters,
    control: super::ExpansionControl<'_>,
) -> Result<rv_engine::ResolvedFilename, rv_core::IoError> {
    let value = super::expand_option_environment_with_identifiers(
        path.as_os_str(),
        identifiers,
        |name| std::env::var_os(name),
        super::option_user_home,
        control,
    )?;
    Ok(PathBuf::from(value).into())
}

pub fn expand_environment(
    path: &Path,
    lookup: impl FnMut(&OsStr) -> Option<std::ffi::OsString>,
) -> PathBuf {
    expand_environment_inner(path, lookup, &rv_engine::IdentifierCharacters::default())
}

fn expand_environment_inner(
    path: &Path,
    mut lookup: impl FnMut(&OsStr) -> Option<std::ffi::OsString>,
    identifiers: &rv_engine::IdentifierCharacters,
) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    let input = path.as_os_str().as_bytes();
    let mut output = Vec::new();
    let mut at = 0;
    while at < input.len() {
        if input[at] == b'\\' && at + 1 < input.len() {
            output.extend_from_slice(&input[at..at + 2]);
            at += 2;
            continue;
        }
        if input[at] == b'$'
            && let Some((name, tail)) =
                super::environment_name::variable_name(input, at, input.len(), identifiers)
            && let Some(value) = lookup(OsStr::from_bytes(name)).filter(|value| !value.is_empty())
        {
            let value = value.as_bytes();
            output.extend_from_slice(value);
            at = tail + usize::from(value.ends_with(b"/") && input.get(tail) == Some(&b'/'));
            continue;
        }
        output.push(input[at]);
        at += 1;
    }
    std::ffi::OsString::from_vec(output).into()
}

/// 環境前処理後に使う展開経路。Internalにもglob等の後処理は必要。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EnvironmentExpansion {
    Internal(PathBuf),
    Shell(PathBuf),
}

pub fn prepare_environment(
    path: &Path,
    lookup: impl FnMut(&OsStr) -> Option<std::ffi::OsString>,
) -> EnvironmentExpansion {
    let pattern = expand_environment(path, lookup);
    let bytes = pattern.as_os_str().as_bytes();
    let mut at = 0;
    let mut shell = bytes.starts_with(b"~");
    while at < bytes.len() && !shell {
        if bytes[at] == b'\\' && at + 1 < bytes.len() {
            at += 2;
        } else {
            shell = bytes[at] == b'$';
            at += 1;
        }
    }
    if shell {
        EnvironmentExpansion::Shell(pattern)
    } else {
        EnvironmentExpansion::Internal(pattern)
    }
}

/// Unix版Vimの特殊glob分岐を環境前処理より先に適用する。
pub fn prepare_filename_pattern(
    path: &Path,
    lookup: impl FnMut(&OsStr) -> Option<std::ffi::OsString>,
) -> Result<EnvironmentExpansion, rv_core::IoError> {
    if special_shell_pattern(path)? {
        return Ok(EnvironmentExpansion::Shell(path.to_path_buf()));
    }
    Ok(prepare_environment(path, lookup))
}

pub fn prepare_filename_pattern_with_identifiers(
    path: &Path,
    identifiers: &rv_engine::IdentifierCharacters,
    lookup: impl FnMut(&OsStr) -> Option<std::ffi::OsString>,
) -> Result<EnvironmentExpansion, rv_core::IoError> {
    if special_shell_pattern(path)? {
        return Ok(EnvironmentExpansion::Shell(path.to_path_buf()));
    }
    let expanded = expand_environment_inner(path, lookup, identifiers);
    Ok(prepare_environment(&expanded, |_| None))
}

pub(super) fn special_shell_pattern(path: &Path) -> Result<bool, rv_core::IoError> {
    let bytes = path.as_os_str().as_bytes();
    if bytes.starts_with(b"`=") && bytes.ends_with(b"`") {
        return Err(rv_core::IoError("ファイル名の式展開には未対応です".into()));
    }
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'\r' | b'\n' => break,
            b'\\'
                if bytes
                    .get(at + 1)
                    .is_some_and(|b| !matches!(b, b'\r' | b'\n')) =>
            {
                at += 2
            }
            b'\'' | b'`' => return Ok(true),
            b'{' if bytes[at..].contains(&b'}') => {
                return Ok(true);
            }
            _ => at += 1,
        }
    }
    Ok(false)
}

/// Exの単一ファイル用の環境・glob・shell展開。設定shellとcwdは呼出側が確定する。
pub fn resolve_filename_pattern(
    path: &Path,
    cwd: &Path,
    shell: &Path,
    lookup: impl FnMut(&OsStr) -> Option<std::ffi::OsString>,
) -> Result<rv_engine::ResolvedFilename, rv_core::IoError> {
    resolve_filename_pattern_controlled(
        path,
        cwd,
        shell,
        lookup,
        super::process::ExpansionControl::default(),
    )
}

pub enum FilenameExpansion {
    Resolved(rv_engine::ResolvedFilename),
    Skipped,
    Warned {
        path: rv_engine::ResolvedFilename,
        warning: rv_core::IoError,
    },
}
impl FilenameExpansion {
    fn into_path(self) -> Result<Option<rv_engine::ResolvedFilename>, rv_core::IoError> {
        match self {
            Self::Resolved(path) => Ok(Some(path)),
            Self::Skipped => Ok(None),
            Self::Warned { warning, .. } => Err(warning),
        }
    }
}

pub fn resolve_filename_pattern_controlled(
    path: &Path,
    cwd: &Path,
    shell: &Path,
    lookup: impl FnMut(&OsStr) -> Option<std::ffi::OsString>,
    control: super::process::ExpansionControl<'_>,
) -> Result<rv_engine::ResolvedFilename, rv_core::IoError> {
    resolve_filename_pattern_inner(
        path,
        cwd,
        shell.into(),
        lookup,
        control,
        &rv_engine::IdentifierCharacters::default(),
        None,
    )
    .and_then(FilenameExpansion::into_path)
    .map(|reply| reply.expect("non-silent resolution"))
}

pub fn resolve_ex_filename_pattern_controlled(
    path: &Path,
    cwd: &Path,
    shell: &Path,
    lookup: impl FnMut(&OsStr) -> Option<std::ffi::OsString>,
    control: super::process::ExpansionControl<'_>,
) -> Result<Option<rv_engine::ResolvedFilename>, rv_core::IoError> {
    resolve_ex_filename_pattern_with_shell(path, cwd, shell.into(), lookup, control)
}

pub fn resolve_ex_filename_pattern_with_shell(
    path: &Path,
    cwd: &Path,
    shell: super::shell::ExpansionShell<'_>,
    lookup: impl FnMut(&OsStr) -> Option<std::ffi::OsString>,
    control: super::process::ExpansionControl<'_>,
) -> Result<Option<rv_engine::ResolvedFilename>, rv_core::IoError> {
    resolve_ex_filename_pattern_diagnostics(path, cwd, shell, lookup, control)
        .and_then(FilenameExpansion::into_path)
}

pub fn resolve_ex_filename_pattern_diagnostics(
    path: &Path,
    cwd: &Path,
    shell: super::shell::ExpansionShell<'_>,
    lookup: impl FnMut(&OsStr) -> Option<std::ffi::OsString>,
    control: super::process::ExpansionControl<'_>,
) -> Result<FilenameExpansion, rv_core::IoError> {
    resolve_ex_filename_pattern_diagnostics_with_identifiers(
        path,
        cwd,
        shell,
        lookup,
        control,
        &rv_engine::IdentifierCharacters::default(),
    )
}

pub fn resolve_ex_filename_pattern_diagnostics_with_identifiers(
    path: &Path,
    cwd: &Path,
    shell: super::shell::ExpansionShell<'_>,
    lookup: impl FnMut(&OsStr) -> Option<std::ffi::OsString>,
    control: super::process::ExpansionControl<'_>,
    identifiers: &rv_engine::IdentifierCharacters,
) -> Result<FilenameExpansion, rv_core::IoError> {
    resolve_ex_filename_pattern_with_options(
        path,
        cwd,
        shell,
        lookup,
        control,
        identifiers,
        &rv_engine::FilenameExpansionOptions::default(),
    )
}

pub fn resolve_ex_filename_pattern_with_options(
    path: &Path,
    cwd: &Path,
    shell: super::shell::ExpansionShell<'_>,
    lookup: impl FnMut(&OsStr) -> Option<std::ffi::OsString>,
    control: super::process::ExpansionControl<'_>,
    identifiers: &rv_engine::IdentifierCharacters,
    matching: &rv_engine::FilenameExpansionOptions,
) -> Result<FilenameExpansion, rv_core::IoError> {
    resolve_filename_pattern_inner(
        path,
        cwd,
        shell,
        lookup,
        control,
        identifiers,
        Some(matching),
    )
}

fn select_filename_expansion(
    paths: Vec<PathBuf>,
    cwd: &Path,
    matching: &rv_engine::FilenameExpansionOptions,
    check: &mut impl FnMut() -> Result<(), rv_core::IoError>,
) -> Result<super::shell::ExpandedPaths, rv_core::IoError> {
    let mut ignored = super::completion_ignore::IgnorePatterns::from_setting(
        matching.wildignore.as_bytes(),
        matching.fileignorecase,
        check,
    )?;
    let mut diagnostics = Vec::new();
    let mut candidates = Vec::new();
    for path in paths {
        let full = absolute_filename(&path, cwd);
        if !ignored.matches(&full, path.as_os_str().as_bytes(), &mut diagnostics, check)? {
            candidates.push(path);
        }
    }
    let preferred = {
        let mut paths = candidates.iter().filter(|path| {
            !super::completion::matches_suffix(
                path.as_os_str().as_bytes(),
                matching.suffixes.as_bytes(),
                matching.fileignorecase,
            )
        });
        match (paths.next(), paths.next()) {
            (Some(path), None) => Some(path.clone()),
            _ => None,
        }
    };
    if let Some(path) = preferred {
        candidates = vec![path];
    }
    let warning = diagnostics.first().cloned().map(rv_core::IoError);
    Ok(match (candidates.is_empty(), warning) {
        (true, Some(error)) => return Err(error),
        (true, None) => super::shell::ExpandedPaths::Skipped,
        (false, Some(warning)) => super::shell::ExpandedPaths::Warned {
            paths: candidates,
            warning,
        },
        (false, None) => super::shell::ExpandedPaths::Paths(candidates),
    })
}

fn resolve_filename_pattern_inner(
    path: &Path,
    cwd: &Path,
    shell: super::shell::ExpansionShell<'_>,
    lookup: impl FnMut(&OsStr) -> Option<OsString>,
    control: super::process::ExpansionControl<'_>,
    identifiers: &rv_engine::IdentifierCharacters,
    matching: Option<&rv_engine::FilenameExpansionOptions>,
) -> Result<FilenameExpansion, rv_core::IoError> {
    let mode = if matching.is_some() {
        super::shell::ExpansionMode::Ex
    } else {
        super::shell::ExpansionMode::Strict
    };
    let default_matching = rv_engine::FilenameExpansionOptions::default();
    let matching = matching.unwrap_or(&default_matching);
    let deadline = control.start();
    deadline.check()?;
    let expanded = if path
        .as_os_str()
        .as_bytes()
        .iter()
        .any(|byte| matches!(byte, b'$' | b'~'))
    {
        PathBuf::from(super::option::expand_environment(
            path.as_os_str(),
            identifiers,
            Some(&matching.filename_characters),
            super::option::EnvironmentUse::Filename,
            lookup,
            super::option_user_home,
            deadline.remaining()?,
        )?)
    } else {
        path.to_path_buf()
    };
    use super::shell::{ExpandedPaths, ExpansionMode};

    let (candidates, apply_matching) = if special_shell_pattern(&expanded)? {
        (
            super::shell::expand_filename_candidates_for_ex(
                &expanded,
                cwd,
                shell,
                false,
                true,
                deadline.remaining()?,
                mode,
            )?,
            true,
        )
    } else {
        match prepare_environment(&expanded, |_| None) {
            EnvironmentExpansion::Internal(pattern) => {
                let mut check = || deadline.check();
                let wildcard = super::glob::has_wildcard(pattern.as_os_str(), &mut check)?;
                let paths = super::glob::glob_paths_with_case_checked(
                    &pattern,
                    cwd,
                    super::glob::FilenameCase {
                        wildignorecase: wildcard && matching.wildignorecase,
                        fileignorecase: wildcard && matching.fileignorecase,
                    },
                    &mut check,
                )?;
                let candidates = if paths.is_empty() {
                    ExpandedPaths::Literal(super::shell::literal_pattern(&pattern))
                } else {
                    ExpandedPaths::Paths(paths)
                };
                (candidates, wildcard)
            }
            EnvironmentExpansion::Shell(pattern) => (
                super::shell::expand_filename_candidates_for_ex(
                    &pattern,
                    cwd,
                    shell,
                    true,
                    true,
                    deadline.remaining()?,
                    mode,
                )?,
                true,
            ),
        }
    };
    let candidates = match candidates {
        ExpandedPaths::Paths(paths) if mode == ExpansionMode::Ex && apply_matching => {
            select_filename_expansion(paths, cwd, matching, &mut || deadline.check())?
        }
        candidates => candidates,
    };
    deadline.check()?;
    let (candidates, warning) = match candidates {
        ExpandedPaths::Paths(paths) => (paths, None),
        ExpandedPaths::Literal(path) => (vec![path], None),
        ExpandedPaths::Skipped => return Ok(FilenameExpansion::Skipped),
        ExpandedPaths::Warned { paths, warning } => (paths, Some(warning)),
    };
    if mode == super::shell::ExpansionMode::Ex && candidates.len() > 1 {
        return Err(rv_core::IoError("E77: Too many file names".into()));
    }
    let value = super::shell::single_filename(candidates)?;
    let absolute = absolute_filename(&value, cwd);
    deadline.check()?;
    let path = rv_engine::ResolvedFilename { value, absolute };
    Ok(if let Some(warning) = warning {
        FilenameExpansion::Warned { path, warning }
    } else {
        FilenameExpansion::Resolved(path)
    })
}

#[cfg(test)]
mod tests {
    use super::{Path, PathBuf, match_filename_alias};
    use std::fs;

    #[test]
    fn links_to_an_existing_file_resolve_to_the_named_buffer() {
        let directory = tempfile::tempdir().unwrap();
        let cwd = directory.path();
        let file = cwd.join("argument");
        fs::write(&file, b"message\n").unwrap();
        fs::hard_link(&file, cwd.join("alternate")).unwrap();
        std::os::unix::fs::symlink("argument", cwd.join("symbolic")).unwrap();
        fs::create_dir(cwd.join("sub")).unwrap();
        let stored = PathBuf::from("argument");
        for path in ["sub/../argument", "alternate", "symbolic"] {
            let result = match_filename_alias(
                Path::new(path).into(),
                std::slice::from_ref(&stored),
                cwd,
                false,
                true,
            );
            assert_eq!(result.value, stored, "{path}");
            assert_eq!(result.absolute, file, "{path}");
        }
    }
}
