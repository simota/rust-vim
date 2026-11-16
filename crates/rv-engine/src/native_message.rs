use crate::{ByteText, MessageLine};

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

pub fn format_native_message(value: &[u8], mac: bool) -> MessageLine {
    let mut bytes = value;
    let mut output = String::new();
    let mut logical = Vec::new();
    let mut first = true;
    let mut previous_invalid = false;
    let leading = !bytes.is_empty()
        && char::from_u32(option_character(bytes).0).is_some_and(crate::is_composing);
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
                || (previous_invalid && char::from_u32(c).is_some_and(crate::is_composing)))
        {
            output.push(' ');
        }
        previous_invalid = length == 1 && bytes[0] >= 0x80;
        first = false;
        bytes = &bytes[end..];
    }
    MessageLine::new(logical, output)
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
    let display = format_native_message(&bytes, mac);
    MessageLine::new(bytes, display.display().to_owned())
}
