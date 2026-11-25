use crate::{Pos, Snapshot};
use std::ops::Range;

/// A versioned document using the editor's internal UTF-8 text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspDocument {
    pub uri: String,
    pub language: String,
    pub snapshot: Snapshot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LspRequest {
    Track(LspDocument),
    Close {
        uri: String,
    },
    Hover {
        document: LspDocument,
        request: u64,
        position: Pos,
    },
    Shutdown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LspMessage {
    Hover {
        request: u64,
        uri: String,
        version: u64,
        text: Option<String>,
        range: Option<Range<Pos>>,
    },
    Error {
        message: String,
    },
}

/// A byte-preserving file URI for an absolute Linux path.
pub fn file_uri(path: &std::path::Path) -> Option<String> {
    use std::fmt::Write;

    if !path.is_absolute() {
        return None;
    }
    let mut uri = String::from("file://");
    for &byte in path.as_os_str().as_encoded_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            uri.push(char::from(byte));
        } else {
            write!(uri, "%{byte:02X}").expect("write to String");
        }
    }
    Some(uri)
}
