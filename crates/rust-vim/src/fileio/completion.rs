use super::{EnvironmentExpansion, ExpansionControl, ExpansionShell, prepare_filename_pattern};
use rv_core::{ByteText, IoError};
use rv_engine::FilenameCompletionContext;
use std::{
    ffi::OsString,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
};

#[derive(Debug, PartialEq, Eq)]
pub struct FilenameCompletionCandidates {
    pub candidates: Vec<ByteText>,
    pub diagnostics: Vec<String>,
}

pub fn complete_filename_candidates(
    pattern: &ByteText,
    cwd: &Path,
    context: &FilenameCompletionContext,
    control: ExpansionControl<'_>,
) -> Result<Vec<ByteText>, IoError> {
    let completion = complete_filename_candidates_with_diagnostics(pattern, cwd, context, control)?;
    match completion.diagnostics.first() {
        Some(message) => Err(IoError(message.clone())),
        None => Ok(completion.candidates),
    }
}

pub fn complete_filename_candidates_with_diagnostics(
    pattern: &ByteText,
    cwd: &Path,
    context: &FilenameCompletionContext,
    control: ExpansionControl<'_>,
) -> Result<FilenameCompletionCandidates, IoError> {
    let deadline = control.start();
    deadline.check()?;
    let mut bytes = pattern.to_bytes();
    let home_replace = bytes.starts_with(b"~/");
    let escaped_tilde = bytes.starts_with(b"\\~");
    let tail = bytes
        .iter()
        .rposition(|b| *b == b'/')
        .map_or(0, |at| at + 1);
    let mut ends_in_star = bytes.last() == Some(&b'*');
    for byte in bytes.iter().rev().skip(1) {
        if *byte != b'\\' {
            break;
        }
        ends_in_star = !ends_in_star;
    }
    if !(ends_in_star
        || bytes[tail..].contains(&b'$')
        || bytes.contains(&b'`')
        || bytes.starts_with(b"~") && tail == 0)
    {
        bytes.push(b'*');
    } else if bytes.last() == Some(&b'$') {
        bytes.pop();
    }
    let bytes = rv_ex::expand_completion_filename_pattern(
        &ByteText::from_bytes(&bytes),
        context.expression.as_ref(),
        context.ignore_case,
        |path, modifiers| {
            deadline.check().map_err(|e| e.0)?;
            Ok(super::filename::path_modifiers(
                path,
                modifiers,
                cwd,
                context.home_directory.as_deref(),
            )
            .0)
        },
    );
    deadline.check()?;
    let pattern = PathBuf::from(OsString::from_vec(bytes));
    let pattern = if super::filename::special_shell_pattern(&pattern)? {
        pattern
    } else {
        super::filename::expand_home(&pattern, context.home_directory.as_deref())
    };
    let prepared = prepare_filename_pattern(&pattern, |name| {
        if name == "HOME" && context.home_directory.is_some() {
            context
                .home_directory
                .as_ref()
                .map(|home| home.as_os_str().to_os_string())
        } else {
            std::env::var_os(name)
        }
    })?;
    let paths = match prepared {
        EnvironmentExpansion::Internal(pattern) => super::glob::glob_paths_with_case_checked(
            &pattern,
            cwd,
            context.wildignorecase,
            &mut || deadline.check(),
        )?,
        EnvironmentExpansion::Shell(pattern) => {
            match super::shell::expand_filename_candidates_for_ex(
                &pattern,
                cwd,
                ExpansionShell {
                    program: &context.shell,
                    command_flag: &context.command_flag,
                    xquote: &context.shell_xquote,
                    xescape: &context.shell_xescape,
                },
                true,
                false,
                deadline.remaining()?,
                false,
            )? {
                super::shell::ExpandedPaths::Paths(paths) => paths,
                super::shell::ExpandedPaths::Skipped => Vec::new(),
                super::shell::ExpandedPaths::Warned { warning, .. } => return Err(warning),
            }
        }
    };
    let mut ignore_patterns = Vec::new();
    let mut setting = context.wildignore.as_bytes();
    while !setting.is_empty() {
        deadline.check()?;
        let part = option_part(&mut setting, b",", 99);
        ignore_patterns.push(part);
    }
    let mut ignore_patterns = super::completion_ignore::IgnorePatterns::new(ignore_patterns);
    let mut names = Vec::with_capacity(paths.len());
    let mut diagnostics = Vec::new();
    for path in paths {
        deadline.check()?;
        let mut bytes = path.as_os_str().as_bytes().to_vec();
        if cwd.join(&path).is_dir() && !bytes.ends_with(b"/") {
            bytes.push(b'/');
        }
        let full = super::filename::absolute_filename(&path, cwd);
        let ignored =
            ignore_patterns.matches(&full, &bytes, &mut diagnostics, &mut || deadline.check())?;
        if !ignored {
            names.push(bytes);
        }
    }
    names.sort_by_cached_key(|name| super::glob::native_path_sort_key(name));
    names.dedup();
    // #TODO(agent): UNVERIFIED active source/argument/oldfile variables, non-scalar/control-byte regexp patterns and remaining context-specific quote policies.
    names.sort_by_key(|name| matches_suffix(name, context.suffixes.as_bytes()));
    deadline.check()?;
    let candidates = names
        .into_iter()
        .map(|mut name| {
            if home_replace
                && let Some(relative) = super::filename::home_relative(
                    Path::new(std::ffi::OsStr::from_bytes(&name)),
                    context.home_directory.as_deref(),
                )
            {
                name = relative.as_os_str().as_bytes().to_vec();
            }
            let mut quoted =
                rv_ex::escape_completion_filename(&ByteText::from_bytes(&name)).to_bytes();
            if escaped_tilde && quoted.starts_with(b"~") {
                quoted.insert(0, b'\\');
            }
            ByteText::from_bytes(&quoted)
        })
        .collect();
    Ok(FilenameCompletionCandidates {
        candidates,
        diagnostics,
    })
}

fn matches_suffix(name: &[u8], mut setting: &[u8]) -> bool {
    // Vim 8.2 filepath.c match_suffix / misc2.c copy_option_part (MAXSUFLEN=30).
    while !setting.is_empty() {
        let suffix = option_part(&mut setting, b".,", 29);
        if suffix.is_empty() {
            let tail = name.rsplit(|b| *b == b'/').next().unwrap();
            if !tail.contains(&b'.') {
                return true;
            }
        } else if name.ends_with(&suffix) {
            return true;
        }
    }
    false
}

fn option_part(setting: &mut &[u8], separators: &[u8], limit: usize) -> Vec<u8> {
    let mut part = Vec::with_capacity(limit);
    if setting.first() == Some(&b'.') {
        part.push(b'.');
        *setting = &setting[1..];
    }
    while !setting.is_empty() && !separators.contains(&setting[0]) {
        if setting[0] == b'\\' && setting.get(1).is_some_and(|b| separators.contains(b)) {
            *setting = &setting[1..];
        }
        if part.len() < limit {
            part.push(setting[0]);
        }
        *setting = &setting[1..];
    }
    if setting.first().is_some_and(|b| *b != b',') {
        *setting = &setting[1..];
    }
    if setting.first() == Some(&b',') {
        *setting = &setting[1..];
    }
    while setting.first() == Some(&b' ') {
        *setting = &setting[1..];
    }
    part
}
