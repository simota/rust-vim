pub(crate) mod completion_names;
mod lookup;
mod modifiers;
mod names;
use rv_engine::{ByteText, Editor, ExSilence};

// The lexer also skips a literal '>' or '-' after a modifier and the two
// arbitrary bytes of t_xx, as Native find_special_key does.
fn bracket(raw: &str, set_boundary: bool) -> Option<(&str, &str, u8)> {
    let inner = raw.strip_prefix('<')?;
    let inner = inner.strip_prefix('*').unwrap_or(inner);
    let mut offset = 0;
    let mut base = 0;
    while let Some(&byte) = inner.as_bytes().get(offset) {
        if byte != b'-' && !byte.is_ascii_alphanumeric() && byte != b'_' {
            break;
        }
        if inner[offset..].to_ascii_lowercase().starts_with("char-") {
            let end = inner[offset..].find('>')? + offset;
            offset = end;
            break;
        }
        if inner[offset..].starts_with("t_") && inner.len() >= offset + 4 {
            offset += 4;
            break;
        }
        if byte == b'-' {
            base = offset + 1;
            let next = inner.get(base..)?.chars().next()?;
            let end = base + next.len_utf8();
            if inner.as_bytes().get(end) == Some(&b'>') {
                offset = end;
                break;
            }
        }
        offset += 1;
    }
    if inner.as_bytes().get(offset) != Some(&b'>') {
        return None;
    }
    let modifiers = modifier_mask(&inner.as_bytes()[..base.saturating_sub(1)])?;
    // :set keeps its first closing bracket as the option-value boundary.
    Some((
        &inner[base..offset],
        &inner[if set_boundary {
            inner.find('>')?
        } else {
            offset
        } + 1..],
        modifiers,
    ))
}

fn modifier_mask(text: &[u8]) -> Option<u8> {
    text.iter().try_fold(0, |mask, byte| {
        Some(
            mask | match byte.to_ascii_uppercase() {
                b'-' => 0,
                b'S' => 2,
                b'C' => 4,
                b'M' | b'A' => 8,
                b'T' => 16,
                b'2' => 32,
                b'3' => 64,
                b'4' => 96,
                _ => return None,
            },
        )
    })
}
fn char_number(number: &str) -> Option<i32> {
    if !number.as_bytes().first()?.is_ascii_digit() {
        return None;
    }
    let lower = number.to_ascii_lowercase();
    let (radix, digits) = if let Some(digits) = lower.strip_prefix("0x") {
        (16, digits)
    } else if let Some(digits) = lower.strip_prefix("0b") {
        (2, digits)
    } else if let Some(digits) = lower.strip_prefix("0o") {
        (8, digits)
    } else if lower.len() > 1
        && lower.starts_with('0')
        && lower.bytes().all(|b| matches!(b, b'0'..=b'7'))
    {
        (8, lower.as_str())
    } else {
        (10, lower.as_str())
    };
    if digits.is_empty() {
        return None;
    }
    let mut value = 0_u64;
    for c in digits.chars() {
        value = value
            .saturating_mul(radix)
            .saturating_add(u64::from(c.to_digit(radix as u32)?));
    }
    Some(value as i32)
}
fn key_value(name: &str, modifiers: u8, load: impl FnMut([u8; 2]) -> bool) -> Option<i32> {
    let (key, modifiers) = key_components(name, modifiers, load)?;
    (modifiers == 0).then_some(key)
}

fn key_components(
    name: &str,
    mut modifiers: u8,
    mut load: impl FnMut([u8; 2]) -> bool,
) -> Option<(i32, u8)> {
    let mut key = if name.starts_with("t_") && name.len() == 4 {
        let bytes = name.as_bytes();
        let id = [bytes[2], bytes[3]];
        if !load(id) {
            return None;
        }
        -(i32::from(id[0]) + i32::from(id[1]) * 256)
    } else if name.to_ascii_lowercase().starts_with("char-") {
        char_number(&name[5..])?
    } else if modifiers != 0 && name.chars().count() == 1 {
        name.chars().next()? as i32
    } else {
        lookup::named(name)?
    };
    if key == 0 {
        return None;
    }
    key = lookup::simplify(key, &mut modifiers);
    if key >= 0 {
        let letter = (b'a' as i32..=b'z' as i32).contains(&key)
            || (b'A' as i32..=b'Z' as i32).contains(&key);
        if letter && modifiers & 2 != 0 {
            key &= !32;
            modifiers &= !2;
        }
        if modifiers & 4 != 0 && (letter || (63..=95).contains(&key)) {
            if letter {
                key &= !32;
            }
            key ^= 0x40;
            modifiers &= !4;
            if key == 0 {
                key = -(255 + 88 * 256);
            }
        }
        if modifiers & 8 != 0 && key < 128 {
            key |= 128;
            modifiers &= !8;
        }
    }
    Some((key, modifiers))
}
fn name_id(name: &str, modifiers: u8, load: impl FnMut([u8; 2]) -> bool) -> Option<[u8; 2]> {
    let key = key_value(name, modifiers, load)?;
    Some(if key < 0 {
        let code = key.unsigned_abs();
        [code as u8, (code >> 8) as u8]
    } else {
        [242, key as u8]
    })
}

pub(super) fn option_key(
    editor: &mut Editor,
    input: &ByteText,
    messages: &mut Vec<rv_engine::MessageLine>,
    silence: ExSilence,
) -> Option<i64> {
    let bytes = input.to_bytes();
    if bytes.first() == Some(&b'<') {
        if bytes.starts_with(b"<t_") && bytes.len() >= 5 && bytes[3] != 0 && bytes[4] != 0 {
            return Some(-(i64::from(bytes[3]) + 256 * i64::from(bytes[4])));
        }
        if let Some((name, modifiers)) = bracketed_terminal_alias(&bytes) {
            let code = load_termcap_entry(editor, name, messages, silence)
                .then(|| simplify_terminal_alias(name, modifiers))
                .flatten()
                .map_or(0, |[first, second]| {
                    -i64::from(u16::from_le_bytes([first, second]))
                });
            return Some(code);
        }
        return Some(
            bracket(input.as_str(), false)
                .and_then(|(name, _, modifiers)| key_value(name, modifiers, |_| false))
                .unwrap_or(0)
                .into(),
        );
    }
    if bytes.first() == Some(&b'^') {
        return Some(i64::from(
            bytes.get(1).copied().unwrap_or(0).to_ascii_uppercase() ^ 0x40,
        ));
    }
    (bytes.len() == 1 && bytes[0] != 0 && !bytes[0].is_ascii_digit()).then(|| i64::from(bytes[0]))
}

pub(crate) fn encode_pastetoggle(
    value: &rv_engine::ByteText,
    script_id: Option<u32>,
) -> (Vec<u8>, bool) {
    let mut encoded = Vec::new();
    let mut missing_script = false;
    let mut offset = 0;
    let input = value.as_str();
    while offset < input.len() {
        let tail = &input[offset..];
        if let Some((name, rest, modifiers)) = bracket(tail, false) {
            if name.eq_ignore_ascii_case("sid") && modifiers == 0 {
                if let Some(id) = script_id {
                    encoded.extend([128, 253, b'R']);
                    encoded.extend(id.to_string().bytes());
                    encoded.push(b'_');
                    offset = input.len() - rest.len();
                    continue;
                }
                missing_script = true;
            }
            let key = if name.eq_ignore_ascii_case("leader") && modifiers == 0 {
                Some((i32::from(b'\\'), 0))
            } else if name.eq_ignore_ascii_case("tab") && modifiers & 2 != 0 {
                Some((-(i32::from(b'k') + i32::from(b'B') * 256), modifiers & !2))
            } else {
                key_components(name, modifiers, |_| false)
            };
            if let Some((key, modifiers)) = key {
                if modifiers != 0 {
                    encoded.extend([128, 252, modifiers]);
                }
                if key < 0 {
                    let [low, high] = (key.unsigned_abs() as u16).to_le_bytes();
                    encoded.extend([128, low, high]);
                } else {
                    encode_paste_characters(&mut encoded, &legacy_character(key as u32));
                }
                offset = input.len() - rest.len();
                continue;
            }
        }
        let unit = tail.chars().next().unwrap();
        let end = offset + unit.len_utf8();
        encode_paste_characters(&mut encoded, &value.slice(offset..end).to_bytes());
        offset = end;
    }
    (encoded, missing_script)
}

fn encode_paste_characters(output: &mut Vec<u8>, characters: &[u8]) {
    for &byte in characters {
        if byte == 128 {
            output.extend([128, 254, b'X']);
        } else {
            output.push(byte);
        }
    }
}

pub(crate) fn pastetoggle_text(bytes: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    for key in rv_engine::decode_pastetoggle(bytes) {
        let (code, modifiers) = (key.code, key.modifiers);
        if key.raw {
            output.push(if code == 128 { b'X' } else { code as u8 });
        } else if code < 32 || code == 127 || modifiers != 0 {
            output.extend(special_key_bytes(code, modifiers));
        } else {
            output.extend(legacy_character(code as u32));
        }
    }
    output
}

pub(crate) fn option_key_text(value: i64) -> Vec<u8> {
    let code = value as i32;
    let named = if code < 0 {
        let key = code.unsigned_abs();
        code == -(i32::from(key as u8) + 256 * i32::from((key >> 8) as u8))
            && names::special([key as u8, (key >> 8) as u8]).is_some()
    } else {
        u8::try_from(code).ok().and_then(names::character).is_some()
    };
    let mut bytes = if value < 0 || named {
        special_key_bytes(code, 0)
    } else if value == 0 {
        b"0".to_vec()
    } else {
        let (prefix, code) = if code < 0 {
            ("~@", (code.wrapping_neg() & 255) as u32)
        } else {
            ("", code as u32)
        };
        let mut bytes = prefix.as_bytes().to_vec();
        if (32..=126).contains(&code) || (160..=255).contains(&code) {
            bytes.push(code as u8);
        } else if code < 128 {
            bytes.extend_from_slice(&[b'^', code as u8 ^ 0x40]);
        } else if code < 256 {
            bytes.extend_from_slice(format!("<{code:02x}>").as_bytes());
        } else {
            bytes.extend_from_slice(format!("<{:04x}>", code & 0xffff).as_bytes());
        }
        bytes
    };
    if let Some(end) = bytes.iter().position(|byte| *byte == 0) {
        bytes.truncate(end);
    }
    // #TODO(agent): UNVERIFIED verify the complete configurable-key/input matrix and numeric literal fallback.
    bytes
}

fn split(raw: &str, load: impl FnMut([u8; 2]) -> bool) -> Option<([u8; 2], &str)> {
    let bytes = raw.as_bytes();
    if bytes.starts_with(b"t_") && bytes.len() >= 4 {
        return Some(([bytes[2], bytes[3]], raw.get(4..)?));
    }
    if bytes.starts_with(b"<t_") && bytes.get(5) == Some(&b'>') {
        return Some(([bytes[3], bytes[4]], raw.get(6..)?));
    }
    let (name, suffix, modifiers) = bracket(raw, true)?;
    Some((name_id(name, modifiers, load)?, suffix))
}
fn assignment_value(suffix: &str) -> Option<&str> {
    suffix
        .strip_prefix("+=")
        .or_else(|| suffix.strip_prefix("^="))
        .or_else(|| suffix.strip_prefix("-="))
        .or_else(|| suffix.strip_prefix('='))
        .or_else(|| suffix.strip_prefix(':'))
}
// Completion uses get_special_key_code, which accepts table names rather than
// the modifier parsing used by :set execution.
pub(crate) fn complete_value(
    editor: &Editor,
    word: &ByteText,
    start: usize,
    boolean: bool,
) -> Option<rv_engine::CommandLineCompletion> {
    use rv_engine::CommandLineCompletion;
    let mut bracket_value = None;
    let mut loaded_code = None;
    let native_suffix;
    let text = word.as_str();
    let (name, suffix) = if text.starts_with("t_") {
        let bytes = word.to_bytes();
        let (name, end) = direct_name(&bytes).ok()??;
        native_suffix = ByteText::from_bytes(&bytes[end..]);
        (name, native_suffix.as_str())
    } else if let Some(inner) = text.strip_prefix('<') {
        let Some(end) = inner.find('>') else {
            return Some(CommandLineCompletion::Unavailable);
        };
        let key = &inner[..end];
        let name = if key.starts_with("t_") {
            let bytes = word.slice(1..word.len()).to_bytes();
            let [b't', b'_', first, second, ..] = bytes.as_slice() else {
                return Some(CommandLineCompletion::Literal);
            };
            let name = [*first, *second];
            let current = editor.terminal_code(name).filter(|value| !value.is_empty());
            bracket_value = current;
            if current.is_none() {
                let Some(default) = default_termcap_entry(editor, name) else {
                    let report = missing_termcap_entry(editor, name);
                    return Some(CommandLineCompletion::InputDiagnostic(
                        report.display().to_owned(),
                    ));
                };
                bracket_value = Some(default);
                loaded_code = Some((name, default));
            }
            name
        } else {
            let name = key
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .next()
                .unwrap_or_default();
            let Some(key) = lookup::named(name) else {
                return Some(CommandLineCompletion::Literal);
            };
            let code = key.wrapping_neg() as u32;
            [code as u8, (code >> 8) as u8]
        };
        (name, &inner[end + 1..])
    } else {
        return None;
    };
    let completion = match assignment_value(suffix) {
        Some("") if !boolean => {
            let bytes = bracket_value
                .or_else(|| editor.terminal_code(name).filter(|value| !value.is_empty()))
                .or_else(|| {
                    if OUTPUT_CODES.contains(&name) {
                        editor.output_terminal_code(name)
                    } else {
                        None
                    }
                })
                .unwrap_or_default();
            CommandLineCompletion::Matches {
                start: start + word.len(),
                matches: vec![crate::completion::escape_option_value(bytes)],
            }
        }
        Some(_) if !boolean => CommandLineCompletion::Literal,
        _ => CommandLineCompletion::Unavailable,
    };
    Some(match loaded_code {
        Some((name, bytes)) => CommandLineCompletion::WithTerminalCode {
            name,
            bytes: bytes.to_vec(),
            completion: Box::new(completion),
        },
        None => completion,
    })
}
pub(super) fn accepts_quoted_tab(raw: &str) -> bool {
    split(raw, |_| true).is_some_and(|(_, suffix)| assignment_value(suffix).is_some())
}
fn direct_name(bytes: &[u8]) -> Result<Option<([u8; 2], usize)>, &'static str> {
    match bytes {
        [b't', b'_', first, second, ..] => Ok(Some(([*first, *second], 4))),
        [b'<', b't', b'_', first, second, b'>', ..] => Ok(Some(([*first, *second], 6))),
        [b'<', b't', b'_', _, _, ..] => Err("E474: Invalid argument"),
        _ => Ok(None),
    }
}
pub(super) fn is_name(word: &ByteText) -> bool {
    let text = word.as_str();
    if text.starts_with("t_") || text.starts_with("<t_") {
        let bytes = word.to_bytes();
        return direct_name(&bytes)
            .is_ok_and(|name| name.is_some_and(|(_, end)| end == bytes.len()));
    }
    if let Some((name, modifiers, suffix)) = terminal_alias(word) {
        return suffix.is_empty() && simplify_terminal_alias(name, modifiers).is_some();
    }
    split(text, |_| true).is_some_and(|(_, suffix)| suffix.is_empty())
}

fn terminal_alias(raw: &ByteText) -> Option<([u8; 2], u8, ByteText)> {
    if !raw.as_str().starts_with('<') {
        return None;
    }
    let bytes = raw.to_bytes();
    let (name, modifiers) = bracketed_terminal_alias(&bytes)?;
    // :set uses the first '>' as the suffix boundary, even when the key
    // lexer consumed a '>' as part of the terminal code name.
    let closing = bytes.iter().position(|&byte| byte == b'>')?;
    Some((name, modifiers, ByteText::from_bytes(&bytes[closing + 1..])))
}

fn bracketed_terminal_alias(bytes: &[u8]) -> Option<([u8; 2], u8)> {
    let (name, modifiers, tail) = terminal_name_parts(bytes)?;
    let end = tail
        .iter()
        .position(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_')?;
    (tail[end] == b'>' && !name.contains(&0)).then_some((name, modifiers))
}

fn simplify_terminal_alias(name: [u8; 2], mut modifiers: u8) -> Option<[u8; 2]> {
    let name = rv_engine::simplify_terminal_code(name, &mut modifiers);
    (modifiers == 0).then_some(name)
}

fn default_termcap_entry(editor: &Editor, name: [u8; 2]) -> Option<&[u8]> {
    editor
        .default_terminal_code(name)
        .filter(|value| !value.is_empty())
        .or_else(|| {
            // The termcap string lookup cannot load the numeric color count.
            if name == *b"Co" {
                return None;
            }
            editor.default_output_terminal_code(name)
        })
        .filter(|value| !value.is_empty())
}

fn restore_termcap_entry(editor: &mut Editor, name: [u8; 2]) -> Result<(), String> {
    let bytes = default_termcap_entry(editor, name).ok_or("E522: Not found in termcap")?;
    editor.set_terminal_code(name, bytes.to_vec());
    Ok(())
}

fn load_termcap_entry(
    editor: &mut Editor,
    name: [u8; 2],
    messages: &mut Vec<rv_engine::MessageLine>,
    silence: ExSilence,
) -> bool {
    if editor
        .terminal_code(name)
        .is_some_and(|code| !code.is_empty())
        || restore_termcap_entry(editor, name).is_ok()
    {
        return true;
    }
    if editor.ex_is_interactive() && silence != ExSilence::MessagesAndErrors {
        messages.push(missing_termcap_entry(editor, name).with_ex_error());
    }
    false
}

pub(super) fn execute(
    editor: &mut Editor,
    raw_text: &rv_engine::ByteText,
    word: &rv_engine::ByteText,
    messages: &mut Vec<rv_engine::MessageLine>,
    silence: ExSilence,
) -> Result<bool, String> {
    let hidden = silence != ExSilence::Inherit;
    let raw = raw_text.as_str();
    let direct = if raw.starts_with("t_") || raw.starts_with("<t_") {
        let bytes = raw_text.to_bytes();
        direct_name(&bytes)?.map(|(name, end)| (name, ByteText::from_bytes(&bytes[end..])))
    } else {
        None
    };
    let (name, suffix_text, output) = if let Some((name, suffix)) = direct {
        (name, suffix, OUTPUT_CODES.contains(&name))
    } else if let Some((name, modifiers, suffix)) = terminal_alias(raw_text) {
        if !load_termcap_entry(editor, name, messages, silence) {
            return Err("E518: Unknown option".into());
        }
        let name = simplify_terminal_alias(name, modifiers).ok_or("E518: Unknown option")?;
        (name, suffix, false)
    } else if let Some((name, suffix)) = split(raw, |_| false) {
        (
            name,
            raw_text.slice(raw.len() - suffix.len()..raw.len()),
            false,
        )
    } else {
        return Ok(false);
    };
    let suffix = suffix_text.as_str();
    let trimmed_suffix = suffix.trim_start_matches([' ', '\t']);
    let spaced_query = trimmed_suffix == "!" && trimmed_suffix.len() != suffix.len();
    let suffix = trimmed_suffix;
    if output {
        if spaced_query {
            if !hidden {
                super::emit_option_report(editor, messages, output_code_report(editor, name));
            }
        } else {
            execute_output(editor, name, word, messages, hidden)?;
        }
        return Ok(true);
    }
    if matches!(suffix, "&" | "&vi" | "&vim") {
        let result = restore_termcap_entry(editor, name);
        editor.request_terminal_redraw();
        if result.is_err() && editor.ex_is_interactive() && silence != ExSilence::MessagesAndErrors
        {
            messages.push(missing_termcap_entry(editor, name));
        }
        return result.map(|()| true);
    }
    if suffix.starts_with('>') {
        return Err(if editor
            .terminal_code(name)
            .is_some_and(|code| !code.is_empty())
        {
            "E488: Trailing characters"
        } else {
            "E846: Key code not set"
        }
        .into());
    }
    if matches!(suffix, "" | "?") || spaced_query {
        let code = editor
            .terminal_code(name)
            .filter(|code| !code.is_empty())
            .ok_or("E846: Key code not set")?;
        if !hidden {
            messages.push(key_code_report(name, code));
        }
        return Ok(true);
    }
    let value = assignment_value(suffix);
    let Some(value) = value else {
        return Err(if !matches!(suffix.as_bytes().first(), Some(b'?' | b'&'))
            && editor
                .terminal_code(name)
                .is_none_or(|code| code.is_empty())
        {
            "E846: Key code not set"
        } else {
            "E488: Trailing characters"
        }
        .into());
    };
    editor.set_terminal_code(
        name,
        suffix_text
            .slice(suffix_text.len() - value.len()..suffix_text.len())
            .to_bytes(),
    );
    editor.request_terminal_redraw();
    Ok(true)
}

fn missing_termcap_entry(editor: &Editor, name: [u8; 2]) -> rv_engine::MessageLine {
    let bytes = [
        b"E436: No \"".as_slice(),
        name.as_slice(),
        b"\" entry in termcap",
    ]
    .concat();
    rv_engine::format_native_message(
        &bytes,
        editor.file_options().format == rv_engine::FileFormat::Mac,
    )
}

fn key_code_report(name: [u8; 2], code: &[u8]) -> rv_engine::MessageLine {
    let mut label = if name[0] > b'~' {
        b"     ".to_vec()
    } else {
        [b't', b'_', name[0], name[1], b' '].to_vec()
    };
    let (prefix, display_name) = modifiers::alias(name).unwrap_or(("", name));
    let key_name = if display_name[0] == 242 {
        Some(
            names::character(display_name[1])
                .map(str::to_owned)
                .unwrap_or_else(|| match name[1] {
                    0..=31 => format!("C-{}", char::from(name[1] + b'@')),
                    127 => "^?".into(),
                    value => char::from(value).to_string(),
                }),
        )
    } else {
        names::special(display_name).map(str::to_owned)
    };
    let key_name = key_name.or_else(|| {
        (!prefix.is_empty()).then(|| {
            format!(
                "t_{}{}",
                char::from(display_name[0]),
                char::from(display_name[1])
            )
        })
    });
    if let Some(key_name) = key_name {
        label.push(b'<');
        label.extend(prefix.bytes());
        label.extend(key_name.bytes());
        label.push(b'>');
    }
    if let Some(end) = label.iter().position(|&byte| byte == 0) {
        label.truncate(end);
    }
    label.push(b' ');
    label.resize(label.len().max(17), b' ');
    display_code(code, label)
}

fn output_code_report(editor: &Editor, name: [u8; 2]) -> rv_engine::MessageLine {
    let bytes = editor.output_terminal_code(name).unwrap_or_default();
    let label = format!("  t_{}{}=", char::from(name[0]), char::from(name[1]));
    let mac = editor.file_options().format == rv_engine::FileFormat::Mac;
    rv_engine::format_highlighted_message(bytes, mac).with_prefix(&label)
}

pub(super) fn list(
    editor: &mut Editor,
    messages: &mut Vec<rv_engine::MessageLine>,
    target: rv_engine::OptionTarget,
    one_column: bool,
) {
    const KEY_GUTTER: usize = 2;
    const SHORT_KEY_COLUMN: usize = 27;
    const MEDIUM_KEY_COLUMN: usize = 40;
    super::emit_option_title(editor, messages, "--- Terminal codes ---");
    let width = editor.ambiwidth();
    if target == rv_engine::OptionTarget::Both {
        let (short, long): (Vec<_>, Vec<_>) = OUTPUT_CODES
            .iter()
            .map(|&name| output_code_report(editor, name))
            .partition(|report| !one_column && width.width(report.display()) <= 19);
        super::emit_option_columns(editor, messages, &short, 20, 0);
        for report in long {
            super::emit_option_report(editor, messages, report);
        }
    }

    let mut keys: Vec<_> = editor
        .effective_terminal_codes()
        .filter(|(_, code)| !code.is_empty())
        .collect();
    if keys.is_empty() {
        return;
    }
    keys.sort_unstable_by_key(|&(name, _)| name);
    let mut short = Vec::new();
    let mut medium = Vec::new();
    let mut long = Vec::new();
    for (name, code) in keys {
        let report = key_code_report(name, code);
        let length = width.width(report.display()) + KEY_GUTTER;
        if one_column || length > MEDIUM_KEY_COLUMN {
            long.push(report);
        } else if length <= SHORT_KEY_COLUMN {
            short.push(report);
        } else {
            medium.push(report);
        }
    }
    super::emit_option_report(
        editor,
        messages,
        rv_engine::MessageLine::title("--- Terminal keys ---"),
    );
    super::emit_option_columns(editor, messages, &short, SHORT_KEY_COLUMN, KEY_GUTTER);
    super::emit_option_columns(editor, messages, &medium, MEDIUM_KEY_COLUMN, KEY_GUTTER);
    for report in long {
        super::emit_option_report(editor, messages, report);
    }
}

fn execute_output(
    editor: &mut Editor,
    name: [u8; 2],
    word: &rv_engine::ByteText,
    messages: &mut Vec<rv_engine::MessageLine>,
    hidden: bool,
) -> Result<(), String> {
    let (_, suffix) = split(word.as_str(), |_| false).expect("output termcap word");
    match suffix {
        "" | "?" => {
            if !hidden {
                super::emit_option_report(editor, messages, output_code_report(editor, name));
            }
            return Ok(());
        }
        "&" | "&vi" | "&vim" => {
            editor.reset_output_terminal_code(name);
            return Ok(());
        }
        "<" => return Ok(()),
        _ => {}
    }
    let value = assignment_value(suffix).ok_or("E488: Trailing characters")?;
    let operand = word.slice(word.len() - value.len()..word.len()).to_bytes();
    let old = editor.output_terminal_code(name).unwrap_or_default();
    let bytes = match suffix.as_bytes() {
        [b'+', b'=', ..] => [old, &operand].concat(),
        [b'^', b'=', ..] => [&operand, old].concat(),
        [b'-', b'=', ..] => {
            let mut result = old.to_vec();
            if !operand.is_empty()
                && let Some(at) = old.windows(operand.len()).position(|part| part == operand)
            {
                result.drain(at..at + operand.len());
            }
            result
        }
        _ => operand,
    };
    let missing_cursor_address = name == *b"cm" && bytes.first().is_none_or(|&byte| byte == 0);
    editor.set_output_terminal_code(name, bytes);
    if missing_cursor_address {
        return Err("E437: terminal capability \"cm\" required".into());
    }
    Ok(())
}

// These names are ordinary output capability options, not input key codes.
const OUTPUT_CODES: &[[u8; 2]] = &[
    *b"AB", *b"AF", *b"AU", *b"AL", *b"al", *b"bc", *b"BE", *b"BD", *b"cd", *b"ce", *b"cl", *b"cm",
    *b"Ce", *b"Co", *b"CS", *b"Cs", *b"cs", *b"CV", *b"da", *b"db", *b"DL", *b"dl", *b"EC", *b"EI",
    *b"fs", *b"fd", *b"fe", *b"GP", *b"IE", *b"IS", *b"ke", *b"ks", *b"le", *b"mb", *b"md", *b"me",
    *b"mr", *b"ms", *b"nd", *b"op", *b"RF", *b"RB", *b"RC", *b"RI", *b"Ri", *b"RS", *b"RT", *b"RV",
    *b"Sb", *b"SC", *b"se", *b"Sf", *b"SH", *b"SI", *b"Si", *b"so", *b"SR", *b"sr", *b"ST", *b"Te",
    *b"te", *b"TE", *b"ti", *b"TI", *b"Ts", *b"ts", *b"u7", *b"ue", *b"us", *b"ut", *b"vb", *b"ve",
    *b"vi", *b"VS", *b"vs", *b"WP", *b"WS", *b"xn", *b"xs", *b"ZH", *b"ZR", *b"8f", *b"8b", *b"8u",
];

fn display_code(bytes: &[u8], mut label: Vec<u8>) -> rv_engine::MessageLine {
    use rv_engine::{MessageHighlight, MessageLine, MessageStyle};
    let mut text = String::from_utf8_lossy(&label).into_owned();
    let label_end = text.len();
    let mut highlights = Vec::new();
    let mut offset = 0;
    while offset < bytes.len() {
        let remaining = &bytes[offset..];
        let valid = match std::str::from_utf8(remaining) {
            Ok(value) => value,
            Err(error) if error.valid_up_to() > 0 => {
                std::str::from_utf8(&remaining[..error.valid_up_to()]).expect("valid prefix")
            }
            Err(_) => {
                let start = text.len();
                text.push_str(&format!("<{:02x}>", remaining[0]));
                highlights.push(MessageHighlight {
                    display: start..text.len(),
                    style: MessageStyle::SpecialKey,
                });
                offset += 1;
                continue;
            }
        };
        for c in valid.chars() {
            let start = text.len();
            match c {
                '\n' => text.push_str("^@"),
                '\0'..='\u{1f}' => {
                    text.push('^');
                    text.push(char::from(c as u8 + b'@'));
                }
                '\u{7f}' => text.push_str("^?"),
                '\u{80}'..='\u{9f}' => text.push_str(&format!("<{:02x}>", c as u32)),
                _ if rv_engine::native_unprintable(c as u32) => {
                    text.push_str(&format!("<{:04x}>", c as u32));
                }
                _ => {
                    text.push(c);
                    continue;
                }
            }
            highlights.push(MessageHighlight {
                display: start..text.len(),
                style: MessageStyle::SpecialKey,
            });
        }
        offset += valid.len();
    }
    label.extend_from_slice(&text.as_bytes()[label_end..]);
    MessageLine::new(label, text).with_highlights(highlights)
}

pub(super) fn mapping_name(text: &str) -> Option<(&str, &str)> {
    let (_, suffix, _) = bracket(text, false)?;
    let end = text.len() - suffix.len();
    Some((&text[1..end - 1], suffix))
}

pub(crate) fn mapping_terminal_name(raw: &[u8]) -> Option<([u8; 2], u8, usize)> {
    let (name, modifiers, tail) = terminal_name_parts(raw)?;
    let tail = tail.strip_prefix(b">")?;
    Some((name, modifiers, raw.len() - tail.len()))
}

fn terminal_name_parts(raw: &[u8]) -> Option<([u8; 2], u8, &[u8])> {
    let inner = raw.strip_prefix(b"<")?;
    let inner = inner.strip_prefix(b"*").unwrap_or(inner);
    let start = inner
        .iter()
        .position(|byte| !byte.is_ascii_alphanumeric() && *byte != b'-')?
        .checked_sub(1)?;
    let prefixes = &inner[..start];
    let modifiers = if prefixes.is_empty() {
        0
    } else {
        modifier_mask(prefixes.strip_suffix(b"-")?)?
    };
    let [b't', b'_', first, second, tail @ ..] = &inner[start..] else {
        return None;
    };
    Some(([*first, *second], modifiers, tail))
}

pub(crate) fn mapping_terminal_key(
    editor: &mut Editor,
    name: [u8; 2],
    modifiers: u8,
) -> Option<rv_engine::Key> {
    if editor
        .terminal_code(name)
        .is_none_or(|code| code.is_empty())
        && editor.reset_terminal_code(name).is_err()
    {
        return None;
    }
    Some(rv_engine::Key::from_terminal_code(name, modifiers))
}

pub(super) fn mapping_special(name: &str, simplify: bool) -> Option<rv_engine::Key> {
    let text = format!("<{name}>");
    let (base, _, modifiers) = bracket(&text, false)?;
    let code = if base.to_ascii_lowercase().starts_with("char-") {
        char_number(&base[5..])?
    } else if modifiers != 0 && base.chars().count() == 1 {
        base.chars().next()? as i32
    } else {
        lookup::named(base)?
    };
    if code == 9 && modifiers & 2 != 0 {
        return Some(rv_engine::Key::from_terminal_code(*b"kB", modifiers & !2));
    }
    if code >= 0 {
        if code == 0 {
            return None;
        }
        return Some(rv_engine::Key::from_character(
            char::from_u32(code as u32)?,
            modifiers,
            simplify,
        ));
    }
    let code = code.unsigned_abs();
    let name = [code as u8, (code >> 8) as u8];
    Some(rv_engine::Key::from_terminal_code(name, modifiers))
}
fn legacy_character(code: u32) -> Vec<u8> {
    rv_engine::ByteText::from_native_codepoint(code)
        .expect("nonnegative Vim character")
        .to_bytes()
}

fn special_key_bytes(mut code: i32, mut modifiers: u8) -> Vec<u8> {
    if code < 0 && code.unsigned_abs() as u8 == 242 {
        code = ((code.unsigned_abs() >> 8) & 255) as i32;
    }
    if code < 0 {
        let key = code.unsigned_abs();
        let name = [key as u8, (key >> 8) as u8];
        if modifiers::alias(name).is_some()
            || (code == -(i32::from(name[0]) + 256 * i32::from(name[1]))
                && names::special(name).is_some())
        {
            return display_special(name, modifiers).into_bytes();
        }
    }
    let text = if code < 0 {
        let key = code.unsigned_abs();
        [b"t_".as_slice(), &[key as u8, (key >> 8) as u8]].concat()
    } else {
        let name = u8::try_from(code).ok().and_then(names::character);
        if code > 0 && code < 32 && name.is_none() {
            modifiers |= 4;
            code += i32::from(b'@');
        }
        if let Some(name) = name {
            name.as_bytes().to_vec()
        } else if code == 0 {
            b"^@".to_vec()
        } else if code == 127 {
            b"^?".to_vec()
        } else {
            legacy_character(code as u32)
        }
    };
    let prefix = display_special(*b"k1", modifiers);
    [&prefix.as_bytes()[..prefix.len() - 3], &text, b">"].concat()
}

pub(crate) fn command_line_special_key(code: i32, modifiers: u8) -> rv_engine::ByteText {
    let mut bytes = special_key_bytes(code, modifiers);
    if let Some(end) = bytes.iter().position(|byte| *byte == 0) {
        bytes.truncate(end);
    }
    rv_engine::ByteText::from_bytes(&bytes)
}

pub(super) fn display_special(mut name: [u8; 2], mut modifiers: u8) -> String {
    if let Some((prefix, base)) = modifiers::alias(name) {
        modifiers |= if prefix == "S-" { 2 } else { 4 };
        name = base;
    }
    let mut text = String::from("<");
    for (mask, prefix) in [(8, "M-"), (16, "T-"), (4, "C-"), (2, "S-")] {
        if modifiers & mask != 0 {
            text.push_str(prefix);
        }
    }
    match modifiers & 96 {
        32 => text.push_str("2-"),
        64 => text.push_str("3-"),
        96 => text.push_str("4-"),
        _ => {}
    }
    if let Some(base) = names::special(name) {
        text.push_str(base);
    } else {
        text.push_str(&format!("t_{}{}", char::from(name[0]), char::from(name[1])));
    }
    text.push('>');
    text
}
