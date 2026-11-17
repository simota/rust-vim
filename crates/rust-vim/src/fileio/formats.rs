use super::{Encoding, FileFormat, forced, unicode};
use rv_engine::{BadCharBehavior, FileIoOptions};
use std::borrow::Cow;

pub(super) fn detect(
    bytes: &[u8],
    text: &str,
    encoding: &Encoding,
    bom: bool,
    bad: BadCharBehavior,
    options: &FileIoOptions,
    bom_probe_read: bool,
) -> FileFormat {
    if options.format.is_some() || options.is_binary() {
        return options.read_default_format();
    }
    let formats = options.formats.unwrap_or_default();
    if formats.is_fixed() {
        return formats.first();
    }
    let initial = initial_text(bytes, encoding, bom, bad, bom_probe_read);
    let first_cr = initial.iter().position(|&byte| byte == b'\r');
    let Some(first_lf) = initial.iter().position(|&byte| byte == b'\n') else {
        return if formats.allows(FileFormat::Mac) && first_cr.is_some() {
            FileFormat::Mac
        } else {
            formats.first()
        };
    };
    if formats.allows(FileFormat::Dos)
        && (!formats.allows(FileFormat::Unix) || first_lf > 0 && initial[first_lf - 1] == b'\r')
    {
        if formats.allows(FileFormat::Unix)
            && text
                .as_bytes()
                .iter()
                .enumerate()
                .any(|(at, &byte)| byte == b'\n' && (at == 0 || text.as_bytes()[at - 1] != b'\r'))
        {
            return FileFormat::Unix;
        }
        return FileFormat::Dos;
    }
    if formats.allows(FileFormat::Unix) {
        if formats.allows(FileFormat::Mac)
            && first_cr.is_some_and(|at| at < first_lf)
            && initial.iter().filter(|&&b| b == b'\r').count()
                > initial.iter().filter(|&&b| b == b'\n').count()
        {
            FileFormat::Mac
        } else {
            FileFormat::Unix
        }
    } else {
        FileFormat::Mac
    }
}

fn initial_text<'a>(
    bytes: &'a [u8],
    encoding: &Encoding,
    bom: bool,
    bad: BadCharBehavior,
    bom_probe_read: bool,
) -> Cow<'a, [u8]> {
    let limit = if bom_probe_read {
        0x2000
    } else {
        match encoding {
            Encoding::Utf8 | Encoding::Internal => 0x10000,
            Encoding::Latin1 => 0x8000,
            Encoding::Named(name) => match name.as_str() {
                "ucs-2" | "ucs-2le" | "utf-16" | "utf-16le" => 0x10000 / 3 * 2,
                "ucs-4" | "ucs-4le" => 0x10000 / 6 * 4,
                _ => 0x2000,
            },
            _ => 0x2000,
        }
    };
    let input = &bytes[..bytes.len().min(limit)];
    if matches!(encoding, Encoding::Utf8 | Encoding::Internal) {
        return Cow::Borrowed(input);
    }
    let skip = if let Encoding::Named(name) = encoding {
        if bom {
            unicode::bom_length(name.as_str(), input)
        } else {
            0
        }
    } else {
        0
    };
    let decoded = forced::decode(&input[skip..], encoding, bad);
    Cow::Owned(decoded.text.as_str().as_bytes()[..decoded.format_prefix_len].to_vec())
}
