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
            let end = input[at + 1..]
                .iter()
                .position(|byte| matches!(byte, b'/' | b' ' | b',' | b'\t' | b'\n'))
                .map_or(input.len(), |offset| at + 1 + offset);
            let home = if end == at + 1 {
                lookup(OsStr::new("HOME")).map(|home| {
                    std::fs::canonicalize(std::path::Path::new(&home))
                        .map(|path| path.into_os_string())
                        .unwrap_or(home)
                })
            } else {
                user_home(
                    OsStr::from_bytes(&input[at + 1..end]),
                    deadline.remaining()?,
                )?
            };
            replacement = home.map(|home| (home, end));
        }
        deadline.check()?;
        if let Some((value, tail)) = replacement.filter(|(value, tail)| {
            !value.is_empty() && value.len() + input.len() - tail + 1 < remaining
        }) {
            output.extend_from_slice(value.as_bytes());
            at = tail
                + usize::from(value.as_bytes().ends_with(b"/") && input.get(tail) == Some(&b'/'));
            continue;
        }
        at_start = matches!(input[at], b' ' | b',');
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
