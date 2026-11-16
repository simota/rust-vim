mod string_list;
pub(super) mod terminal_codes;
use rv_engine::ByteText;
use rv_engine::{Editor, OptionValue, option_definition};
use std::os::unix::ffi::{OsStrExt, OsStringExt};

// Keep original offsets for continuations: Ex quoting is consumed before :set
// scans words, but a deferred environment expansion must reparse the source.
fn set_arguments(arguments: &ByteText) -> (ByteText, Vec<usize>) {
    let mut text = ByteText::from("");
    let mut positions = vec![0];
    let mut chars = arguments.as_str().char_indices();
    while let Some((mut at, mut c)) = chars.next() {
        if c == '\u{16}' {
            let Some(next) = chars.next() else { break };
            (at, c) = next;
        } else if matches!(c, '|' | '"' | '\n') && text.as_str().ends_with('\\') {
            text.truncate(text.len() - 1);
            positions.pop();
        }
        text.push_text(&arguments.slice(at..at + c.len_utf8()));
        positions.extend(at + 1..=at + c.len_utf8());
    }
    (text, positions)
}

fn set_words_indexed(arguments: &ByteText) -> Vec<(ByteText, usize)> {
    let mut words = Vec::new();
    let mut word = ByteText::from("");
    let mut chars = arguments.as_str().char_indices();
    while let Some((at, c)) = chars.next() {
        if c == '\\' {
            if let Some((next_at, next)) = chars.next() {
                word.push_text(&arguments.slice(next_at..next_at + next.len_utf8()));
            } else {
                word.push(c);
            }
        } else if matches!(c, ' ' | '\t') {
            if !word.is_empty() {
                words.push((std::mem::replace(&mut word, ByteText::from("")), at));
            }
        } else {
            word.push_text(&arguments.slice(at..at + c.len_utf8()));
        }
    }
    if !word.is_empty() {
        words.push((word, arguments.len()));
    }
    words
}

fn set_words(arguments: &str) -> Vec<String> {
    set_words_indexed(&arguments.into())
        .into_iter()
        .map(|(word, _)| word.as_str().to_owned())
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

fn number_option_value(name: &str, input: &ByteText) -> Result<i64, String> {
    if matches!(name, "wildchar" | "wildcharm")
        && let Some(value) = terminal_codes::option_key(input)
    {
        return if value == 0 && name == "wildchar" {
            Err("E474: Invalid argument".into())
        } else {
            Ok(value)
        };
    }
    number_value(input.as_str()).map_err(|_| "E521: Number required after =".into())
}

fn option_character(bytes: &[u8]) -> (u32, usize) {
    let first = bytes[0];
    let length = match first {
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf7 => 4,
        0xf8..=0xfb => 5,
        0xfc..=0xfd => 6,
        _ => return (u32::from(first), 1),
    };
    if bytes.len() < length || bytes[1..length].iter().any(|byte| byte & 0xc0 != 0x80) {
        return (u32::from(first), 1);
    }
    let value = bytes[1..length]
        .iter()
        .fold(u32::from(first & (0x7f >> length)), |value, byte| {
            (value << 6) | u32::from(byte & 0x3f)
        });
    (value, length)
}
// option_value2string uses home_replace(..., FALSE) before translating controls.
pub(super) fn replace_option_home(value: &std::ffi::OsStr, editor: &Editor) -> std::ffi::OsString {
    let homes = editor.option_home_directories();
    let mut input = value.as_bytes();
    while input
        .first()
        .is_some_and(|byte| matches!(byte, b' ' | b'\t'))
    {
        input = &input[1..];
    }
    let mut output = Vec::new();
    while !input.is_empty() && output.len() < 4095 {
        for home in homes.into_iter().flatten() {
            let home = home.as_os_str().as_bytes();
            if !home.is_empty()
                && input.starts_with(home)
                && input
                    .get(home.len())
                    .is_none_or(|byte| matches!(byte, b'/' | b',' | b' '))
            {
                input = &input[home.len()..];
                output.push(b'~');
                break;
            }
        }
        let end = input
            .iter()
            .position(|byte| matches!(byte, b',' | b' '))
            .unwrap_or(input.len());
        let count = end.min(4095 - output.len());
        output.extend_from_slice(&input[..count]);
        input = &input[count..];
        while input
            .first()
            .is_some_and(|byte| matches!(byte, b',' | b' '))
            && output.len() < 4095
        {
            output.push(input[0]);
            input = &input[1..];
        }
    }
    std::ffi::OsString::from_vec(output)
}

pub(super) fn display_string_option(value: &std::ffi::OsStr, mac: bool) -> rv_engine::MessageLine {
    let mut bytes = value.as_bytes();
    let mut output = String::new();
    let mut logical = Vec::new();
    let mut first = true;
    let mut previous_invalid = false;
    let leading = !bytes.is_empty()
        && char::from_u32(option_character(bytes).0).is_some_and(rv_engine::is_composing);
    if leading {
        output.push(' ');
        logical.push(b' ');
    }
    while !bytes.is_empty() {
        let (c, length) = option_character(bytes);
        let mut end = length;
        if length > 1 || bytes[0] < 0x80 {
            let mut previous = c;
            while end < bytes.len() {
                let (next, size) = option_character(&bytes[end..]);
                if !(char::from_u32(next).is_some_and(rv_engine::is_composing)
                    || (previous == 0x644 && matches!(next, 0x622 | 0x623 | 0x625 | 0x627)))
                {
                    break;
                }
                end += size;
                previous = next;
            }
        }
        let start = output.len();
        let printable = !(length == 1 && bytes[0] >= 0x80
            || c < 32
            || c == 127
            || (128..160).contains(&c)
            || rv_engine::native_unprintable(c));
        if length == 1 && bytes[0] >= 0x80 {
            output.push_str(&format!("<{c:02x}>"));
        } else if c < 32 || c == 127 {
            let byte = match c {
                10 => 0,
                13 if mac => 10,
                _ => c as u8,
            };
            output.push('^');
            output.push(char::from(byte ^ 64));
        } else if (128..160).contains(&c) {
            output.push_str(&format!("<{c:02x}>"));
        } else if rv_engine::native_unprintable(c) {
            output.push_str(&format!("<{c:04x}>"));
        } else if let Ok(text) = std::str::from_utf8(&bytes[..end]) {
            output.push_str(text);
        } else {
            let mut at = 0;
            while at < end {
                let (value, size) = option_character(&bytes[at..end]);
                if let Some(c) = char::from_u32(value) {
                    output.push(c);
                } else if value < 0x200000 {
                    output.push('\u{fffd}');
                }
                at += size;
            }
        }
        if printable {
            logical.extend_from_slice(&bytes[..end]);
        } else {
            logical.extend_from_slice(&output.as_bytes()[start..]);
        }
        if printable
            && ((leading && first)
                || (previous_invalid && char::from_u32(c).is_some_and(rv_engine::is_composing)))
        {
            output.push(' ');
        }
        previous_invalid = length == 1 && bytes[0] >= 0x80;
        first = false;
        bytes = &bytes[end..];
    }
    rv_engine::MessageLine::new(logical, output)
}

fn set_error_report(error: &str, argument: &ByteText, mac: bool) -> rv_engine::MessageLine {
    const SIZE: usize = 1025;
    let mut bytes = error.as_bytes()[..error.len().min(SIZE - 1)].to_vec();
    let mut argument = argument.to_bytes();
    if let Some(end) = argument.iter().position(|byte| *byte == 0) {
        argument.truncate(end);
    }
    if bytes.len() + 2 + argument.len() < SIZE {
        bytes.extend_from_slice(b": ");
        bytes.extend_from_slice(&argument);
    }
    let mut at = 0;
    let mut room = SIZE - bytes.len();
    while at < bytes.len() {
        let (code, length) = option_character(&bytes[at..]);
        if length > 1 {
            at += length;
            continue;
        }
        let replacement = if code < 32 || code == 127 {
            let code = match code {
                10 => 0,
                13 if mac => 10,
                _ => code as u8,
            };
            vec![b'^', code ^ 64]
        } else if code >= 128 {
            format!("<{code:02x}>").into_bytes()
        } else {
            vec![code as u8]
        };
        let growth = replacement.len() - 1;
        if growth >= room {
            break;
        }
        room -= growth;
        let length = replacement.len();
        bytes.splice(at..at + 1, replacement);
        at += length;
    }
    let display = display_string_option(std::ffi::OsStr::from_bytes(&bytes), mac);
    rv_engine::MessageLine::new(bytes, display.display().to_owned())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Prefix {
    Plain,
    No,
    Invert,
}

pub(super) fn execute_set(
    editor: &mut Editor,
    arguments: &ByteText,
    remaining: &ByteText,
    messages: &mut Vec<rv_engine::MessageLine>,
    command_name: &str,
    continuing: bool,
) -> Result<Option<Vec<rv_engine::Effect>>, String> {
    let initial = messages.len();
    let mut error_argument = ByteText::from("");
    match execute_set_words(
        editor,
        arguments,
        remaining,
        messages,
        command_name,
        &mut error_argument,
    ) {
        Ok(effects) => Ok(effects),
        Err(error) => {
            let newlines = usize::from(!continuing && initial > 0 && messages.len() == initial)
                + usize::from(error.starts_with("E846:") && !messages.is_empty());
            let report = set_error_report(
                &error,
                &error_argument,
                editor.file_options().format == rv_engine::FileFormat::Mac,
            );
            let mut bytes = "\n".repeat(newlines).into_bytes();
            bytes.extend_from_slice(report.bytes());
            messages.push(rv_engine::MessageLine::new(
                bytes,
                report.display().to_owned(),
            ));
            editor.report_text_cursor_message_lines(messages.clone());
            Err(editor.message().expect("set error report").to_owned())
        }
    }
}
fn execute_set_words(
    editor: &mut Editor,
    arguments: &ByteText,
    remaining: &ByteText,
    messages: &mut Vec<rv_engine::MessageLine>,
    command_name: &str,
    error_argument: &mut ByteText,
) -> Result<Option<Vec<rv_engine::Effect>>, String> {
    let target = match command_name {
        "setlocal" => rv_engine::OptionTarget::Local,
        "setglobal" => rv_engine::OptionTarget::Global,
        _ => rv_engine::OptionTarget::Both,
    };
    let original_arguments = arguments;
    let (set_arguments, original_positions) = set_arguments(arguments);
    let arguments = &set_arguments;
    let words = set_words_indexed(arguments);
    let mut start = 0;
    for (word_bytes, end) in words {
        let word = word_bytes.as_str();
        let raw =
            arguments.as_str()[start..end].trim_start_matches(|c: char| c.is_ascii_whitespace());
        start = end;
        let separators = arguments.as_str()[end..]
            .bytes()
            .take_while(u8::is_ascii_whitespace)
            .count();
        *error_argument = crate::text_part(arguments, raw);
        error_argument.push_text(&crate::text_part(
            arguments,
            &arguments.as_str()[end..end + separators],
        ));
        if terminal_codes::execute(editor, &crate::text_part(arguments, raw), messages)? {
            continue;
        }
        if word_bytes.has_raw_bytes() && (word.starts_with("t_") || word.starts_with('<')) {
            return Err("原バイトのtermcode引数は未対応です".into());
        }
        let split = word
            .find(['=', ':', '?', '&', '<', '+', '^', '-', '!'])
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
            return Err("E518: Unknown option".into());
        };
        let suffix = &word[split..];
        if matches!(suffix.as_bytes().first(), Some(b'?' | b'!' | b'&' | b'<'))
            && !matches!(suffix, "?" | "!" | "&" | "&vi" | "&vim" | "<")
        {
            return Err("E488: Trailing characters".into());
        }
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
                OptionValue::Bool(true) => format!("  {}", def.name).into(),
                OptionValue::Bool(false) => format!("no{}", def.name).into(),
                OptionValue::Int(value) if matches!(def.name, "wildchar" | "wildcharm") => {
                    let bytes = terminal_codes::option_key_text(*value);
                    display_string_option(std::ffi::OsStr::from_bytes(&bytes), false)
                        .with_prefix(&format!("  {}=", def.name))
                }
                OptionValue::Int(value) => format!("  {}={value}", def.name).into(),
                OptionValue::Str(value) => {
                    let shortened;
                    let value = if def.expands_environment {
                        shortened = replace_option_home(value, editor);
                        &shortened
                    } else {
                        value
                    };
                    display_string_option(
                        value,
                        editor.file_options().format == rv_engine::FileFormat::Mac,
                    )
                    .with_prefix(&format!("  {}=", def.name))
                }
            });
            continue;
        }
        if suffix == "<" {
            if prefix != Prefix::Plain && !matches!(old, OptionValue::Bool(_)) {
                return Err("E474: Invalid argument".into());
            }
            let value = editor.global_option(name).expect("declared option").clone();
            editor
                .set_option_with_target(name, value, target)
                .map_err(|_| "E474: Invalid argument")?;
            continue;
        }
        if matches!(suffix, "&" | "&vi" | "&vim") {
            if prefix != Prefix::Plain && !matches!(old, OptionValue::Bool(_)) {
                return Err("E474: Invalid argument".into());
            }
            if def.name == "wildchar" && suffix == "&vi" {
                editor.set_option_with_target(name, OptionValue::Int(5), target)?;
            } else if def.name == "history" && suffix == "&vi" {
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
                _ => return Err("E474: Invalid argument".into()),
            };
            editor.set_option_with_target(name, OptionValue::Bool(value), target)?;
            continue;
        }
        if prefix != Prefix::Plain {
            return Err("E474: Invalid argument".into());
        }
        if let OptionValue::Int(old) = old {
            let number = |input: &str| {
                let input = if matches!(def.name, "wildchar" | "wildcharm") {
                    crate::text_part(
                        arguments,
                        raw.find(['=', ':']).map_or(input, |at| &raw[at + 1..]),
                    )
                } else {
                    ByteText::from(input)
                };
                number_option_value(def.name, &input)
            };
            let value = if suffix.starts_with('=') || suffix.starts_with(':') {
                number(&suffix[1..])?
            } else if let Some(input) = suffix.strip_prefix("+=") {
                old.wrapping_add(number(input)?)
            } else if let Some(input) = suffix.strip_prefix("^=") {
                old.wrapping_mul(number(input)?)
            } else if let Some(input) = suffix.strip_prefix("-=") {
                old.wrapping_sub(number(input)?)
            } else {
                return Err("E474: Invalid argument".into());
            };
            if editor
                .set_option_with_target(name, OptionValue::Int(value), target)
                .is_err()
            {
                if def.name == "history" {
                    let message = if value < 0 {
                        "E487: Argument must be positive".to_owned()
                    } else {
                        "E474: Invalid argument".to_owned()
                    };
                    return Err(message);
                }
                return Err("E474: Invalid argument".into());
            }
            continue;
        }
        let OptionValue::Str(old) = old else {
            unreachable!("handled option types")
        };
        let suffix_bytes = word_bytes.slice(split..word_bytes.len()).to_bytes();
        let mut value = if matches!(def.name, "suffixes" | "wildignore" | "isfname" | "isident")
            && ["+=", "^=", "-="]
                .iter()
                .any(|operator| suffix.starts_with(operator))
        {
            string_list::modify(old.as_bytes(), &suffix_bytes[2..], suffix_bytes[0])
        } else {
            match suffix {
                _ if suffix.starts_with('=') || suffix.starts_with(':') => {
                    suffix_bytes[1..].to_vec()
                }
                _ if suffix.starts_with("+=") => [old.as_bytes(), &suffix_bytes[2..]].concat(),
                _ if suffix.starts_with("^=") => [&suffix_bytes[2..], old.as_bytes()].concat(),
                _ if suffix.starts_with("-=") => {
                    let mut bytes = old.as_bytes().to_vec();
                    let needle = &suffix_bytes[2..];
                    if !needle.is_empty()
                        && let Some(at) =
                            bytes.windows(needle.len()).position(|part| part == needle)
                    {
                        bytes.drain(at..at + needle.len());
                    }
                    bytes
                }
                _ => return Err("E474: Invalid argument".into()),
            }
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
                let original_end = original_positions[end];
                let rest = crate::text_part(
                    original_arguments,
                    original_arguments.as_str()[original_end..].trim_start(),
                );
                let mut continuation = ByteText::from(format!("{command_name} "));
                continuation.push_text(&rest);
                if !remaining.is_empty() {
                    continuation.push_text(&" | ".into());
                    continuation.push_text(remaining);
                }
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
        editor
            .set_option_with_target(
                name,
                OptionValue::Str(std::ffi::OsString::from_vec(value)),
                target,
            )
            .map_err(|_| "E474: Invalid argument")?;
    }
    if !messages.is_empty() {
        editor.report_text_cursor_message_lines(messages.clone());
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
