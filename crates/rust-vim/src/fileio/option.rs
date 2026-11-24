use super::ExpansionControl;
use rv_core::IoError;
use std::{
    ffi::{OsStr, OsString},
    os::unix::ffi::{OsStrExt, OsStringExt},
};

/// UnixのP_EXPAND文字列。環境/ホームの取得は呼出し側に分離する。
pub fn expand_option_environment(
    value: &OsStr,
    lookup: impl FnMut(&OsStr) -> Option<OsString>,
    user_home: impl FnMut(&OsStr, ExpansionControl<'_>) -> Result<Option<OsString>, IoError>,
    control: ExpansionControl<'_>,
) -> Result<OsString, IoError> {
    expand_option_environment_with_identifiers(
        value,
        &rv_engine::IdentifierCharacters::default(),
        lookup,
        user_home,
        control,
    )
}

pub fn expand_option_environment_with_identifiers(
    value: &OsStr,
    identifiers: &rv_engine::IdentifierCharacters,
    lookup: impl FnMut(&OsStr) -> Option<OsString>,
    user_home: impl FnMut(&OsStr, ExpansionControl<'_>) -> Result<Option<OsString>, IoError>,
    control: ExpansionControl<'_>,
) -> Result<OsString, IoError> {
    expand_environment(
        value,
        identifiers,
        None,
        EnvironmentUse::Option,
        lookup,
        user_home,
        control,
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum EnvironmentUse {
    Option,
    Filename,
}

pub(super) fn expand_environment(
    value: &OsStr,
    identifiers: &rv_engine::IdentifierCharacters,
    filenames: Option<&rv_engine::FilenameCharacters>,
    usage: EnvironmentUse,
    mut lookup: impl FnMut(&OsStr) -> Option<OsString>,
    mut user_home: impl FnMut(&OsStr, ExpansionControl<'_>) -> Result<Option<OsString>, IoError>,
    control: ExpansionControl<'_>,
) -> Result<OsString, IoError> {
    let deadline = control.start();
    deadline.check()?;
    let input = value.as_bytes();
    if input.len() > 4096 {
        return Ok(value.to_owned());
    }
    let mut at = input
        .iter()
        .take_while(|byte| matches!(byte, b' ' | b'\t'))
        .count();
    let mut output = Vec::new();
    let mut at_start = true;
    let single_filename = usage == EnvironmentUse::Filename;
    while at < input.len() && output.len() < 4095 {
        deadline.check()?;
        let remaining = 4095 - output.len();
        if input[at..].starts_with(b"`=") {
            let start = at;
            at += 2;
            let mut quote = None;
            while at < input.len() {
                let byte = input[at];
                if quote == Some(b'"') && byte == b'\\' && at + 1 < input.len() {
                    at += 2;
                    continue;
                }
                if let Some(q) = quote {
                    if byte == q {
                        if q == b'\'' && input.get(at + 1) == Some(&q) {
                            at += 2;
                            continue;
                        }
                        quote = None;
                    }
                } else if byte == b'`' {
                    at += 1;
                    break;
                } else if matches!(byte, b'\'' | b'"') {
                    quote = Some(byte);
                }
                at += 1;
            }
            output.extend_from_slice(&input[start..at.min(start + remaining)]);
            continue;
        }
        let mut replacement = None;
        if input[at] == b'$' {
            if let Some((name, tail)) = super::environment_name::variable_name(
                input,
                at,
                remaining.saturating_sub(1),
                identifiers,
            ) {
                replacement = lookup(OsStr::from_bytes(name)).map(|value| (value, tail));
            }
        } else if input[at] == b'~' && at_start {
            let name_start = at + 1;
            replacement = if input
                .get(name_start)
                .is_none_or(|byte| matches!(byte, b'/' | b' ' | b',' | b'\t' | b'\n'))
            {
                lookup(OsStr::new("HOME"))
                    .map(|home| {
                        std::fs::canonicalize(std::path::Path::new(&home))
                            .map(|path| path.into_os_string())
                            .unwrap_or(home)
                    })
                    .map(|home| (home, name_start))
            } else {
                let end = input[name_start..]
                    .iter()
                    .position(|&byte| {
                        byte == b'/'
                            || filenames.map_or_else(
                                || matches!(byte, b' ' | b',' | b'\t' | b'\n'),
                                |filenames| !filenames.contains(u32::from(byte)),
                            )
                    })
                    .map_or(input.len(), |offset| name_start + offset);
                if end > name_start
                    && filenames.is_none_or(|filenames| filenames.contains(u32::from(b'~')))
                {
                    user_home(
                        OsStr::from_bytes(&input[name_start..end]),
                        deadline.remaining()?,
                    )?
                    .map(|home| (home, end))
                } else {
                    None
                }
            };
        }
        deadline.check()?;
        if let Some((value, tail)) = replacement {
            let bytes = value.as_bytes();
            let escaped = if single_filename {
                bytes
                    .iter()
                    .filter(|&&byte| matches!(byte, b' ' | b'\t'))
                    .count()
            } else {
                0
            };
            if !bytes.is_empty() && bytes.len() + escaped + input.len() - tail + 1 < remaining {
                if single_filename {
                    for &byte in bytes {
                        if matches!(byte, b' ' | b'\t') {
                            output.push(b'\\');
                        }
                        output.push(byte);
                    }
                } else {
                    output.extend_from_slice(bytes);
                }
                at = tail + usize::from(bytes.ends_with(b"/") && input.get(tail) == Some(&b'/'));
                continue;
            }
        }
        at_start = !single_filename && matches!(input[at], b' ' | b',');
        if input[at] == b'\\' && at + 1 < input.len() {
            at_start = false;
            output.push(input[at]);
            at += 1;
            if output.len() == 4095 {
                break;
            }
        }
        output.push(input[at]);
        at += 1;
    }
    deadline.check()?;
    Ok(OsString::from_vec(output))
}

/// getentはLinuxのNSSを通してユーザーを解決する。シェル評価は行わない。
pub fn option_user_home(
    name: &OsStr,
    control: ExpansionControl<'_>,
) -> Result<Option<OsString>, IoError> {
    let output = super::run_expansion_process(
        std::process::Command::new("getent")
            .arg("passwd")
            .arg("--")
            .arg(name),
        control.timeout,
        control.cancelled,
    )?;
    if !output.status.success() {
        return Ok(None);
    }
    let mut fields = output.stdout.split(|byte| *byte == b':');
    // getent also accepts numeric UIDs. A tilde names a login.
    if fields.next() != Some(name.as_bytes()) {
        return Ok(None);
    }
    Ok(fields
        .nth(4)
        .filter(|value| !value.is_empty())
        .map(|value| OsString::from_vec(value.to_vec())))
}
