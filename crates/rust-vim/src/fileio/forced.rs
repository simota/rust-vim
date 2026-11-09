use super::{Encoding, SHIFT_JIS, decode_euc_jp};
use rv_core::ByteText;
use rv_engine::BadCharBehavior;

pub(super) struct Decoded {
    pub(super) text: ByteText,
    pub(super) replaced: bool,
    pub(super) format_prefix_len: usize,
}
impl Decoded {
    pub(super) fn complete((text, replaced): (ByteText, bool)) -> Self {
        let format_prefix_len = text.len();
        Self {
            text,
            replaced,
            format_prefix_len,
        }
    }
}

pub(super) fn decode(input: &[u8], encoding: &Encoding, bad: BadCharBehavior) -> Decoded {
    if matches!(encoding, Encoding::Utf8 | Encoding::Internal) {
        return Decoded::complete(utf8(input, bad));
    }
    if *encoding == Encoding::Latin1 {
        return Decoded::complete((
            input
                .iter()
                .map(|&byte| char::from(byte))
                .collect::<String>()
                .into(),
            false,
        ));
    }
    if let Encoding::Named(name) = encoding {
        return super::named::decode(input, name, bad)
            .unwrap_or_else(|| Decoded::complete(utf8(input, bad)));
    }
    let mut text = ByteText::from("");
    let mut at = 0;
    let mut replaced = false;
    let mut format_prefix_len = None;
    while at < input.len() {
        let first = input[at];
        let width = match encoding {
            Encoding::Cp932 | Encoding::Ms932(_) | Encoding::Windows31j(_) if matches!(first, 0x81..=0x9f | 0xe0..=0xfc) => {
                2
            }
            Encoding::Sjis if matches!(first, 0x81..=0x9f | 0xe0..=0xea) => 2,
            Encoding::EucJp if first == 0x8f => 3,
            Encoding::EucJp if matches!(first, 0x8e | 0xa0..=0xff) => 2,
            _ => 1,
        };
        if input.len() - at < width {
            let incomplete = match encoding {
                Encoding::Cp932 | Encoding::Ms932(_) | Encoding::Windows31j(_) | Encoding::Sjis => {
                    width == 2
                }
                Encoding::EucJp if first == 0x8f => {
                    input.len() - at == 1 || matches!(input[at + 1], 0xa2..=0xed)
                }
                Encoding::EucJp => first == 0x8e || matches!(first, 0xa0..=0xfe),
                _ => false,
            };
            if incomplete {
                format_prefix_len = Some(text.len());
                // Native's iconv EOF path retains its pending suffix only for keep.
                if bad == BadCharBehavior::Keep {
                    text.push_bytes(&input[at..]);
                }
                replaced = true;
                break;
            }
        }
        let value = input.get(at..at + width).and_then(|unit| match encoding {
            Encoding::Cp932 | Encoding::Ms932(_) | Encoding::Windows31j(_) => SHIFT_JIS
                .decode_without_bom_handling_and_without_replacement(unit)
                .filter(|text| !text.contains('\u{80}'))
                .map(|text| text.into_owned()),
            Encoding::Sjis => super::sjis::decode_unit(unit),
            Encoding::EucJp => decode_euc_jp(unit),
            _ => unreachable!("single-byte and UTF8 encodings handled above"),
        });
        if let Some(value) = value {
            text.push_text(&value.into());
            at += width;
        } else {
            // Native retries conversion after exactly one bad source byte.
            append_bad(&mut text, &input[at..at + 1], bad);
            at += 1;
            replaced = true;
        }
    }
    Decoded {
        format_prefix_len: format_prefix_len.unwrap_or(text.len()),
        text,
        replaced,
    }
}

pub(super) fn append_bad(text: &mut ByteText, bytes: &[u8], bad: BadCharBehavior) {
    match bad {
        BadCharBehavior::Keep => text.push_bytes(bytes),
        BadCharBehavior::Drop => {}
        BadCharBehavior::Replace(byte) => {
            for _ in bytes {
                text.push(char::from(byte));
            }
        }
    }
}

fn utf8(input: &[u8], bad: BadCharBehavior) -> (ByteText, bool) {
    let mut text = ByteText::from("");
    let mut at = 0;
    let mut replaced = false;
    while at < input.len() {
        match std::str::from_utf8(&input[at..]) {
            Ok(rest) => {
                text.push_text(&rest.into());
                break;
            }
            Err(error) => {
                let good = error.valid_up_to();
                text.push_text(&std::str::from_utf8(&input[at..at + good]).unwrap().into());
                at += good;
                let width = match input[at] {
                    0xc0..=0xdf => 2,
                    0xe0..=0xef => 3,
                    0xf0..=0xf7 => 4,
                    0xf8..=0xfb => 5,
                    0xfc..=0xfd => 6,
                    _ => 0,
                };
                if width > 0
                    && input
                        .get(at..at + width)
                        .is_some_and(|unit| unit[1..].iter().all(|b| (0x80..=0xbf).contains(b)))
                {
                    text.push_bytes(&input[at..at + width]);
                    at += width;
                } else {
                    append_bad(&mut text, &input[at..at + 1], bad);
                    at += 1;
                    replaced |= bad != BadCharBehavior::Keep;
                }
            }
        }
    }
    (text, replaced)
}
