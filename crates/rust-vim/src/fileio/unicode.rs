use super::EncodeError;
use rv_core::{ByteText, Encoding};
use rv_engine::BadCharBehavior;

#[derive(Clone, Copy)]
struct Form {
    width: usize,
    little: bool,
    pairs: bool,
}
impl Form {
    fn named(name: &str) -> Option<Self> {
        Some(Self {
            width: match name {
                "ucs-4" | "ucs-4le" => 4,
                "ucs-2" | "ucs-2le" | "utf-16" | "utf-16le" => 2,
                _ => return None,
            },
            little: name.ends_with("le"),
            pairs: name.starts_with("utf-16"),
        })
    }
    fn read(self, bytes: &[u8]) -> u32 {
        bytes.iter().enumerate().fold(0, |value, (at, byte)| {
            value | (u32::from(*byte) << (8 * if self.little { at } else { self.width - at - 1 }))
        })
    }
    fn write(self, value: u32, bytes: &mut Vec<u8>) -> Result<(), EncodeError> {
        if self.width == 2 && value >= 0x10000 {
            if !self.pairs || value > 0x10ffff {
                return Err(EncodeError);
            }
            let value = value - 0x10000;
            self.write(0xd800 + (value >> 10), bytes)?;
            self.write(0xdc00 + (value & 0x3ff), bytes)?;
        } else {
            for at in 0..self.width {
                bytes.push(
                    (value >> (8 * if self.little { at } else { self.width - at - 1 })) as u8,
                );
            }
        }
        Ok(())
    }
    fn write_shell(self, value: u32, bytes: &mut Vec<u8>) -> Result<(), EncodeError> {
        let value = if self.width == 2 && !self.pairs {
            value & 0xffff
        } else if self.pairs && value >= 0x10000 {
            0x10000 + ((value - 0x10000) & 0xfffff)
        } else {
            value
        };
        self.write(value, bytes)
    }
}

pub(super) fn encoding_from_bom(bytes: &[u8]) -> Option<Encoding> {
    for (marker, name) in [
        (b"\xff\xfe\0\0".as_slice(), "ucs-4le"),
        (b"\0\0\xfe\xff", "ucs-4"),
        (b"\xff\xfe", "utf-16le"),
        (b"\xfe\xff", "utf-16"),
    ] {
        if bytes.starts_with(marker) {
            return Some(Encoding::Named(name.into()));
        }
    }
    bytes.starts_with(b"\xef\xbb\xbf").then_some(Encoding::Utf8)
}

pub(super) fn bom_length(name: &str, bytes: &[u8]) -> usize {
    if let Some(form) = Form::named(name) {
        let mut marker = Vec::new();
        form.write(0xfeff, &mut marker).unwrap();
        if bytes.starts_with(&marker) {
            marker.len()
        } else {
            0
        }
    } else if name.starts_with('u') && bytes.starts_with(b"\xef\xbb\xbf") {
        3
    } else {
        0
    }
}
pub(super) fn bom(name: &str) -> Option<Vec<u8>> {
    let form = Form::named(name)?;
    let mut bytes = Vec::new();
    form.write(0xfeff, &mut bytes).unwrap();
    Some(bytes)
}
fn native_bytes(mut value: u32) -> Vec<u8> {
    if (value as i32) < 0x80 {
        return vec![value as u8];
    }
    let width = match value {
        0x80..=0x7ff => 2,
        0x800..=0xffff => 3,
        0x10000..=0x1fffff => 4,
        0x200000..=0x3ffffff => 5,
        _ => 6,
    };
    let mut bytes = vec![0; width];
    for at in (1..width).rev() {
        bytes[at] = 0x80 | (value as u8 & 63);
        value >>= 6;
    }
    bytes[0] = ((0xffu16 << (8 - width)) as u8) | value as u8;
    bytes
}
pub(super) fn decode(
    input: &[u8],
    name: &str,
    bad: BadCharBehavior,
) -> Option<super::forced::Decoded> {
    let form = Form::named(name)?;
    let mut end = input.len() / form.width * form.width;
    if form.pairs && end >= 2 && (0xd800..=0xdbff).contains(&form.read(&input[end - 2..end])) {
        end -= 2;
    }
    let tail = end;
    let mut values = Vec::new();
    let mut warning = tail != input.len();
    // Native converts Unicode backwards: a trailing low surrogate consumes its
    // preceding word even when that word is not a high surrogate.
    while end > 0 {
        end -= form.width;
        let mut value = form.read(&input[end..end + form.width]);
        if form.pairs && (0xdc00..=0xdfff).contains(&value) {
            let leading = if end >= 2 {
                end -= 2;
                form.read(&input[end..end + 2])
            } else {
                0
            };
            value = 0x10000 + ((leading & 0x3ff) << 10) + (value & 0x3ff);
            if !(0xd800..=0xdbff).contains(&leading) {
                warning = true;
                match bad {
                    BadCharBehavior::Drop => continue,
                    BadCharBehavior::Keep => {}
                    BadCharBehavior::Replace(byte) => value = u32::from(byte),
                }
            }
        }
        values.push(value);
    }
    let mut text = ByteText::from("");
    for value in values.into_iter().rev() {
        if let Some(c) = char::from_u32(value) {
            text.push(c);
        } else {
            text.push_bytes(&native_bytes(value));
        }
    }
    let format_prefix_len = text.len();
    if bad == BadCharBehavior::Keep {
        text.push_bytes(&input[tail..]);
    }
    Some(super::forced::Decoded {
        text,
        replaced: warning,
        format_prefix_len,
    })
}
fn unit(bytes: &[u8]) -> (usize, u32) {
    let first = bytes[0];
    let length = match first {
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf7 => 4,
        0xf8..=0xfb => 5,
        0xfc..=0xfd => 6,
        _ => return (1, u32::from(first)),
    };
    if bytes[1..length.min(bytes.len())]
        .iter()
        .any(|byte| byte & 0xc0 != 0x80)
    {
        return (1, u32::from(first));
    }
    if length > bytes.len() {
        return (length, 0);
    }
    let mut value = u32::from(first & (0x7f >> length));
    for byte in &bytes[1..length] {
        value = (value << 6) | u32::from(byte & 0x3f);
    }
    (length, value)
}
pub(super) fn encode(name: &str, bytes: &[u8]) -> Option<Result<Vec<u8>, EncodeError>> {
    encode_chunked(name, bytes).map(|result| result.map(|chunks| chunks.bytes))
}
pub(super) fn encode_chunked(
    name: &str,
    bytes: &[u8],
) -> Option<Result<super::shell_input::Converted, EncodeError>> {
    encode_chunked_controlled(name, bytes, |_| Ok(()))
}
pub(super) fn encode_chunked_controlled(
    name: &str,
    bytes: &[u8],
    check: impl FnMut(usize) -> Result<(), EncodeError>,
) -> Option<Result<super::shell_input::Converted, EncodeError>> {
    encode_chunked_with(name, bytes, check, Form::write)
}
pub(super) fn encode_shell_chunked_controlled(
    name: &str,
    bytes: &[u8],
    check: impl FnMut(usize) -> Result<(), EncodeError>,
) -> Option<Result<super::shell_input::Converted, EncodeError>> {
    encode_chunked_with(name, bytes, check, Form::write_shell)
}
fn encode_chunked_with(
    name: &str,
    bytes: &[u8],
    mut check: impl FnMut(usize) -> Result<(), EncodeError>,
    write: impl Fn(Form, u32, &mut Vec<u8>) -> Result<(), EncodeError>,
) -> Option<Result<super::shell_input::Converted, EncodeError>> {
    let form = Form::named(name)?;
    Some((|| {
        let mut output = Vec::new();
        let mut ends = Vec::new();
        let mut rest = Vec::new();
        for checking in [true, false] {
            for (index, chunk) in bytes.chunks(8192).enumerate() {
                let mut at = 0;
                let mut converted = Vec::new();
                while at < chunk.len() {
                    let (consumed, value) = if at == 0 && !rest.is_empty() {
                        let previous = rest.len();
                        let mut combined = rest.clone();
                        combined.extend_from_slice(&chunk[..(30 - previous).min(chunk.len())]);
                        let (consumed, value) = unit(&combined);
                        if consumed > previous + chunk.len() {
                            rest.extend_from_slice(chunk);
                            break;
                        }
                        if consumed >= previous {
                            rest.clear();
                            (consumed - previous, value)
                        } else {
                            rest.drain(..consumed);
                            (0, value)
                        }
                    } else {
                        let (consumed, value) = unit(&chunk[at..]);
                        if consumed > chunk.len() - at {
                            rest = chunk[at..].to_vec();
                            break;
                        }
                        (consumed, value)
                    };
                    write(form, value, &mut converted)?;
                    at += consumed;
                }
                if checking {
                    check(index)?;
                } else {
                    output.extend_from_slice(&converted);
                    ends.push(output.len());
                }
            }
        }
        Ok(super::shell_input::Converted {
            bytes: output,
            ends,
        })
    })())
}
