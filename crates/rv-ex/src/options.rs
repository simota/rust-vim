use rv_engine::{Editor, OptionValue, option_definition};
use std::os::unix::ffi::{OsStrExt, OsStringExt};

fn set_words_indexed(arguments: &str) -> Vec<(String, usize)> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut chars = arguments.char_indices();
    while let Some((at, c)) = chars.next() {
        if c == '\\' {
            if let Some((_, next)) = chars.next() {
                word.push(next);
            } else {
                word.push(c);
            }
        } else if c.is_ascii_whitespace() {
            if !word.is_empty() {
                words.push((std::mem::take(&mut word), at));
            }
        } else {
            word.push(c);
        }
    }
    if !word.is_empty() {
        words.push((word, arguments.len()));
    }
    words
}

fn set_words(arguments: &str) -> Vec<String> {
    set_words_indexed(arguments)
        .into_iter()
        .map(|(word, _)| word)
        .collect()
}

pub(super) fn accepts_quoted_tab(mut input: &str) -> bool {
    loop {
        let Ok(Some((command, remaining))) = crate::parse_next(input) else {
            return false;
        };
        if !remaining.is_empty() {
            input = remaining;
            continue;
        }
        if command.command.name != "set" {
            return false;
        }
        let words = set_words(command.arguments);
        let Some(word) = words.last() else {
            return false;
        };
        let Some(at) = word.find(['=', ':']) else {
            return false;
        };
        let name = word[..at].trim_end_matches(['+', '^', '-']);
        return option_definition(name).is_some_and(|def| !def.expands_environment);
    }
}

pub(super) fn execute_set(
    editor: &mut Editor,
    arguments: &str,
    remaining: &str,
    mut messages: Vec<String>,
) -> Result<Option<Vec<rv_engine::Effect>>, String> {
    let words = set_words_indexed(arguments);
    for (word, end) in words {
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
        let mut value = match suffix {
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
        if def.expands_environment
            && value.len() <= 4096
            && (suffix.starts_with('=') || suffix.starts_with(':'))
        {
            let leading = value
                .iter()
                .take_while(|byte| matches!(byte, b' ' | b'\t'))
                .count();
            value.drain(..leading);
            if value.iter().any(|byte| matches!(byte, b'$' | b'~')) {
                let rest = arguments[end..].trim_start();
                let continuation = if remaining.is_empty() {
                    format!("set {rest}")
                } else {
                    format!("set {rest} | {remaining}")
                };
                return editor
                    .expand_ex_option(
                        def.name,
                        std::ffi::OsString::from_vec(value),
                        continuation,
                        messages,
                    )
                    .map(Some);
            }
            value.truncate(4095);
        }
        editor.set_option(name, OptionValue::Str(std::ffi::OsString::from_vec(value)))?;
    }
    if !messages.is_empty() {
        editor.report_message(messages.join("\n"));
    }
    Ok(None)
}
