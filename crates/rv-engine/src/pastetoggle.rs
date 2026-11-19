use crate::{ByteText, Key, NativeCodepoint};

const SPECIAL: u8 = 128;

pub struct PastetoggleKey {
    pub code: i32,
    pub modifiers: u8,
    pub raw: bool,
}

/// Decode the legacy key stream stored in 'pastetoggle'. Negative codes
/// represent a pair of termcap name bytes and may also carry modifiers.
pub fn decode_pastetoggle(bytes: &[u8]) -> Vec<PastetoggleKey> {
    let mut output = Vec::new();
    let mut plain = Vec::new();
    let mut modifiers = 0;
    let mut rest = bytes;
    while let Some((&byte, tail)) = rest.split_first() {
        rest = tail;
        if byte == SPECIAL
            && let [first, second, tail @ ..] = rest
        {
            rest = tail;
            if (*first, *second) != (254, b'X') {
                push_characters(&mut output, &plain, &mut modifiers);
                plain.clear();
                if *first == 252 {
                    modifiers = *second;
                } else {
                    let code = -(i32::from(*first) + i32::from(*second) * 256);
                    output.push(PastetoggleKey {
                        code,
                        modifiers: std::mem::take(&mut modifiers),
                        raw: false,
                    });
                }
                continue;
            }
        }
        plain.push(byte);
    }
    push_characters(&mut output, &plain, &mut modifiers);
    output
}

fn push_characters(output: &mut Vec<PastetoggleKey>, bytes: &[u8], modifiers: &mut u8) {
    let text = ByteText::from_bytes(bytes);
    let mut offset = 0;
    while offset < text.len() {
        let (code, width, raw) = text.raw_utf8_at(offset).map_or_else(
            || {
                let character = text.as_str()[offset..].chars().next().unwrap();
                (
                    u32::from(character),
                    character.len_utf8(),
                    text.raw_byte_at(offset).is_some(),
                )
            },
            |(code, width)| (code, width, false),
        );
        output.push(PastetoggleKey {
            code: code as i32,
            modifiers: std::mem::take(modifiers),
            raw,
        });
        offset += width;
    }
}

pub(super) fn key(code: i32, modifiers: u8) -> Key {
    if code < 0 {
        let name = (code.unsigned_abs() as u16).to_le_bytes();
        Key::from_terminal_code(name, modifiers)
    } else if let Some(character) = char::from_u32(code as u32) {
        Key::from_character(character, modifiers, true)
    } else {
        Key::from_native(NativeCodepoint::new(code as u32).expect("31-bit paste toggle character"))
    }
}
