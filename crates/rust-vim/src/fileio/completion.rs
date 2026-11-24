use super::{
    EnvironmentExpansion, ExpansionControl, ExpansionShell,
    prepare_filename_pattern_with_identifiers,
};
use rv_core::{ByteText, IoError};
use rv_engine::{FilenameCompletionContext, FilenameCompletionKind};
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
    if context.kind == FilenameCompletionKind::Environment {
        return environment_names(pattern, &deadline);
    }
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
    let modifier_options = rv_engine::FilenameModifierOptions {
        identifiers: context.identifiers.clone(),
        filename_characters: context.filename_characters.clone(),
        shell: context.shell.clone(),
        command_flag: context.command_flag.clone(),
        shell_xquote: context.shell_xquote.clone(),
        shell_xescape: context.shell_xescape.clone(),
    };
    let bytes = rv_ex::expand_completion_filename_pattern_with_shell(
        &ByteText::from_bytes(&bytes),
        context.expression.as_ref(),
        context.ignore_case,
        context.shell.as_os_str(),
        |path, modifiers| {
            super::filename::path_modifiers_controlled(
                path,
                modifiers,
                cwd,
                context.home_directory.as_deref(),
                &modifier_options,
                deadline.remaining().map_err(|e| e.0)?,
            )
            .map(|(value, _)| value)
            .map_err(|e| e.0)
        },
    );
    deadline.check()?;
    let pattern = PathBuf::from(OsString::from_vec(bytes));
    let keep_dollar = !super::filename::special_shell_pattern(&pattern)?;
    let pattern = if keep_dollar {
        super::filename::expand_home(&pattern, context.home_directory.as_deref())
    } else {
        pattern
    };
    let prepared =
        prepare_filename_pattern_with_identifiers(&pattern, &context.identifiers, |name| {
            if name == "HOME" && context.home_directory.is_some() {
                context
                    .home_directory
                    .as_ref()
                    .map(|home| home.as_os_str().to_os_string())
            } else {
                std::env::var_os(name)
            }
        })?;
    let (names, diagnostics) = if context.kind == FilenameCompletionKind::ShellCommand {
        shell_names(prepared, cwd, context, keep_dollar, &deadline)?
    } else {
        let paths = expand_prepared(prepared, cwd, context, keep_dollar, &deadline)?;
        collect_names(paths, cwd, context, &deadline, None)?
    };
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
            let mut quoted = if context.kind == FilenameCompletionKind::Files {
                rv_ex::escape_completion_filename(&ByteText::from_bytes(&name))
            } else {
                rv_ex::escape_completion_shell_filename(
                    &ByteText::from_bytes(&name),
                    &context.shell,
                )
            }
            .to_bytes();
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

pub(super) fn matches_suffix(name: &[u8], mut setting: &[u8], ignore_case: bool) -> bool {
    // Vim 8.2 filepath.c match_suffix / misc2.c copy_option_part (MAXSUFLEN=30).
    while !setting.is_empty() {
        let suffix = option_part(&mut setting, b".,", 29);
        if suffix.is_empty() {
            let tail = name.rsplit(|b| *b == b'/').next().unwrap();
            if !tail.contains(&b'.') {
                return true;
            }
        } else if super::glob::filename_ends_with(name, &suffix, ignore_case) {
            return true;
        }
    }
    false
}

pub(super) fn option_part(setting: &mut &[u8], separators: &[u8], limit: usize) -> Vec<u8> {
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

fn expand_prepared(
    prepared: EnvironmentExpansion,
    cwd: &Path,
    context: &FilenameCompletionContext,
    keep_dollar: bool,
    deadline: &super::process::ExpansionDeadline<'_>,
) -> Result<Vec<PathBuf>, IoError> {
    Ok(match prepared {
        EnvironmentExpansion::Internal(pattern) => super::glob::glob_paths_with_case_checked(
            &pattern,
            cwd,
            super::glob::FilenameCase {
                wildignorecase: context.wildignorecase,
                fileignorecase: context.fileignorecase,
            },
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
                keep_dollar,
                false,
                deadline.remaining()?,
                super::shell::ExpansionMode::Completion,
            )? {
                super::shell::ExpandedPaths::Paths(paths) => paths,
                super::shell::ExpandedPaths::Literal(path) => vec![path],
                super::shell::ExpandedPaths::Skipped => Vec::new(),
                super::shell::ExpandedPaths::Warned { warning, .. } => return Err(warning),
            }
        }
    })
}
fn collect_names(
    paths: Vec<PathBuf>,
    cwd: &Path,
    context: &FilenameCompletionContext,
    deadline: &super::process::ExpansionDeadline<'_>,
    executables: Option<bool>,
) -> Result<(Vec<Vec<u8>>, Vec<String>), IoError> {
    let mut ignore_patterns = super::completion_ignore::IgnorePatterns::from_setting(
        context.wildignore.as_bytes(),
        context.fileignorecase,
        &mut || deadline.check(),
    )?;
    let mut names = Vec::with_capacity(paths.len());
    let mut diagnostics = Vec::new();
    for path in paths {
        deadline.check()?;
        if let Some(directories) = executables {
            let full = cwd.join(&path);
            if full.is_dir() {
                if !directories {
                    continue;
                }
            } else {
                if !path.as_os_str().as_bytes().contains(&b'/') || !full.is_file() {
                    continue;
                }
                let Ok(c_path) = std::ffi::CString::new(full.as_os_str().as_bytes()) else {
                    continue;
                };
                if unsafe { libc::access(c_path.as_ptr(), libc::X_OK) } != 0 {
                    continue;
                }
            }
        }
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
    names
        .sort_by_cached_key(|name| super::glob::native_path_sort_key(name, context.fileignorecase));
    if context.fileignorecase {
        let mut seen = std::collections::HashSet::new();
        names.retain(|name| seen.insert(name.clone()));
    } else {
        names.dedup();
    }
    // #TODO(agent): UNVERIFIED active source/argument/oldfile variables, non-scalar/control-byte regexp patterns and remaining context-specific quote policies.
    names.sort_by_key(|name| {
        matches_suffix(name, context.suffixes.as_bytes(), context.fileignorecase)
    });
    Ok((names, diagnostics))
}
fn shell_names(
    prepared: EnvironmentExpansion,
    cwd: &Path,
    context: &FilenameCompletionContext,
    keep_dollar: bool,
    deadline: &super::process::ExpansionDeadline<'_>,
) -> Result<(Vec<Vec<u8>>, Vec<String>), IoError> {
    let (pattern, shell) = match prepared {
        EnvironmentExpansion::Internal(p) => (p, false),
        EnvironmentExpansion::Shell(p) => (p, true),
    };
    let bytes = pattern.as_os_str().as_bytes();
    let inherited;
    let search = if bytes.starts_with(b"./") || bytes.starts_with(b"../") {
        b".".as_slice()
    } else if pattern.is_absolute() {
        b"".as_slice()
    } else {
        inherited = context
            .search_path
            .clone()
            .or_else(|| std::env::var_os("PATH"))
            .unwrap_or_default();
        inherited.as_bytes()
    };
    let mut segments: Vec<_> = search.split(|b| *b == b':').collect();
    if !search.ends_with(b":") && !search.is_empty() {
        segments.push(b"");
    }
    let mut did_current = false;
    let mut names = Vec::new();
    let mut diagnostics = Vec::new();
    let mut found = std::collections::HashSet::new();
    for (index, segment) in segments.iter().enumerate() {
        deadline.check()?;
        let directories = if segment.is_empty() && index + 1 == segments.len() {
            if did_current {
                break;
            }
            did_current = true;
            true
        } else if segment.is_empty() || *segment == b"." {
            did_current = true;
            true
        } else {
            false
        };
        let mut prefix = segment.to_vec();
        if !prefix.is_empty() && !prefix.ends_with(b"/") {
            prefix.push(b'/');
        }
        let mut full_pattern = prefix.clone();
        full_pattern.extend_from_slice(bytes);
        let full_pattern = PathBuf::from(OsString::from_vec(full_pattern));
        let prepared = if shell {
            EnvironmentExpansion::Shell(full_pattern)
        } else {
            EnvironmentExpansion::Internal(full_pattern)
        };
        let paths = expand_prepared(prepared, cwd, context, keep_dollar, deadline)?;
        let (part, messages) = collect_names(paths, cwd, context, deadline, Some(directories))?;
        diagnostics.extend(messages);
        for name in part {
            if let Some(name) = name
                .strip_prefix(prefix.as_slice())
                .filter(|n| !n.is_empty())
            {
                let name = name.to_vec();
                if found.insert(name.clone()) {
                    names.push(name);
                }
            }
        }
    }
    // #TODO(agent): UNVERIFIED additional PATH limits, permission races and inherited environment intersections.
    Ok((names, diagnostics))
}

fn environment_names(
    pattern: &ByteText,
    deadline: &super::process::ExpansionDeadline<'_>,
) -> Result<FilenameCompletionCandidates, IoError> {
    let prefix = super::glob::symbols(std::ffi::OsStr::from_bytes(&pattern.to_bytes()));
    let mut names = Vec::new();
    for (name, _) in std::env::vars_os() {
        deadline.check()?;
        let raw = name.as_bytes();
        let raw = &raw[..raw.len().min(99)];
        if raw.is_empty() {
            continue;
        }
        let units = super::glob::symbols(std::ffi::OsStr::from_bytes(raw));
        if units.len() < prefix.len()
            || !prefix.iter().zip(&units).all(|(a, b)| {
                a == b
                    || char::from_u32(*a)
                        .zip(char::from_u32(*b))
                        .is_some_and(|(a, b)| rv_regex::case_fold_equivalents(a).any(|v| v == b))
            })
        {
            continue;
        }
        let mut quoted = Vec::with_capacity(raw.len());
        for &byte in raw {
            if b" \t\\.".contains(&byte) {
                quoted.push(b'\\');
            }
            quoted.push(byte);
        }
        names.push(quoted);
    }
    names.sort();
    deadline.check()?;
    // Truncated equal names deliberately retain their separate cycle entries.
    // #TODO(agent): UNVERIFIED non-scalar/raw identifier, truncation and complete input-source intersections.
    Ok(FilenameCompletionCandidates {
        candidates: names
            .into_iter()
            .map(|v| ByteText::from_bytes(&v))
            .collect(),
        diagnostics: Vec::new(),
    })
}
