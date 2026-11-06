use rv_engine::{Editor, OptionValue, option_definition};
use std::os::unix::ffi::{OsStrExt, OsStringExt};

pub(super) fn execute_set(editor: &mut Editor, arguments: &str) -> Result<(), String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut chars = arguments.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(next) = chars.next() {
                word.push(next);
            } else {
                word.push(c);
            }
        } else if c.is_ascii_whitespace() {
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
        } else {
            word.push(c);
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    let mut messages = Vec::new();
    for word in words {
        let split = word
            .find(['=', ':', '?', '&', '+', '^', '-'])
            .unwrap_or(word.len());
        let name = &word[..split];
        let def = option_definition(name).ok_or_else(|| format!("不明なオプションです: {name}"))?;
        let suffix = &word[split..];
        if suffix == "&" {
            editor.reset_option(name)?;
            continue;
        }
        let Some(OptionValue::Str(old)) = editor.option(name) else {
            return Err("この型のset構文は未対応です".into());
        };
        let value = match suffix {
            "" | "?" => {
                messages.push(format!("  {}={}", def.name, old.to_string_lossy()));
                continue;
            }
            _ if suffix.starts_with('=') || suffix.starts_with(':') => {
                suffix.as_bytes()[1..].to_vec()
            }
            _ if suffix.starts_with("+=") => [old.as_bytes(), &suffix.as_bytes()[2..]].concat(),
            _ if suffix.starts_with("^=") => [&suffix.as_bytes()[2..], old.as_bytes()].concat(),
            _ if suffix.starts_with("-=") => {
                let mut bytes = old.as_bytes().to_vec();
                let needle = &suffix.as_bytes()[2..];
                if !needle.is_empty()
                    && let Some(at) = bytes.windows(needle.len()).position(|part| part == needle)
                {
                    bytes.drain(at..at + needle.len());
                }
                bytes
            }
            _ => return Err(format!("不正なset構文です: {word}")),
        };
        editor.set_option(name, OptionValue::Str(std::ffi::OsString::from_vec(value)))?;
    }
    if !messages.is_empty() {
        editor.report_message(messages.join("\n"));
    }
    Ok(())
}
