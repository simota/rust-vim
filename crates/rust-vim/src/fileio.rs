//! ファイルの復号・符号化と保存。
mod recovery;
mod saving;
pub use recovery::{RecoveryStage, recover_file, recover_file_with_hook};
pub use saving::{SaveStage, save_file, save_file_with_hook};

use encoding_rs::{EUC_JP, SHIFT_JIS};
use std::{error::Error, fmt};

pub use rv_core::{Encoding, FileFormat, FileOptions};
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

pub fn load_file(path: &std::path::Path) -> Result<rv_core::Loaded, rv_core::IoError> {
    use std::io::Read;
    let load = || -> std::io::Result<rv_core::Loaded> {
        if let Some((recovery, bytes)) = recovery::find(path)? {
            let decoded = decode(&bytes);
            return Ok(rv_core::Loaded {
                text: decoded.text,
                options: decoded.options,
                roundtrip_warning: decoded.roundtrip_warning,
                meta: Some(recovery.expected.clone()),
                recovery: Some(recovery),
            });
        }
        let mut file = match std::fs::File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(rv_core::Loaded {
                    text: String::new(),
                    recovery: None,
                    options: FileOptions::default(),
                    roundtrip_warning: false,
                    meta: None,
                });
            }
            Err(error) => return Err(error),
        };
        let meta = |meta: std::fs::Metadata| rv_core::FileMeta {
            modified: meta.modified().ok(),
            len: meta.len(),
        };
        let before = meta(file.metadata()?);
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let after = meta(file.metadata()?);
        if before != after {
            return Err(std::io::Error::other(
                "読み込み中にファイルが変更されました",
            ));
        }
        let decoded = decode(&bytes);
        Ok(rv_core::Loaded {
            text: decoded.text,
            recovery: None,
            options: decoded.options,
            roundtrip_warning: decoded.roundtrip_warning,
            meta: Some(after),
        })
    };
    load().map_err(|error| rv_core::IoError(format!("{}: {error}", path.display())))
}
