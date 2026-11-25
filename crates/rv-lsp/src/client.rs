use crate::PositionEncoding;
use lsp_types::{
    ClientCapabilities, DidChangeTextDocumentParams, DidCloseTextDocumentParams,
    DidOpenTextDocumentParams, GeneralClientCapabilities, Hover, HoverContents, HoverParams,
    InitializeParams, InitializeResult, MarkedString, TextDocumentContentChangeEvent,
    TextDocumentIdentifier, TextDocumentItem, TextDocumentPositionParams,
    TextDocumentSyncCapability, TextDocumentSyncKind, VersionedTextDocumentIdentifier,
    WorkspaceFolder,
};
use rv_core::{LspDocument, LspMessage, LspRequest, Pos};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{HashMap, VecDeque};

#[derive(Debug)]
pub enum Action {
    Send(Value),
    Event(LspMessage),
    Exit,
}

#[derive(Clone, Copy)]
struct Ready {
    encoding: PositionEncoding,
    open_close: bool,
    changes: TextDocumentSyncKind,
}

#[derive(Default)]
enum Phase {
    #[default]
    Idle,
    Starting(u64),
    Ready(Ready),
    ShuttingDown(u64),
    Closed,
}

struct PendingHover {
    request: u64,
    uri: String,
    version: u64,
}

#[derive(Default)]
pub struct Client {
    phase: Phase,
    sequence: u64,
    documents: HashMap<String, LspDocument>,
    pending: HashMap<u64, PendingHover>,
    waiting: VecDeque<LspRequest>,
}

impl Client {
    pub fn start(&mut self, root: Option<&str>) -> Option<Value> {
        if !matches!(self.phase, Phase::Idle) {
            return None;
        }
        let id = self.next_id();
        self.phase = Phase::Starting(id);
        let params = InitializeParams {
            capabilities: ClientCapabilities {
                general: Some(GeneralClientCapabilities {
                    position_encodings: Some(PositionEncoding::supported().into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            workspace_folders: root.and_then(|uri| uri.parse().ok()).map(|uri| {
                vec![WorkspaceFolder {
                    name: "workspace".into(),
                    uri,
                }]
            }),
            ..Default::default()
        };
        Some(rpc_request(id, "initialize", params))
    }

    pub fn request(&mut self, request: LspRequest) -> Vec<Action> {
        if matches!(self.phase, Phase::Closed | Phase::ShuttingDown(_)) {
            return Vec::new();
        }
        match request {
            LspRequest::Track(document) => self.track(document).into_iter().collect(),
            LspRequest::Close { uri } => self.close_document(&uri).into_iter().collect(),
            LspRequest::Hover {
                ref document,
                request: ticket,
                position,
            } => match self.phase {
                Phase::Ready(ready) => self.hover(ready, document.clone(), ticket, position),
                Phase::Starting(_) => {
                    self.waiting.push_back(request);
                    Vec::new()
                }
                _ => error("LSP is not initialized"),
            },
            LspRequest::Shutdown => self.shutdown(),
        }
    }

    pub fn receive(&mut self, message: Value) -> Vec<Action> {
        if message.get("method").is_some() {
            return handle_server_request(&message).into_iter().collect();
        }
        let Some(id) = message.get("id").and_then(Value::as_u64) else {
            return Vec::new();
        };
        if matches!(self.phase, Phase::Starting(expected) if expected == id) {
            return self.initialize(message);
        }
        if matches!(self.phase, Phase::ShuttingDown(expected) if expected == id) {
            self.phase = Phase::Closed;
            return vec![
                Action::Send(notification("exit", Value::Null)),
                Action::Exit,
            ];
        }
        let Phase::Ready(ready) = self.phase else {
            return Vec::new();
        };
        let Some(pending) = self.pending.remove(&id) else {
            return Vec::new();
        };
        let Some(document) = self
            .documents
            .get(&pending.uri)
            .filter(|document| document.snapshot.version() == pending.version)
        else {
            return Vec::new();
        };
        if let Some(remote) = message.get("error") {
            return error(remote["message"].as_str().unwrap_or("LSP hover failed"));
        }
        let Ok(hover) = serde_json::from_value::<Option<Hover>>(message["result"].clone()) else {
            return error("invalid LSP hover response");
        };
        let (text, range) = hover.map_or((None, None), |hover| {
            let range = hover
                .range
                .and_then(|range| {
                    Some(
                        ready.encoding.decode(&document.snapshot, range.start)?
                            ..ready.encoding.decode(&document.snapshot, range.end)?,
                    )
                })
                .filter(|range| {
                    (range.start.line, range.start.byte) <= (range.end.line, range.end.byte)
                });
            (Some(hover_text(hover.contents)), range)
        });
        vec![Action::Event(LspMessage::Hover {
            request: pending.request,
            uri: pending.uri,
            version: pending.version,
            text,
            range,
        })]
    }

    fn next_id(&mut self) -> u64 {
        self.sequence = self
            .sequence
            .checked_add(1)
            .expect("LSP request ID overflow");
        self.sequence
    }

    fn initialize(&mut self, message: Value) -> Vec<Action> {
        let initialized = serde_json::from_value::<InitializeResult>(message["result"].clone());
        let ready = initialized.ok().and_then(|result| {
            let capabilities = result.capabilities;
            let encoding = PositionEncoding::from_server(capabilities.position_encoding.as_ref())?;
            let (open_close, changes) = match capabilities.text_document_sync {
                Some(TextDocumentSyncCapability::Kind(kind)) => (true, kind),
                Some(TextDocumentSyncCapability::Options(options)) => (
                    options.open_close.unwrap_or(false),
                    options.change.unwrap_or(TextDocumentSyncKind::NONE),
                ),
                None => (false, TextDocumentSyncKind::NONE),
            };
            Some(Ready {
                encoding,
                open_close,
                changes,
            })
        });
        let Some(ready) = ready else {
            self.phase = Phase::Closed;
            let mut actions = error(
                message["error"]["message"]
                    .as_str()
                    .unwrap_or("invalid LSP initialize response"),
            );
            actions.push(Action::Exit);
            return actions;
        };
        self.phase = Phase::Ready(ready);
        let mut actions = vec![Action::Send(notification("initialized", json!({})))];
        if ready.open_close {
            let mut documents: Vec<_> = self.documents.values().collect();
            documents.sort_unstable_by_key(|document| &document.uri);
            actions.extend(documents.into_iter().filter_map(did_open));
        }
        for request in std::mem::take(&mut self.waiting) {
            actions.extend(self.request(request));
        }
        actions
    }

    fn track(&mut self, document: LspDocument) -> Option<Action> {
        let previous = self.documents.get(&document.uri);
        if previous.is_some_and(|old| {
            old.snapshot.version() > document.snapshot.version()
                || (old.snapshot.version() == document.snapshot.version()
                    && old.snapshot.shares_text(&document.snapshot))
        }) {
            return None;
        }
        if previous.is_some() {
            self.pending
                .retain(|_, request| request.uri != document.uri);
        }
        let update = match (&self.phase, previous) {
            (Phase::Ready(ready), Some(old)) => did_change(*ready, old, &document),
            (Phase::Ready(ready), None) if ready.open_close => did_open(&document),
            _ => None,
        };
        self.documents.insert(document.uri.clone(), document);
        update
    }

    fn close_document(&mut self, uri: &str) -> Option<Action> {
        self.documents.remove(uri)?;
        self.pending.retain(|_, request| request.uri != uri);
        self.waiting.retain(
            |request| !matches!(request, LspRequest::Hover { document, .. } if document.uri == uri),
        );
        if let Phase::Ready(ready) = self.phase
            && ready.open_close
        {
            return Some(Action::Send(notification(
                "textDocument/didClose",
                DidCloseTextDocumentParams {
                    text_document: TextDocumentIdentifier {
                        uri: uri.parse().ok()?,
                    },
                },
            )));
        }
        None
    }

    fn hover(
        &mut self,
        ready: Ready,
        document: LspDocument,
        request: u64,
        position: Pos,
    ) -> Vec<Action> {
        let mut actions: Vec<_> = self.track(document.clone()).into_iter().collect();
        if self.documents.get(&document.uri).is_none_or(|current| {
            current.snapshot.version() != document.snapshot.version()
                || !current.snapshot.shares_text(&document.snapshot)
        }) {
            return actions;
        }
        let Some(position) = ready.encoding.encode(&document.snapshot, position) else {
            return actions;
        };
        let Ok(uri) = document.uri.parse() else {
            return actions;
        };
        let id = self.next_id();
        self.pending.insert(
            id,
            PendingHover {
                request,
                uri: document.uri,
                version: document.snapshot.version(),
            },
        );
        actions.push(Action::Send(rpc_request(
            id,
            "textDocument/hover",
            HoverParams {
                text_document_position_params: TextDocumentPositionParams {
                    text_document: TextDocumentIdentifier { uri },
                    position,
                },
                work_done_progress_params: Default::default(),
            },
        )));
        actions
    }

    fn shutdown(&mut self) -> Vec<Action> {
        if !matches!(self.phase, Phase::Ready(_)) {
            self.phase = Phase::Closed;
            return vec![Action::Exit];
        }
        let mut uris: Vec<_> = self.documents.keys().cloned().collect();
        uris.sort_unstable();
        let mut actions: Vec<_> = uris
            .iter()
            .filter_map(|uri| self.close_document(uri))
            .collect();
        let id = self.next_id();
        self.phase = Phase::ShuttingDown(id);
        actions.push(Action::Send(rpc_request(id, "shutdown", Value::Null)));
        actions
    }
}

fn rpc_request(id: u64, method: &str, params: impl Serialize) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}

fn notification(method: &str, params: impl Serialize) -> Value {
    json!({"jsonrpc": "2.0", "method": method, "params": params})
}

fn error(message: &str) -> Vec<Action> {
    vec![Action::Event(LspMessage::Error {
        message: message.into(),
    })]
}

fn did_open(document: &LspDocument) -> Option<Action> {
    Some(Action::Send(notification(
        "textDocument/didOpen",
        DidOpenTextDocumentParams {
            text_document: TextDocumentItem {
                uri: document.uri.parse().ok()?,
                language_id: document.language.clone(),
                version: document.snapshot.version().try_into().ok()?,
                text: document.snapshot.text(),
            },
        },
    )))
}

fn did_change(ready: Ready, old: &LspDocument, document: &LspDocument) -> Option<Action> {
    let range = match ready.changes {
        TextDocumentSyncKind::FULL => None,
        TextDocumentSyncKind::INCREMENTAL => {
            let row = old.snapshot.line_count() - 1;
            let last = old.snapshot.line_byte_range(row)?;
            let end = ready.encoding.encode(
                &old.snapshot,
                Pos {
                    line: row,
                    byte: last.len(),
                },
            )?;
            Some(lsp_types::Range::new(lsp_types::Position::new(0, 0), end))
        }
        _ => return None,
    };
    Some(Action::Send(notification(
        "textDocument/didChange",
        DidChangeTextDocumentParams {
            text_document: VersionedTextDocumentIdentifier {
                uri: document.uri.parse().ok()?,
                version: document.snapshot.version().try_into().ok()?,
            },
            content_changes: vec![TextDocumentContentChangeEvent {
                range,
                range_length: None,
                text: document.snapshot.text(),
            }],
        },
    )))
}

fn handle_server_request(message: &Value) -> Option<Action> {
    let id = message.get("id")?;
    let reply = if message["method"] == "workspace/configuration" {
        let count = message["params"]["items"].as_array().map_or(0, Vec::len);
        json!({"jsonrpc":"2.0", "id":id, "result": vec![Value::Null; count]})
    } else {
        json!({"jsonrpc":"2.0", "id":id, "error":{"code":-32601,"message":"method not supported"}})
    };
    Some(Action::Send(reply))
}

fn hover_text(contents: HoverContents) -> String {
    fn marked(input: MarkedString) -> String {
        match input {
            MarkedString::String(text) => text,
            MarkedString::LanguageString(text) => text.value,
        }
    }
    match contents {
        HoverContents::Scalar(value) => marked(value),
        HoverContents::Array(values) => values
            .into_iter()
            .map(marked)
            .collect::<Vec<_>>()
            .join("\n"),
        HoverContents::Markup(value) => value.value,
    }
}
