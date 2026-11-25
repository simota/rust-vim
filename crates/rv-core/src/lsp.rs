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
