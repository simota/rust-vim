use rv_core::{ByteText, IoError};
use rv_engine::{Register, RegisterKind};
use unicode_width::UnicodeWidthChar;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Format {
    VimEncoding,
    Vim,
    Utf8,
}
pub(super) fn encode(value: &Register, format: Format) -> Vec<u8> {
    let mut bytes = Vec::new();
    if matches!(format, Format::VimEncoding | Format::Vim) {
        bytes.push(match value.kind {
            RegisterKind::Charwise => 0,
            RegisterKind::Linewise => 1,
            RegisterKind::Blockwise { .. } => 2,
        });
        if format == Format::VimEncoding {
            bytes.extend_from_slice(b"utf-8\0");
        }
    }
    bytes.extend_from_slice(&value.text.to_bytes());
    if matches!(value.kind, RegisterKind::Blockwise { .. }) {
        bytes.push(b'\n');
    }
    bytes
}
pub(super) fn decode(bytes: &[u8], format: Format) -> Result<Register, IoError> {
    let error = || IoError("クリップボードの形式を読み取れません".into());
    let mut bytes = bytes;
    let mut motion = None;
    if matches!(format, Format::VimEncoding | Format::Vim) {
        let (&kind, rest) = bytes.split_first().ok_or_else(error)?;
        if kind > 2 {
            return Err(error());
        }
        motion = Some(kind);
        bytes = rest;
    }
    let mut text = if format == Format::VimEncoding {
        let end = bytes.iter().position(|&b| b == 0).ok_or_else(error)?;
        let label = &bytes[..end];
        if label.eq_ignore_ascii_case(b"latin1") || label.eq_ignore_ascii_case(b"iso-8859-1") {
            bytes[end + 1..]
                .iter()
                .map(|&byte| char::from(byte))
                .collect::<String>()
                .into()
        } else {
            let encoding = if label.eq_ignore_ascii_case(b"cp932") {
                encoding_rs::SHIFT_JIS
            } else {
                encoding_rs::Encoding::for_label(label).ok_or_else(error)?
            };
            if encoding == encoding_rs::UTF_8 {
                ByteText::from_bytes(&bytes[end + 1..])
            } else {
                let (text, invalid) = encoding.decode_without_bom_handling(&bytes[end + 1..]);
                if invalid {
                    return Err(error());
                }
                text.into_owned().into()
            }
        }
    } else {
        ByteText::from_bytes(bytes)
    };
    if motion.is_none() && text.is_empty() {
        return Err(IoError("クリップボードは空です".into()));
    }
    let kind = match motion {
        Some(0) => RegisterKind::Charwise,
        Some(1) => RegisterKind::Linewise,
        Some(2) => {
            if text.ends_with('\n') {
                text.pop();
            }
            let width = text
                .split('\n')
                .map(|row| block_width(&row))
                .max()
                .unwrap_or(0);
            RegisterKind::Blockwise { width }
        }
        _ if text.ends_with('\n') || text.ends_with('\r') => RegisterKind::Linewise,
        _ => RegisterKind::Charwise,
    };
    if kind == RegisterKind::Linewise && !text.ends_with('\n') {
        text.push('\n');
    }
    Ok(Register { text, kind })
}
// str_to_reg()ではUTF-8の継続バイトも幅へ加算する。
fn block_width(text: &ByteText) -> usize {
    text.as_str()
        .char_indices()
        .map(|(byte, c)| {
            if text.raw_byte_at(byte).is_some() {
                return 4;
            }
            if c.is_ascii() {
                return 1;
            }
            let first = if c.is_control() {
                if u32::from(c) < 256 { 4 } else { 6 }
            } else {
                c.width().unwrap_or(6).max(1)
            };
            first + (c.len_utf8() - 1) * 4
        })
        .sum()
}
