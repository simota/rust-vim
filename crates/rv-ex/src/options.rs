mod terminal_codes;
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
        if !matches!(command.command.name, "set" | "setlocal" | "setglobal") {
            return false;
        }
        let words = set_words(command.arguments);
        let Some(word) = words.last() else {
            return false;
        };
        if terminal_codes::accepts_quoted_tab(word) {
            return true;
        }
        let Some(at) = word.find(['=', ':']) else {
            return false;
        };
        let name = word[..at].trim_end_matches(['+', '^', '-']);
        return option_definition(name).is_some_and(|def| !def.expands_environment);
    }
}

fn number_value(input: &str) -> Result<i64, String> {
    let (negative, digits) = input
        .strip_prefix('-')
        .map_or((false, input), |digits| (true, digits));
    let (radix, digits) = if let Some(digits) = digits
        .strip_prefix("0x")
        .or_else(|| digits.strip_prefix("0X"))
    {
        (16, digits)
    } else if let Some(digits) = digits
        .strip_prefix("0b")
        .or_else(|| digits.strip_prefix("0B"))
    {
        (2, digits)
    } else if digits.len() > 1
        && digits.starts_with('0')
        && digits.bytes().all(|byte| matches!(byte, b'0'..=b'7'))
    {
        (8, digits)
    } else {
        (10, digits)
    };
    if digits.is_empty() {
        return Err("数値が必要です".into());
    }
    let maximum = i64::MAX as u64 + u64::from(negative);
    let mut value = 0_u64;
    for byte in digits.bytes() {
        let digit = char::from(byte).to_digit(radix).ok_or("数値が必要です")?;
        value = value
            .saturating_mul(u64::from(radix))
            .saturating_add(u64::from(digit))
            .min(maximum);
    }
    Ok(if negative {
        value.wrapping_neg() as i64
    } else {
        value as i64
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Prefix {
    Plain,
    No,
    Invert,
}

pub(super) fn execute_set(
    editor: &mut Editor,
    arguments: &str,
    remaining: &str,
    messages: &mut Vec<String>,
    command_name: &str,
) -> Result<Option<Vec<rv_engine::Effect>>, String> {
    let target = match command_name {
        "setlocal" => rv_engine::OptionTarget::Local,
        "setglobal" => rv_engine::OptionTarget::Global,
        _ => rv_engine::OptionTarget::Both,
    };
    let words = set_words_indexed(arguments);
    let mut start = 0;
    for (word, end) in words {
        let raw = arguments[start..end].trim_start_matches(|c: char| c.is_ascii_whitespace());
        start = end;
        if terminal_codes::execute(editor, raw, messages)? {
            continue;
        }
        let split = word
            .find(['=', ':', '?', '&', '+', '^', '-', '!'])
            .unwrap_or(word.len());
        let raw_name = &word[..split];
        let (prefix, name, def) = if let Some(def) = option_definition(raw_name) {
            (Prefix::Plain, raw_name, def)
        } else if let Some((prefix, name, def)) = [("no", Prefix::No), ("inv", Prefix::Invert)]
            .into_iter()
            .find_map(|(text, prefix)| {
                raw_name
                    .strip_prefix(text)
                    .and_then(|name| option_definition(name).map(|def| (prefix, name, def)))
            })
        {
            (prefix, name, def)
        } else {
            let message = format!("E518: Unknown option: {raw}");
            editor.report_text_cursor_message(message.clone());
            return Err(message);
        };
        let suffix = &word[split..];
        let old = if target == rv_engine::OptionTarget::Global {
            editor.global_option(name)
        } else {
            editor.option(name)
        }
        .expect("declared option")
        .clone();
        if suffix == "?"
            || (suffix.is_empty()
                && prefix == Prefix::Plain
                && !matches!(old, OptionValue::Bool(_)))
        {
            messages.push(match &old {
                OptionValue::Bool(true) => format!("  {}", def.name),
                OptionValue::Bool(false) => format!("no{}", def.name),
                OptionValue::Int(value) => format!("  {}={value}", def.name),
                OptionValue::Str(value) => format!("  {}={}", def.name, value.to_string_lossy()),
            });
            continue;
        }
        if matches!(suffix, "&" | "&vi" | "&vim") {
            if prefix != Prefix::Plain && !matches!(old, OptionValue::Bool(_)) {
                return Err(format!("不正なset構文です: {word}"));
            }
            if def.name == "history" && suffix == "&vi" {
                editor.set_option_with_target(name, OptionValue::Int(0), target)?;
            } else if def.name == "more" && suffix == "&vi" {
                editor.set_option_with_target(name, OptionValue::Bool(false), target)?;
            } else {
                editor.reset_option_with_target(name, target)?;
            }
            continue;
        }
        if let OptionValue::Bool(old) = old {
            let value = match suffix {
                "!" => !old,
                "" => match prefix {
                    Prefix::Plain => true,
                    Prefix::No => false,
                    Prefix::Invert => !old,
                },
                _ => return Err(format!("不正なset構文です: {word}")),
            };
            editor.set_option_with_target(name, OptionValue::Bool(value), target)?;
            continue;
        }
        if prefix != Prefix::Plain {
            return Err(format!("不正なset構文です: {word}"));
        }
        if let OptionValue::Int(old) = old {
            let value = if suffix.starts_with('=') || suffix.starts_with(':') {
                number_value(&suffix[1..])?
            } else if let Some(input) = suffix.strip_prefix("+=") {
                old.wrapping_add(number_value(input)?)
            } else if let Some(input) = suffix.strip_prefix("^=") {
                old.wrapping_mul(number_value(input)?)
            } else if let Some(input) = suffix.strip_prefix("-=") {
                old.wrapping_sub(number_value(input)?)
            } else {
                return Err(format!("不正なset構文です: {word}"));
            };
            if let Err(error) = editor.set_option_with_target(name, OptionValue::Int(value), target)
            {
                if def.name == "history" {
                    let message = if value < 0 {
                        format!("E487: Argument must be positive: {word}")
                    } else {
                        format!("E474: Invalid argument: {word}")
                    };
                    editor.report_text_cursor_message(message.clone());
                    return Err(message);
                }
                return Err(error);
            }
            continue;
        }
        let OptionValue::Str(old) = old else {
            unreachable!("handled option types")
        };
        let mut value = match suffix {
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
                    format!("{command_name} {rest}")
                } else {
                    format!("{command_name} {rest} | {remaining}")
                };
                return editor
                    .expand_ex_option(
                        def.name,
                        std::ffi::OsString::from_vec(value),
                        continuation,
                        std::mem::take(messages),
                    )
                    .map(Some);
            }
            value.truncate(4095);
        }
        editor.set_option_with_target(
            name,
            OptionValue::Str(std::ffi::OsString::from_vec(value)),
            target,
        )?;
    }
    if !messages.is_empty() {
        editor.report_text_cursor_lines(messages.clone());
    }
    Ok(None)
}

pub(crate) fn mapping_key_name(text: &str) -> Option<(&str, &str)> {
    terminal_codes::mapping_name(text)
}
pub(crate) fn mapping_special_key(
    editor: &mut Editor,
    name: &str,
    simplify: bool,
) -> Option<rv_engine::Key> {
    terminal_codes::mapping_special(editor, name, simplify)
}
pub(crate) fn display_special_key(name: [u8; 2], modifiers: u8) -> String {
    terminal_codes::display_special(name, modifiers)
}
