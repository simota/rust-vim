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
    Definition {
        document: LspDocument,
        request: u64,
        position: Pos,
    },
    References {
        document: LspDocument,
        request: u64,
        position: Pos,
        include_declaration: bool,
    },
    Format {
        document: LspDocument,
        request: u64,
        range: Option<Range<Pos>>,
        tab_size: u32,
        insert_spaces: bool,
    },
    Symbols {
        request: u64,
        query: LspSymbolQuery,
    },
    CancelSymbols {
        request: u64,
    },
    Rename {
        document: LspDocument,
        request: u64,
        position: Pos,
        new_name: String,
    },
    CodeActions {
        document: LspDocument,
        request: u64,
        range: Range<Pos>,
    },
    SelectCodeAction {
        request: u64,
        list: u64,
        index: usize,
    },
    ExecuteCodeAction {
        request: u64,
    },
    AnswerWorkspaceEdit {
        ticket: u64,
        error: Option<String>,
    },
    CancelWorkspaceEdit {
        request: u64,
    },
    Completion {
        document: LspDocument,
        request: u64,
        position: Pos,
    },
    /// The editor wrote the whole document to its file. `written` is the
    /// text written, which later edits may already have changed.
    Saved {
        uri: String,
        written: Snapshot,
    },
    Shutdown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Information,
    Hint,
}

impl DiagnosticSeverity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Information => "info",
            Self::Hint => "hint",
        }
    }
}

/// A server diagnostic in internal line and UTF-8 byte coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspDiagnostic {
    pub range: Range<Pos>,
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub source: Option<String>,
    /// The same diagnostic as first published for an earlier version, with
    /// its range in that version. Servers may re-send a diagnostic computed
    /// for older text under a newer version; the earlier range is preferred
    /// when the edits since then can carry it.
    pub earlier: Option<(u64, Range<Pos>)>,
}

/// A location in a document the client may not have tracked.
///
/// `character` uses the negotiated position unit, so it can be decoded only
/// against the target text (see [`decode_lsp_column`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspLocation {
    pub uri: String,
    pub line: u32,
    pub character: u32,
    pub utf16: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LspSymbolQuery {
    Document(LspDocument),
    Workspace(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspSymbol {
    pub location: LspLocation,
    pub name: String,
    pub container: Option<String>,
    pub kind: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspTextEdit {
    pub range: Range<Pos>,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LspPoint {
    pub line: u32,
    pub character: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspEncodedEdit {
    pub range: Range<LspPoint>,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspDocumentEdits {
    pub uri: String,
    pub version: Option<u64>,
    pub edits: Vec<LspEncodedEdit>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspWorkspaceEdit {
    pub documents: Vec<LspDocumentEdits>,
    pub utf16: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspCodeAction {
    pub title: String,
    pub kind: Option<String>,
    pub preferred: bool,
    pub disabled: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LspEditFollowup {
    #[default]
    None,
    ExecuteCodeAction,
    Answer {
        ticket: u64,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspCompletionItem {
    pub label: String,
    pub text: String,
    pub range: Option<Range<Pos>>,
    pub additional_edits: Vec<LspTextEdit>,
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
    /// The complete diagnostic set for `uri`, positioned against document
    /// `version`. `version` is `None` only for an empty set that clears a
    /// document the client no longer tracks.
    Diagnostics {
        uri: String,
        version: Option<u64>,
        diagnostics: Vec<LspDiagnostic>,
    },
    Definition {
        request: u64,
        uri: String,
        version: u64,
        locations: Vec<LspLocation>,
    },
    References {
        request: u64,
        uri: String,
        version: u64,
        result: Result<Vec<LspLocation>, String>,
    },
    Format {
        request: u64,
        uri: String,
        version: u64,
        result: Result<Vec<LspTextEdit>, String>,
    },
    Symbols {
        request: u64,
        result: Result<Vec<LspSymbol>, String>,
    },
    WorkspaceEdit {
        request: u64,
        result: Result<LspWorkspaceEdit, String>,
        followup: LspEditFollowup,
    },
    CodeActions {
        request: u64,
        result: Result<Vec<LspCodeAction>, String>,
    },
    CodeActionFinished {
        request: u64,
        error: Option<String>,
    },
    Completion {
        request: u64,
        uri: String,
        version: u64,
        result: Result<Vec<LspCompletionItem>, String>,
    },
    Error {
        message: String,
    },
}

/// Convert an LSP character offset on `line` to a UTF-8 byte offset.
///
/// Offsets past the end clamp to the line end, and an offset inside a scalar
/// value rounds down to its start, as LSP requires of clients.
pub fn decode_lsp_column(line: &str, character: u32, utf16: bool) -> usize {
    let character = character as usize;
    if !utf16 {
        let mut byte = character.min(line.len());
        while !line.is_char_boundary(byte) {
            byte -= 1;
        }
        return byte;
    }
    let mut units = 0;
    for (byte, scalar) in line.char_indices() {
        units += scalar.len_utf16();
        if units > character {
            return byte;
        }
    }
    line.len()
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

/// Decode a `file://` URI produced by a server into a path, or `None` for
/// other schemes and malformed escapes.
pub fn file_path_from_uri(uri: &str) -> Option<std::path::PathBuf> {
    use std::os::unix::ffi::OsStringExt;

    let rest = uri.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    if !rest.starts_with('/') {
        return None;
    }
    let bytes = rest.as_bytes();
    let mut path = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let hex = std::str::from_utf8(bytes.get(at + 1..at + 3)?).ok()?;
            path.push(u8::from_str_radix(hex, 16).ok()?);
            at += 3;
        } else {
            path.push(bytes[at]);
            at += 1;
        }
    }
    Some(std::ffi::OsString::from_vec(path).into())
}
