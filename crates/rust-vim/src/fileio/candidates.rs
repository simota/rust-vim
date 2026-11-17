use super::{Encoding, decode_utf8, forced, named, unicode};
use rv_engine::BadCharBehavior;

pub(super) struct Selection {
    pub(super) decoded: forced::Decoded,
    pub(super) encoding: Encoding,
    pub(super) bom: bool,
    pub(super) bom_probe_read: bool,
}

pub(super) fn decode(
    bytes: &[u8],
    encodings: &[Encoding],
    keep_bom: bool,
    bad: BadCharBehavior,
) -> Selection {
    let mut bom_probe_read = false;
    for candidate in encodings {
        let from_bom = matches!(candidate, Encoding::Named(name) if name.as_ref() == "ucs-bom");
        let encoding = if from_bom {
            bom_probe_read = true;
            let Some(encoding) = unicode::encoding_from_bom(bytes) else {
                continue;
            };
            encoding
        } else {
            candidate.clone()
        };
        let bom_length = bom_length(bytes, &encoding, keep_bom && !from_bom);
        let input = &bytes[bom_length..];
        let decoded = match &encoding {
            Encoding::Internal => forced::decode(input, &encoding, bad),
            Encoding::Utf8 => {
                let Some(decoded) = decode_utf8(input, bom_length > 0, bad) else {
                    bom_probe_read = false;
                    continue;
                };
                forced::Decoded::complete(decoded)
            }
            _ => {
                let decoded = if let Encoding::Named(name) = &encoding {
                    let Some(decoded) = named::decode(input, name, BadCharBehavior::Replace(b'?'))
                    else {
                        continue;
                    };
                    decoded
                } else {
                    forced::decode(input, &encoding, BadCharBehavior::Replace(b'?'))
                };
                if decoded.replaced {
                    bom_probe_read = false;
                    continue;
                }
                decoded
            }
        };
        return Selection {
            decoded,
            encoding,
            bom: bom_length > 0,
            bom_probe_read,
        };
    }
    let encoding = Encoding::Internal;
    let bom_length = bom_length(bytes, &encoding, keep_bom);
    Selection {
        decoded: forced::decode(&bytes[bom_length..], &encoding, bad),
        encoding,
        bom: bom_length > 0,
        bom_probe_read,
    }
}

fn bom_length(bytes: &[u8], encoding: &Encoding, keep_bom: bool) -> usize {
    if keep_bom {
        return 0;
    }
    match encoding {
        Encoding::Utf8 | Encoding::Internal if bytes.starts_with(b"\xef\xbb\xbf") => 3,
        Encoding::Named(name) => unicode::bom_length(name.as_str(), bytes),
        _ => 0,
    }
}
