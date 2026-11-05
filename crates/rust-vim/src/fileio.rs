//! ファイルの復号・符号化。内部テキストはUTF-8とLFに統一する。
use encoding_rs::{EUC_JP, SHIFT_JIS};
use std::{error::Error, fmt};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Cp932,
    EucJp,
    Latin1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileFormat {
    Unix,
    Dos,
    Mac,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileOptions {
    pub encoding: Encoding,
    pub format: FileFormat,
    pub endofline: bool,
    pub bom: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decoded {
    pub text: String,
    pub options: FileOptions,
    pub roundtrip_warning: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncodeError;
impl fmt::Display for EncodeError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("文字コードで表現できない文字があります")
    }
}
impl Error for EncodeError {}

pub fn decode(bytes: &[u8]) -> Decoded {
    let bom = bytes.starts_with(b"\xef\xbb\xbf");
    let input = if bom { &bytes[3..] } else { bytes };
    let (decoded, encoding) = if let Ok(text) = std::str::from_utf8(input) {
        (text.to_owned(), Encoding::Utf8)
    } else if let Some(text) = SHIFT_JIS.decode_without_bom_handling_and_without_replacement(input)
    {
        (text.into_owned(), Encoding::Cp932)
    } else if let Some(text) = EUC_JP.decode_without_bom_handling_and_without_replacement(input) {
        (text.into_owned(), Encoding::EucJp)
    } else {
        (
            input.iter().map(|&byte| char::from(byte)).collect(),
            Encoding::Latin1,
        )
    };
    let format = if decoded.contains('\n')
        && decoded
            .as_bytes()
            .iter()
            .enumerate()
            .filter(|(_, byte)| **byte == b'\n')
            .all(|(i, _)| i > 0 && decoded.as_bytes()[i - 1] == b'\r')
    {
        FileFormat::Dos
    } else {
        FileFormat::Unix
    };
    let mut text = if format == FileFormat::Dos {
        decoded.replace("\r\n", "\n")
    } else {
        decoded
    };
    let endofline = text.ends_with('\n');
    if endofline {
        text.pop();
    }
    let options = FileOptions {
        encoding,
        format,
        endofline,
        bom,
    };
    let roundtrip_warning = encoding != Encoding::Utf8
        && match encode(&text, options) {
            Ok(encoded) => encoded != bytes,
            Err(_) => true,
        };
    Decoded {
        text,
        options,
        roundtrip_warning,
    }
}

pub fn encode(text: &str, options: FileOptions) -> Result<Vec<u8>, EncodeError> {
    let mut normalized = text.to_owned();
    if options.endofline {
        normalized.push('\n');
    }
    let text = match options.format {
        FileFormat::Unix => normalized,
        FileFormat::Dos => normalized.replace('\n', "\r\n"),
        FileFormat::Mac => normalized.replace('\n', "\r"),
    };
    let mut bytes = match options.encoding {
        Encoding::Utf8 => text.into_bytes(),
        Encoding::Cp932 | Encoding::EucJp => {
            let codec = if options.encoding == Encoding::Cp932 {
                SHIFT_JIS
            } else {
                EUC_JP
            };
            let (encoded, _, errors) = codec.encode(&text);
            if errors {
                return Err(EncodeError);
            }
            encoded.into_owned()
        }
        Encoding::Latin1 => text
            .chars()
            .map(|c| u8::try_from(c as u32).map_err(|_| EncodeError))
            .collect::<Result<Vec<_>, _>>()?,
    };
    if options.bom {
        let mut output = Vec::with_capacity(bytes.len() + 3);
        output.extend_from_slice(b"\xef\xbb\xbf");
        output.append(&mut bytes);
        bytes = output;
    }
    Ok(bytes)
}
