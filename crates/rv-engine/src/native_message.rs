mod arabic;

use crate::{ByteText, MessageLine};

pub(crate) fn decode_native_character(bytes: &[u8]) -> (u32, usize) {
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

pub(super) fn format_print_line(
    mut source: &[u8],
    metrics: crate::TextMetrics,
    list: bool,
    mac: bool,
) -> MessageLine {
    let ambiwidth = metrics.ambiwidth;
    let mut bytes = Vec::new();
    let mut display = String::new();
    let mut column = 0;
    let mut previous_raw_c1 = false;
    let mut print_controls = Vec::new();
    while !source.is_empty() {
        let (value, length) = decode_native_character(source);
        let mut end = length;
        let mut marks = String::new();
        let invalid = length == 1 && value >= 128;
        if !invalid {
            while end < source.len() {
                let (mark, size) = decode_native_character(&source[end..]);
                let Some(mark) = char::from_u32(mark).filter(|&c| crate::is_composing(c)) else {
                    break;
                };
                marks.push(mark);
                end += size;
            }
        }
        let original = &source[..end];
        source = &source[end..];
        if length == 1 && value == u32::from(b'\t') && !list {
            let spaces = metrics.tab_padding(column);
            bytes.resize(bytes.len() + spaces, b' ');
            display.extend(std::iter::repeat_n(' ', spaces));
            display.push_str(&marks);
            column += spaces;
        } else if length == 1 && (value < 32 || value == 127) {
            let control = if value == 13 && mac { 10 } else { value as u8 };
            bytes.extend_from_slice(&[b'^', control ^ 64]);
            display.push('^');
            display.push(char::from(control ^ 64));
            display.push_str(&marks);
            bytes.extend_from_slice(&original[length..]);
            column += 2;
        } else {
            let character = char::from_u32(value);
            if invalid {
                let mut encoded = [0; 4];
                bytes.extend_from_slice(
                    char::from(value as u8).encode_utf8(&mut encoded).as_bytes(),
                );
                column += 1;
            } else {
                bytes.extend_from_slice(original);
                column += match character {
                    Some('\0') => 4,
                    Some('\u{80}'..='\u{9f}') => 4,
                    Some(c) if c.is_ascii_control() => 2,
                    _ if crate::native_unprintable(value) => 6,
                    Some(c) => ambiwidth.width(c.encode_utf8(&mut [0; 4])).max(1),
                    None => 1,
                };
            }
            match character {
                Some('\u{80}'..='\u{9f}') => {
                    let start = display.len();
                    if !display.is_empty() {
                        display.push_str(&marks);
                    }
                    display.push_str("  ");
                    print_controls.push(crate::print_screen::PrintControl {
                        display: start..display.len(),
                        marks,
                        combining_only: false,
                    });
                }
                Some(c) if crate::is_composing(c) => {
                    if !display.is_empty() {
                        let start = display.len();
                        display.push(c);
                        display.push_str(&marks);
                        if previous_raw_c1 {
                            display.push_str("  ");
                            print_controls.push(crate::print_screen::PrintControl {
                                display: start..display.len(),
                                marks: format!("{c}{marks}"),
                                combining_only: true,
                            });
                        }
                    }
                }
                Some(c) if c.is_ascii_control() => {
                    display.push('^');
                    display.push(char::from(c as u8 ^ 64));
                    display.push_str(&marks);
                }
                _ if crate::native_unprintable(value) => {
                    use std::fmt::Write;
                    write!(display, "<{value:04x}>").expect("write to string");
                    display.push_str(&marks);
                }
                Some(c) => {
                    display.push(c);
                    display.push_str(&marks);
                }
                None => display.push('\u{fffd}'),
            }
        }
        previous_raw_c1 = invalid && (128..160).contains(&value);
    }
    if list {
        bytes.push(b'$');
        display.push('$');
    }
    MessageLine::new(bytes, display).with_print_controls(print_controls)
}

pub fn format_native_message(value: &[u8], mac: bool) -> MessageLine {
    format_message(value, mac, false)
}

pub fn format_highlighted_message(value: &[u8], mac: bool) -> MessageLine {
    format_message(value, mac, true)
}

fn format_message(value: &[u8], mac: bool, highlight_escapes: bool) -> MessageLine {
    let mut bytes = value;
    let mut output = String::new();
    let mut logical = Vec::new();
    let mut highlights = Vec::new();
    let mut first = true;
    let mut previous_invalid = false;
    let leading = !bytes.is_empty()
        && char::from_u32(decode_native_character(bytes).0).is_some_and(crate::is_composing);
    if leading {
        output.push(' ');
        logical.push(b' ');
    }
    while !bytes.is_empty() {
        let (c, length) = decode_native_character(bytes);
        let mut end = length;
        if length > 1 || bytes[0] < 0x80 {
            let mut previous = c;
            while end < bytes.len() {
                let (next, size) = decode_native_character(&bytes[end..]);
                if !(char::from_u32(next).is_some_and(crate::is_composing)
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
            || crate::native_unprintable(c));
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
        } else if crate::native_unprintable(c) {
            output.push_str(&format!("<{c:04x}>"));
        } else if let Ok(text) = std::str::from_utf8(&bytes[..end]) {
            output.push_str(text);
        } else {
            let mut at = 0;
            while at < end {
                let (value, size) = decode_native_character(&bytes[at..end]);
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
            if highlight_escapes {
                highlights.push(crate::MessageHighlight {
                    display: start..output.len(),
                    style: crate::MessageStyle::SpecialKey,
                });
            }
        }
        if printable
            && ((leading && first)
                || (previous_invalid && char::from_u32(c).is_some_and(crate::is_composing)))
        {
            output.push(' ');
        }
        previous_invalid = length == 1 && bytes[0] >= 0x80;
        first = false;
        bytes = &bytes[end..];
    }
    MessageLine::new(logical, output).with_highlights(highlights)
}

pub fn format_native_error(error: &str, argument: &ByteText, mac: bool) -> MessageLine {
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
        let (code, length) = decode_native_character(&bytes[at..]);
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
    let display = format_native_message(&bytes, mac);
    MessageLine::new(bytes, display.display().to_owned())
}

/// 本文のArabic字形だけを投影する。元の文字境界やbyte列は変更しない。
pub fn arabic_display(line: rv_core::Line<'_>, byte: usize, display: &str) -> Option<String> {
    // Only these lead bytes decode to U+0600..=U+06FF, counting the overlong
    // forms Native accepts; reject everything else before decoding.
    if !matches!(
        line.native_byte_at(byte)?,
        0xd8..=0xdb | 0xe0 | 0xf0 | 0xf8 | 0xfc
    ) {
        return None;
    }
    arabic_display_decoded(line, byte, display)
}

/// `arabic_display` for a caller that holds `source`, the stored grapheme that
/// starts at `byte`. Without raw bytes its first byte is the native lead byte,
/// so the precheck needs no random access into the line.
pub fn arabic_display_grapheme(
    line: rv_core::Line<'_>,
    byte: usize,
    source: &str,
    display: &str,
) -> Option<String> {
    if !line.has_raw_bytes() {
        debug_assert_eq!(
            line.native_byte_at(byte),
            source
                .as_bytes()
                .first()
                .map(|&b| if b == 0 { 10 } else { b }),
            "source grapheme must start at {byte}"
        );
        if !matches!(
            source.as_bytes().first(),
            Some(0xd8..=0xdb | 0xe0 | 0xf0 | 0xf8 | 0xfc)
        ) {
            return None;
        }
    }
    arabic_display(line, byte, display)
}

fn arabic_display_decoded(line: rv_core::Line<'_>, byte: usize, display: &str) -> Option<String> {
    let (base, end) = line.native_character(byte)?;
    if !(0x600..=0x6ff).contains(&base) || char::from_u32(base).is_some_and(crate::is_composing) {
        return None;
    }
    let previous_at = line.native_previous_byte(byte);
    if matches!(base, 0x622 | 0x623 | 0x625 | 0x627)
        && previous_at.and_then(|at| line.native_character(at)) == Some((0x644, byte))
    {
        return Some(String::new());
    }
    let previous = previous_at
        .and_then(|at| line.native_character(at))
        .map_or(0, |(value, _)| {
            if char::from_u32(value).is_some_and(crate::is_composing) {
                0
            } else {
                value
            }
        });
    let mut marks: Vec<_> = display.chars().skip(1).map(u32::from).collect();
    if base == 0x644
        && marks.is_empty()
        && let Some((alef @ (0x622 | 0x623 | 0x625 | 0x627), _)) = line.native_character(end)
    {
        marks.push(alef);
    }
    let next = line
        .native_next_byte(byte)
        .and_then(|at| line.native_character(at))
        .map_or((0, None), |(value, end)| {
            (value, line.native_character(end).map(|(mark, _)| mark))
        });
    let shaped = arabic::shape(base, &mut marks, next, previous);
    Some(
        std::iter::once(shaped)
            .chain(marks)
            .filter_map(char::from_u32)
            .collect(),
    )
}

struct ScreenUnit {
    base: u32,
    marks: Vec<u32>,
    invalid: bool,
    printable: bool,
}
pub(crate) fn native_screen_text(value: &[u8]) -> ByteText {
    let mut source = value;
    let mut units = Vec::new();
    while !source.is_empty() {
        let (base, length) = decode_native_character(source);
        let invalid = length == 1 && source[0] >= 128;
        let printable = !(invalid
            || base < 32
            || (127..160).contains(&base)
            || crate::native_unprintable(base));
        let mut end = length;
        let mut marks = Vec::new();
        if !invalid {
            while end < source.len() {
                let (mark, size) = decode_native_character(&source[end..]);
                if (size == 1 && source[end] >= 128)
                    || !(char::from_u32(mark).is_some_and(crate::is_composing)
                        || (end == length
                            && base == 0x644
                            && matches!(mark, 0x622 | 0x623 | 0x625 | 0x627)))
                {
                    break;
                }
                if marks.len() < 6 {
                    marks.push(mark);
                }
                end += size;
            }
        }
        units.push(ScreenUnit {
            base,
            marks,
            invalid,
            printable,
        });
        source = &source[end..];
    }
    let mut output = Vec::new();
    for (at, unit) in units.iter().enumerate() {
        if unit.invalid {
            output.push(unit.base as u8);
            continue;
        }
        if !unit.printable {
            let bytes = ByteText::from_native_codepoint(unit.base)
                .expect("native character")
                .to_bytes();
            output.extend(format_native_message(&bytes, false).bytes());
            continue;
        }
        let previous = at
            .checked_sub(1)
            .map(|i| &units[i])
            .filter(|u| u.printable)
            .map_or(0, |u| u.base);
        let next = units
            .get(at + 1)
            .filter(|u| u.printable)
            .map_or((0, None), |u| (u.base, u.marks.first().copied()));
        let mut marks = unit.marks.clone();
        let base = arabic::shape(unit.base, &mut marks, next, previous);
        for code in std::iter::once(base).chain(marks) {
            output.extend(
                ByteText::from_native_codepoint(code)
                    .expect("native character")
                    .to_bytes(),
            );
        }
    }
    ByteText::from_bytes(&output)
}
pub(crate) fn format_native_screen_message(value: &[u8]) -> MessageLine {
    format_native_message(&native_screen_text(value).to_bytes(), false)
}

fn native_file_units(value: &[u8], ambiwidth: crate::Ambiwidth) -> Vec<(usize, usize, usize)> {
    let mut units = Vec::new();
    let mut at = 0;
    while at < value.len() {
        let (code, length) = decode_native_character(&value[at..]);
        let invalid = length == 1 && value[at] >= 128;
        let width = if invalid || (length > 1 && code == 0) || (128..160).contains(&code) {
            4
        } else if code < 32 || code == 127 {
            2
        } else if crate::native_unprintable(code) {
            6
        } else {
            char::from_u32(code).map_or(1, |c| ambiwidth.width(c.encode_utf8(&mut [0; 4])).max(1))
        };
        let mut end = at + length;
        if !invalid {
            while end < value.len() {
                let (next, size) = decode_native_character(&value[end..]);
                if (size == 1 && value[end] >= 128)
                    || !(char::from_u32(next).is_some_and(crate::is_composing)
                        || (code == 0x644
                            && end == at + length
                            && matches!(next, 0x622 | 0x623 | 0x625 | 0x627)))
                {
                    break;
                }
                end += size;
            }
        }
        units.push((end, width, if value[at] < 128 { 1 } else { width }));
        at = end;
    }
    units
}
pub(crate) fn native_file_message_width(value: &[u8], ambiwidth: crate::Ambiwidth) -> usize {
    native_file_units(value, ambiwidth)
        .iter()
        .map(|unit| unit.1)
        .sum()
}
pub(crate) fn truncate_native_file_message(
    value: &[u8],
    room: usize,
    ambiwidth: crate::Ambiwidth,
) -> ByteText {
    if value.len() <= room {
        return ByteText::from_bytes(value);
    }
    let units = native_file_units(value, ambiwidth);
    let mut width = units.iter().map(|unit| unit.1).sum::<usize>();
    if width <= room {
        return ByteText::from_bytes(value);
    }
    let mut start = 0;
    for (end, _, removed) in units {
        width = width.saturating_sub(removed);
        start = end;
        if width < room {
            break;
        }
    }
    let mut bytes = vec![b'<'];
    bytes.extend_from_slice(&value[start..]);
    ByteText::from_bytes(&bytes)
}

pub fn truncate_native_message(value: &[u8], room: usize, ambiwidth: crate::Ambiwidth) -> ByteText {
    let mut units = Vec::new();
    let mut at = 0;
    while at < value.len() {
        let (code, length) = decode_native_character(&value[at..]);
        let invalid = length == 1 && value[at] >= 128;
        let width = if invalid || (length > 1 && code == 0) || (128..160).contains(&code) {
            4
        } else if code < 32 || code == 127 {
            2
        } else if crate::native_unprintable(code) {
            6
        } else {
            char::from_u32(code).map_or(1, |c| ambiwidth.width(c.encode_utf8(&mut [0; 4])).max(1))
        };
        let mut end = at + length;
        if !invalid {
            let mut previous = code;
            while end < value.len() {
                let (next, size) = decode_native_character(&value[end..]);
                if (size == 1 && value[end] >= 128)
                    || !(char::from_u32(next).is_some_and(crate::is_composing)
                        || (previous == 0x644 && matches!(next, 0x622 | 0x623 | 0x625 | 0x627)))
                {
                    break;
                }
                previous = next;
                end += size;
            }
        }
        units.push((at, end, width));
        at = end;
    }
    if room < 3 || units.iter().map(|u| u.2).sum::<usize>() <= room {
        return ByteText::from_bytes(value);
    }
    let available = room - 3;
    let mut used = 0;
    let mut prefix = 0;
    for &(_, end, width) in &units {
        if used + width > available / 2 {
            break;
        }
        used += width;
        prefix = end;
    }
    let mut suffix = value.len();
    for &(start, _, width) in units.iter().rev() {
        if used + width > available || start == 0 {
            break;
        }
        used += width;
        suffix = start;
    }
    if suffix <= prefix + 3 {
        return ByteText::from_bytes(value);
    }
    let mut bytes = value[..prefix].to_vec();
    bytes.extend_from_slice(b"...");
    bytes.extend_from_slice(&value[suffix..]);
    ByteText::from_bytes(&bytes)
}

#[cfg(test)]
mod arabic_display_tests {
    use super::*;

    #[test]
    fn lead_byte_precheck_matches_full_decoding() {
        let sources: [&[u8]; 9] = [
            "Aبلاب لا َب پچژ".as_bytes(),
            "日本語 e\u{301} 😀\tx\u{85}".as_bytes(),
            // Raw and overlong forms Native still decodes into U+0600..=U+06FF.
            b"\xd8\xa8\xd9\x84\xd8\xa7",
            b"\xe0\x98\xa8\xe0\x99\x84\xe0\x98\xa7",
            b"\xf0\x80\x98\xa8 \xf8\x80\x80\x98\xa8 \xfc\x80\x80\x80\x98\xa8",
            b"\xd8\xd8\xa8\xdb\xbf\xdc\x80\xdf\xbf",
            b"\xe0\x98\xf0\x80\x98\xf8\xfc\x80",
            b"\xd9\x84\xe0\x98\xa7\xd9\x84\xd8\xa2",
            b"",
        ];
        let mut shaped = 0;
        for source in sources {
            let text = rv_core::ByteText::from_bytes(source);
            let empty = text.is_empty();
            let buffer = rv_core::Buffer::with_empty_buffer(text, empty);
            let line = buffer.line_content(0).unwrap();
            for byte in 0..=line.len_bytes() + 1 {
                for display in ["", "x", "\u{64e}", "x\u{64e}\u{650}"] {
                    shaped += usize::from(arabic_display(line, byte, display).is_some());
                    assert_eq!(
                        arabic_display(line, byte, display),
                        arabic_display_decoded(line, byte, display),
                        "{source:?} at {byte} with {display:?}"
                    );
                }
            }
        }
        assert!(shaped > 0);
    }
}
