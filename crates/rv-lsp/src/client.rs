use crate::{PositionEncoding, completion, symbols, workspace};
use lsp_types::{
    ClientCapabilities, CompletionContext, CompletionParams, CompletionTriggerKind,
    DidChangeTextDocumentParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams,
    DocumentFormattingParams, DocumentRangeFormattingParams, DocumentSymbolClientCapabilities,
    DocumentSymbolParams, FormattingOptions, GeneralClientCapabilities, GotoCapability,
    GotoDefinitionParams, GotoDefinitionResponse, Hover, HoverContents, HoverParams,
    InitializeParams, InitializeResult, MarkedString, OneOf, PublishDiagnosticsClientCapabilities,
    PublishDiagnosticsParams, ReferenceContext, ReferenceParams, RenameParams,
    TextDocumentClientCapabilities, TextDocumentContentChangeEvent, TextDocumentIdentifier,
    TextDocumentItem, TextDocumentPositionParams, TextDocumentSyncCapability, TextDocumentSyncKind,
    VersionedTextDocumentIdentifier, WorkspaceClientCapabilities, WorkspaceFolder, WorkspaceSymbol,
    WorkspaceSymbolClientCapabilities, WorkspaceSymbolOptions, WorkspaceSymbolParams,
    WorkspaceSymbolResolveSupportCapability,
};
use rv_core::{
    DiagnosticSeverity, LspDiagnostic, LspDocument, LspLocation, LspMessage, LspRequest, LspSymbol,
    LspSymbolQuery, Pos, Snapshot,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, VecDeque};

mod code_actions;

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
    save: bool,
    save_text: bool,
    completion: bool,
    references: bool,
    formatting: bool,
    range_formatting: bool,
    document_symbols: bool,
    workspace_symbols: bool,
    workspace_symbol_resolve: bool,
    rename: bool,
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum PendingKind {
    Hover,
    Definition,
    References { include_declaration: bool },
    Format,
    Completion,
}

struct PendingRequest {
    kind: PendingKind,
    request: u64,
    uri: String,
    version: u64,
}

struct PendingSymbols {
    id: u64,
    request: u64,
    uri: Option<String>,
}

struct PendingRename {
    id: u64,
    request: u64,
    uri: String,
}

struct ResolvingSymbols {
    request: u64,
    pending: BTreeMap<u64, usize>,
    queued: VecDeque<(usize, WorkspaceSymbol)>,
    matches: Vec<Option<LspSymbol>>,
}

const SYMBOL_RESOLVE_CONCURRENCY: usize = 16;

/// Number of earlier document versions kept to position late diagnostics.
const RETAINED_VERSIONS: usize = 32;

#[derive(Default)]
pub struct Client {
    phase: Phase,
    sequence: u64,
    documents: HashMap<String, LspDocument>,
    /// Snapshots sent to the server, oldest first, including the current one.
    sent: HashMap<String, VecDeque<Snapshot>>,
    /// Latest diagnostics for documents the client does not track.
    untracked: HashMap<String, Vec<lsp_types::Diagnostic>>,
    /// Diagnostics received since the document was last opened or saved,
    /// with the version each was first positioned against.
    seen: HashMap<String, Vec<(lsp_types::Diagnostic, u64)>>,
    /// The version whose text was last known to equal the file: the version
    /// opened, or the latest version when the editor saved it.
    on_disk: HashMap<String, Snapshot>,
    pending: HashMap<u64, PendingRequest>,
    symbols: Option<PendingSymbols>,
    resolving_symbols: Option<ResolvingSymbols>,
    rename: Option<PendingRename>,
    code_actions: code_actions::State,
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
                text_document: Some(TextDocumentClientCapabilities {
                    publish_diagnostics: Some(PublishDiagnosticsClientCapabilities {
                        version_support: Some(true),
                        ..Default::default()
                    }),
                    definition: Some(GotoCapability {
                        dynamic_registration: Some(false),
                        link_support: Some(true),
                    }),
                    references: Some(Default::default()),
                    formatting: Some(Default::default()),
                    range_formatting: Some(Default::default()),
                    rename: Some(Default::default()),
                    code_action: Some(code_actions::capabilities()),
                    document_symbol: Some(DocumentSymbolClientCapabilities {
                        hierarchical_document_symbol_support: Some(true),
                        symbol_kind: Some(symbols::kinds()),
                        ..Default::default()
                    }),
                    completion: Some(completion::capabilities()),
                    ..Default::default()
                }),
                workspace: Some(WorkspaceClientCapabilities {
                    apply_edit: Some(true),
                    workspace_edit: Some(lsp_types::WorkspaceEditClientCapabilities {
                        document_changes: Some(true),
                        failure_handling: Some(lsp_types::FailureHandlingKind::Transactional),
                        ..Default::default()
                    }),
                    symbol: Some(WorkspaceSymbolClientCapabilities {
                        symbol_kind: Some(symbols::kinds()),
                        resolve_support: Some(WorkspaceSymbolResolveSupportCapability {
                            properties: vec!["location.range".into()],
                        }),
                        ..Default::default()
                    }),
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
            LspRequest::Track(document) => self.track(document),
            LspRequest::Close { uri } => self.close_document(&uri).into_iter().collect(),
            LspRequest::Saved { uri, written } => self.saved(&uri, written).into_iter().collect(),
            LspRequest::CodeActions {
                document,
                request,
                range,
            } => match self.phase {
                Phase::Ready(ready) => self.request_code_actions(ready, document, request, range),
                Phase::Starting(_) => {
                    self.waiting
                        .retain(|waiting| !matches!(waiting, LspRequest::CodeActions { .. }));
                    self.waiting.push_back(LspRequest::CodeActions {
                        document,
                        request,
                        range,
                    });
                    Vec::new()
                }
                _ => error("LSP is not initialized"),
            },
            LspRequest::SelectCodeAction {
                request,
                list,
                index,
            } => self.select_code_action(request, list, index),
            LspRequest::ExecuteCodeAction { request } => self.execute_code_action(request),
            LspRequest::AnswerWorkspaceEdit { ticket, error } => {
                self.answer_workspace_edit(ticket, error)
            }
            LspRequest::CancelWorkspaceEdit { request } => {
                if let Some(rename) = self.rename.take_if(|rename| rename.request == request) {
                    return vec![cancel_request(rename.id)];
                }
                self.waiting.retain(|pending| {
                    !matches!(pending, LspRequest::Rename { request: id, .. } if *id == request)
                });
                self.cancel_code_action(request)
            }
            LspRequest::Rename {
                document,
                request,
                position,
                new_name,
            } => match self.phase {
                Phase::Ready(ready) => {
                    self.request_rename(ready, document, request, position, new_name)
                }
                Phase::Starting(_) => {
                    self.waiting
                        .retain(|waiting| !matches!(waiting, LspRequest::Rename { .. }));
                    self.waiting.push_back(LspRequest::Rename {
                        document,
                        request,
                        position,
                        new_name,
                    });
                    Vec::new()
                }
                _ => error("LSP is not initialized"),
            },
            LspRequest::Symbols { request, query } => match self.phase {
                Phase::Ready(ready) => self.request_symbols(ready, request, query),
                Phase::Starting(_) => {
                    self.waiting
                        .retain(|waiting| !matches!(waiting, LspRequest::Symbols { .. }));
                    self.waiting
                        .push_back(LspRequest::Symbols { request, query });
                    Vec::new()
                }
                _ => error("LSP is not initialized"),
            },
            LspRequest::CancelSymbols { request } => {
                self.waiting.retain(|pending| {
                    !matches!(pending, LspRequest::Symbols { request: id, .. } if *id == request)
                });
                self.cancel_symbols(Some(request))
            }
            LspRequest::Format {
                document,
                request: ticket,
                range,
                tab_size,
                insert_spaces,
            } => match self.phase {
                Phase::Ready(ready) => {
                    self.formatting_request(ready, document, ticket, range, tab_size, insert_spaces)
                }
                Phase::Starting(_) => {
                    self.waiting
                        .retain(|waiting| !matches!(waiting, LspRequest::Format { .. }));
                    self.waiting.push_back(LspRequest::Format {
                        document,
                        request: ticket,
                        range,
                        tab_size,
                        insert_spaces,
                    });
                    Vec::new()
                }
                _ => error("LSP is not initialized"),
            },
            LspRequest::Hover {
                ref document,
                request: ticket,
                position,
            }
            | LspRequest::Definition {
                ref document,
                request: ticket,
                position,
            }
            | LspRequest::References {
                ref document,
                request: ticket,
                position,
                ..
            }
            | LspRequest::Completion {
                ref document,
                request: ticket,
                position,
            } => {
                let kind = match request {
                    LspRequest::Completion { .. } => PendingKind::Completion,
                    LspRequest::Hover { .. } => PendingKind::Hover,
                    LspRequest::References {
                        include_declaration,
                        ..
                    } => PendingKind::References {
                        include_declaration,
                    },
                    _ => PendingKind::Definition,
                };
                match self.phase {
                    Phase::Ready(ready) => {
                        self.position_request(ready, kind, document.clone(), ticket, position)
                    }
                    Phase::Starting(_) => {
                        if kind == PendingKind::Completion {
                            self.waiting.retain(|waiting| {
                                !matches!(waiting, LspRequest::Completion { .. })
                            });
                        }
                        self.waiting.push_back(request);
                        Vec::new()
                    }
                    _ => error("LSP is not initialized"),
                }
            }
            LspRequest::Shutdown => self.shutdown(),
        }
    }

    pub fn receive(&mut self, message: Value) -> Vec<Action> {
        if message.get("method").is_some() {
            if message.get("id").is_none() {
                return self.notification(&message);
            }
            if message["method"] == "workspace/applyEdit" {
                return self.request_workspace_apply(&message);
            }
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
        if let Some(pending) = self.rename.take_if(|pending| pending.id == id) {
            return vec![Action::Event(LspMessage::WorkspaceEdit {
                request: pending.request,
                result: workspace::rename_reply(&message, ready.encoding),
                followup: Default::default(),
            })];
        }
        if let Some(actions) = self.receive_code_actions(ready, id, &message) {
            return actions;
        }
        if let Some(symbols) = self.symbols.take_if(|pending| pending.id == id) {
            return match symbols.uri {
                Some(uri) => vec![symbol_result(
                    symbols.request,
                    symbols::document(&message, &uri, ready.encoding),
                )],
                None => self.receive_workspace_symbols(ready, symbols.request, &message),
            };
        }
        if let Some(batch) = &mut self.resolving_symbols
            && let Some(index) = batch.pending.remove(&id)
        {
            batch.matches[index] = symbols::resolved(&message, ready.encoding);
            let batch = self
                .resolving_symbols
                .take()
                .expect("active symbol resolution");
            return self.advance_symbol_resolution(batch);
        }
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
        if pending.kind == PendingKind::Completion {
            return vec![Action::Event(LspMessage::Completion {
                request: pending.request,
                uri: pending.uri,
                version: pending.version,
                result: completion::decode(ready.encoding, &document.snapshot, &message),
            })];
        }
        if matches!(pending.kind, PendingKind::References { .. }) {
            return vec![Action::Event(LspMessage::References {
                request: pending.request,
                uri: pending.uri,
                version: pending.version,
                result: decode_references(&message, ready.encoding),
            })];
        }
        if pending.kind == PendingKind::Format {
            return vec![Action::Event(LspMessage::Format {
                request: pending.request,
                uri: pending.uri,
                version: pending.version,
                result: decode_formatting(&message, ready.encoding, &document.snapshot),
            })];
        }
        if let Some(remote) = message.get("error") {
            let fallback = match pending.kind {
                PendingKind::Hover => "LSP hover failed",
                PendingKind::Definition => "LSP definition failed",
                PendingKind::Completion | PendingKind::References { .. } | PendingKind::Format => {
                    unreachable!()
                }
            };
            return error(remote["message"].as_str().unwrap_or(fallback));
        }
        if pending.kind == PendingKind::Definition {
            let Ok(response) =
                serde_json::from_value::<Option<GotoDefinitionResponse>>(message["result"].clone())
            else {
                return error("invalid LSP definition response");
            };
            let utf16 = ready.encoding == PositionEncoding::Utf16;
            let location = |uri: lsp_types::Uri, start: lsp_types::Position| LspLocation {
                uri: uri.as_str().to_owned(),
                line: start.line,
                character: start.character,
                utf16,
            };
            let locations = match response {
                None => Vec::new(),
                Some(GotoDefinitionResponse::Scalar(target)) => {
                    vec![location(target.uri, target.range.start)]
                }
                Some(GotoDefinitionResponse::Array(targets)) => targets
                    .into_iter()
                    .map(|target| location(target.uri, target.range.start))
                    .collect(),
                Some(GotoDefinitionResponse::Link(links)) => links
                    .into_iter()
                    .map(|link| location(link.target_uri, link.target_selection_range.start))
                    .collect(),
            };
            return vec![Action::Event(LspMessage::Definition {
                request: pending.request,
                uri: pending.uri,
                version: pending.version,
                locations,
            })];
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
            self.code_actions.configure(&capabilities);
            let (open_close, changes, (save, save_text)) = match capabilities.text_document_sync {
                Some(TextDocumentSyncCapability::Kind(kind)) => (true, kind, (false, false)),
                Some(TextDocumentSyncCapability::Options(options)) => (
                    options.open_close.unwrap_or(false),
                    options.change.unwrap_or(TextDocumentSyncKind::NONE),
                    match options.save {
                        Some(lsp_types::TextDocumentSyncSaveOptions::Supported(supported)) => {
                            (supported, false)
                        }
                        Some(lsp_types::TextDocumentSyncSaveOptions::SaveOptions(save)) => {
                            (true, save.include_text.unwrap_or(false))
                        }
                        None => (false, false),
                    },
                ),
                None => (false, TextDocumentSyncKind::NONE, (false, false)),
            };
            Some(Ready {
                encoding,
                open_close,
                changes,
                save,
                save_text,
                completion: capabilities.completion_provider.is_some(),
                references: matches!(
                    capabilities.references_provider,
                    Some(OneOf::Left(true) | OneOf::Right(_))
                ),
                formatting: matches!(
                    capabilities.document_formatting_provider,
                    Some(OneOf::Left(true) | OneOf::Right(_))
                ),
                range_formatting: matches!(
                    capabilities.document_range_formatting_provider,
                    Some(OneOf::Left(true) | OneOf::Right(_))
                ),
                document_symbols: matches!(
                    capabilities.document_symbol_provider,
                    Some(OneOf::Left(true) | OneOf::Right(_))
                ),
                workspace_symbols: matches!(
                    capabilities.workspace_symbol_provider,
                    Some(OneOf::Left(true) | OneOf::Right(_))
                ),
                workspace_symbol_resolve: matches!(
                    capabilities.workspace_symbol_provider,
                    Some(OneOf::Right(WorkspaceSymbolOptions {
                        resolve_provider: Some(true),
                        ..
                    }))
                ),
                rename: matches!(
                    capabilities.rename_provider,
                    Some(OneOf::Left(true) | OneOf::Right(_))
                ),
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

    fn track(&mut self, document: LspDocument) -> Vec<Action> {
        let previous = self.documents.get(&document.uri);
        if previous.is_some_and(|old| {
            old.snapshot.version() > document.snapshot.version()
                || (old.snapshot.version() == document.snapshot.version()
                    && old.snapshot.shares_text(&document.snapshot))
        }) {
            return Vec::new();
        }
        let already_tracked = previous.is_some();
        let update = match (&self.phase, previous) {
            (Phase::Ready(ready), Some(old)) => did_change(*ready, old, &document),
            (Phase::Ready(ready), None) if ready.open_close => did_open(&document),
            _ => None,
        };
        let mut actions = Vec::new();
        if already_tracked {
            actions.extend(self.cancel_completion(Some(&document.uri)));
            self.pending
                .retain(|_, request| request.uri != document.uri);
        }
        actions.extend(update);
        let sent = self.sent.entry(document.uri.clone()).or_default();
        if sent
            .back()
            .is_some_and(|last| last.version() >= document.snapshot.version())
        {
            sent.clear();
        }
        sent.push_back(document.snapshot.clone());
        if sent.len() > RETAINED_VERSIONS {
            sent.pop_front();
        }
        if !already_tracked {
            self.seen.remove(&document.uri);
            self.on_disk
                .insert(document.uri.clone(), document.snapshot.clone());
        }
        // Diagnostics published while the document was closed refer to the
        // text the server read itself, which is what the editor just loaded.
        if let (Phase::Ready(ready), Some(raw)) =
            (&self.phase, self.untracked.remove(&document.uri))
        {
            let version = document.snapshot.version();
            self.code_actions
                .diagnostics
                .insert(document.uri.clone(), (version, raw.clone()));
            self.seen.insert(
                document.uri.clone(),
                raw.iter().map(|known| (known.clone(), version)).collect(),
            );
            actions.push(diagnostics_event(
                *ready,
                &document.uri,
                &document.snapshot,
                raw,
            ));
        }
        self.documents.insert(document.uri.clone(), document);
        actions
    }

    fn notification(&mut self, message: &Value) -> Vec<Action> {
        if message["method"] != "textDocument/publishDiagnostics" {
            return Vec::new();
        }
        let Phase::Ready(ready) = self.phase else {
            return Vec::new();
        };
        let Ok(params) =
            serde_json::from_value::<PublishDiagnosticsParams>(message["params"].clone())
        else {
            return error("invalid LSP diagnostics notification");
        };
        let uri = params.uri.as_str().to_owned();
        let Some(sent) = self
            .sent
            .get(&uri)
            .filter(|_| self.documents.contains_key(&uri))
        else {
            if params.diagnostics.is_empty() {
                self.untracked.remove(&uri);
                return vec![Action::Event(LspMessage::Diagnostics {
                    uri,
                    version: None,
                    diagnostics: Vec::new(),
                })];
            }
            self.untracked.insert(uri, params.diagnostics);
            return Vec::new();
        };
        // A versioned publication is positioned against the text the server
        // saw for that version. Without a version, the latest text is used.
        let snapshot = match params.version {
            Some(version) => {
                let Ok(version) = u64::try_from(version) else {
                    return Vec::new();
                };
                let Some(snapshot) = sent.iter().find(|snapshot| snapshot.version() == version)
                else {
                    return Vec::new();
                };
                snapshot
            }
            None => sent.back().expect("tracked document was sent"),
        };
        let version = snapshot.version();
        if sent
            .back()
            .is_some_and(|current| current.version() == version)
        {
            self.code_actions
                .diagnostics
                .insert(uri.clone(), (version, params.diagnostics.clone()));
        }
        let seen = self.seen.entry(uri.clone()).or_default();
        seen.retain(|(_, first)| sent.iter().any(|snapshot| snapshot.version() == *first));
        let mut diagnostics: Vec<_> = params
            .diagnostics
            .into_iter()
            .map(|raw| {
                let first = seen
                    .iter()
                    .find(|(known, _)| *known == raw)
                    .map(|&(_, first)| first);
                if first.is_none() {
                    seen.push((raw.clone(), version));
                }
                // A position that does not fit this version's text was not
                // computed from it. Servers that check the file on disk
                // (rust-analyzer's `cargo check`) publish such results under
                // the edited version; the text last saved is then the source.
                let saved = self.on_disk.get(&uri).filter(|saved| {
                    first.is_none()
                        && saved.version() != version
                        && !fits(ready, snapshot, &raw.range)
                        && fits(ready, saved, &raw.range)
                });
                let earlier = saved
                    .or_else(|| {
                        first.filter(|&first| first != version).and_then(|first| {
                            sent.iter().find(|snapshot| snapshot.version() == first)
                        })
                    })
                    .map(|earlier| {
                        let decoded = decode_diagnostic(ready, earlier, raw.clone());
                        (earlier.version(), decoded.range)
                    });
                LspDiagnostic {
                    earlier,
                    ..decode_diagnostic(ready, snapshot, raw)
                }
            })
            .collect();
        sort_diagnostics(&mut diagnostics);
        vec![Action::Event(LspMessage::Diagnostics {
            uri,
            version: Some(version),
            diagnostics,
        })]
    }

    fn saved(&mut self, uri: &str, written: Snapshot) -> Option<Action> {
        // Results computed after a save describe the saved text, so earlier
        // copies no longer identify re-sent diagnostics.
        self.seen.remove(uri);
        if self.documents.contains_key(uri) {
            self.on_disk.insert(uri.to_owned(), written.clone());
        }
        let Phase::Ready(ready) = self.phase else {
            return None;
        };
        if !ready.save || !self.documents.contains_key(uri) {
            return None;
        }
        Some(Action::Send(notification(
            "textDocument/didSave",
            lsp_types::DidSaveTextDocumentParams {
                text_document: TextDocumentIdentifier {
                    uri: uri.parse().ok()?,
                },
                text: ready.save_text.then(|| written.text()),
            },
        )))
    }

    fn close_document(&mut self, uri: &str) -> Option<Action> {
        self.documents.remove(uri)?;
        self.sent.remove(uri);
        self.seen.remove(uri);
        self.on_disk.remove(uri);
        self.pending.retain(|_, request| request.uri != uri);
        self.code_actions.diagnostics.remove(uri);
        self.symbols
            .take_if(|request| request.uri.as_deref() == Some(uri));
        self.rename.take_if(|request| request.uri == uri);
        self.waiting.retain(|request| {
            !matches!(
                request,
                LspRequest::Hover { document, .. }
                    | LspRequest::Definition { document, .. }
                    | LspRequest::References { document, .. }
                    | LspRequest::Format { document, .. }
                    | LspRequest::Completion { document, .. }
                    | LspRequest::Rename { document, .. }
                    | LspRequest::Symbols { query: LspSymbolQuery::Document(document), .. }
                    if document.uri == uri
            )
        });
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

    fn cancel_completion(&mut self, uri: Option<&str>) -> Option<Action> {
        let id = self.pending.iter().find_map(|(&id, pending)| {
            (pending.kind == PendingKind::Completion && uri.is_none_or(|uri| pending.uri == uri))
                .then_some(id)
        })?;
        self.pending.remove(&id);
        Some(cancel_request(id))
    }

    fn position_request(
        &mut self,
        ready: Ready,
        kind: PendingKind,
        document: LspDocument,
        request: u64,
        position: Pos,
    ) -> Vec<Action> {
        let mut actions = self.track(document.clone());
        if self.documents.get(&document.uri).is_none_or(|current| {
            current.snapshot.version() != document.snapshot.version()
                || !current.snapshot.shares_text(&document.snapshot)
        }) {
            return actions;
        }
        if kind == PendingKind::Completion {
            actions.extend(self.cancel_completion(None));
            if !ready.completion {
                actions.push(Action::Event(LspMessage::Completion {
                    request,
                    uri: document.uri,
                    version: document.snapshot.version(),
                    result: Err("server does not support completion".into()),
                }));
                return actions;
            }
        }
        if matches!(kind, PendingKind::References { .. }) && !ready.references {
            actions.push(Action::Event(LspMessage::References {
                request,
                uri: document.uri,
                version: document.snapshot.version(),
                result: Err("server does not support references".into()),
            }));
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
            PendingRequest {
                kind,
                request,
                uri: document.uri,
                version: document.snapshot.version(),
            },
        );
        let text_document_position_params = TextDocumentPositionParams {
            text_document: TextDocumentIdentifier { uri },
            position,
        };
        actions.push(Action::Send(match kind {
            PendingKind::Hover => rpc_request(
                id,
                "textDocument/hover",
                HoverParams {
                    text_document_position_params,
                    work_done_progress_params: Default::default(),
                },
            ),
            PendingKind::Definition => rpc_request(
                id,
                "textDocument/definition",
                GotoDefinitionParams {
                    text_document_position_params,
                    work_done_progress_params: Default::default(),
                    partial_result_params: Default::default(),
                },
            ),
            PendingKind::References {
                include_declaration,
            } => rpc_request(
                id,
                "textDocument/references",
                ReferenceParams {
                    text_document_position: text_document_position_params,
                    context: ReferenceContext {
                        include_declaration,
                    },
                    work_done_progress_params: Default::default(),
                    partial_result_params: Default::default(),
                },
            ),
            PendingKind::Completion => rpc_request(
                id,
                "textDocument/completion",
                CompletionParams {
                    text_document_position: text_document_position_params,
                    work_done_progress_params: Default::default(),
                    partial_result_params: Default::default(),
                    context: Some(CompletionContext {
                        trigger_kind: CompletionTriggerKind::INVOKED,
                        trigger_character: None,
                    }),
                },
            ),
            PendingKind::Format => unreachable!(),
        }));
        actions
    }

    fn request_rename(
        &mut self,
        ready: Ready,
        document: LspDocument,
        request: u64,
        position: Pos,
        new_name: String,
    ) -> Vec<Action> {
        let mut actions = Vec::new();
        if let Some(previous) = self.rename.take() {
            actions.push(cancel_request(previous.id));
        }
        let failure = |error: &str| {
            Action::Event(LspMessage::WorkspaceEdit {
                request,
                result: Err(error.into()),
                followup: Default::default(),
            })
        };
        if !ready.rename {
            actions.push(failure("server does not support rename"));
            return actions;
        }
        let (Ok(uri), Some(position)) = (
            document.uri.parse(),
            ready.encoding.encode(&document.snapshot, position),
        ) else {
            actions.push(failure("invalid rename position"));
            return actions;
        };
        actions.extend(self.track(document.clone()));
        if self.documents.get(&document.uri).is_none_or(|current| {
            current.snapshot.version() != document.snapshot.version()
                || !current.snapshot.shares_text(&document.snapshot)
        }) {
            actions.push(failure("rename document changed"));
            return actions;
        }
        let id = self.next_id();
        self.rename = Some(PendingRename {
            id,
            request,
            uri: document.uri,
        });
        actions.push(Action::Send(rpc_request(
            id,
            "textDocument/rename",
            RenameParams {
                text_document_position: TextDocumentPositionParams {
                    text_document: TextDocumentIdentifier { uri },
                    position,
                },
                new_name,
                work_done_progress_params: Default::default(),
            },
        )));
        actions
    }

    fn request_symbols(
        &mut self,
        ready: Ready,
        request: u64,
        query: LspSymbolQuery,
    ) -> Vec<Action> {
        let mut actions = self.cancel_symbols(None);
        let failure = |message: &str| symbol_result(request, Err(message.into()));
        let id = self.next_id();
        let (uri, message) = match query {
            LspSymbolQuery::Document(document) => {
                if !ready.document_symbols {
                    actions.push(failure("server does not support document symbols"));
                    return actions;
                }
                let Ok(uri) = document.uri.parse() else {
                    actions.push(failure("invalid symbol document URI"));
                    return actions;
                };
                actions.extend(self.track(document.clone()));
                if self.documents.get(&document.uri).is_none_or(|current| {
                    current.snapshot.version() != document.snapshot.version()
                        || !current.snapshot.shares_text(&document.snapshot)
                }) {
                    return actions;
                }
                let params = DocumentSymbolParams {
                    text_document: TextDocumentIdentifier { uri },
                    work_done_progress_params: Default::default(),
                    partial_result_params: Default::default(),
                };
                (
                    Some(document.uri),
                    rpc_request(id, "textDocument/documentSymbol", params),
                )
            }
            LspSymbolQuery::Workspace(query) => {
                if !ready.workspace_symbols {
                    actions.push(failure("server does not support workspace symbols"));
                    return actions;
                }
                (
                    None,
                    rpc_request(
                        id,
                        "workspace/symbol",
                        WorkspaceSymbolParams {
                            query,
                            ..Default::default()
                        },
                    ),
                )
            }
        };
        self.symbols = Some(PendingSymbols { id, request, uri });
        actions.push(Action::Send(message));
        actions
    }

    fn receive_workspace_symbols(
        &mut self,
        ready: Ready,
        request: u64,
        message: &Value,
    ) -> Vec<Action> {
        let candidates = match symbols::workspace(message, ready.encoding) {
            Ok(candidates) => candidates,
            Err(error) => return vec![symbol_result(request, Err(error))],
        };
        let mut batch = ResolvingSymbols {
            request,
            pending: BTreeMap::new(),
            queued: VecDeque::new(),
            matches: Vec::with_capacity(candidates.len()),
        };
        for candidate in candidates {
            match candidate {
                symbols::Candidate::Located(symbol) => batch.matches.push(Some(symbol)),
                symbols::Candidate::NeedsRange(symbol) if ready.workspace_symbol_resolve => {
                    batch.queued.push_back((batch.matches.len(), symbol));
                    batch.matches.push(None);
                }
                symbols::Candidate::NeedsRange(_) => {}
            }
        }
        self.advance_symbol_resolution(batch)
    }

    fn cancel_symbols(&mut self, request: Option<u64>) -> Vec<Action> {
        let mut actions = Vec::new();
        if let Some(query) = self
            .symbols
            .take_if(|query| request.is_none_or(|id| query.request == id))
        {
            actions.push(cancel_request(query.id));
        }
        if let Some(batch) = self
            .resolving_symbols
            .take_if(|batch| request.is_none_or(|id| batch.request == id))
        {
            actions.extend(batch.pending.into_keys().map(cancel_request));
        }
        actions
    }

    fn advance_symbol_resolution(&mut self, mut batch: ResolvingSymbols) -> Vec<Action> {
        let mut actions = Vec::new();
        while batch.pending.len() < SYMBOL_RESOLVE_CONCURRENCY
            && let Some((index, symbol)) = batch.queued.pop_front()
        {
            let id = self.next_id();
            batch.pending.insert(id, index);
            actions.push(Action::Send(rpc_request(
                id,
                "workspaceSymbol/resolve",
                symbol,
            )));
        }
        if batch.pending.is_empty() {
            let had_candidates = !batch.matches.is_empty();
            let matches: Vec<_> = batch.matches.into_iter().flatten().collect();
            let result = if had_candidates && matches.is_empty() {
                Err("could not resolve workspace symbol locations".into())
            } else {
                Ok(matches)
            };
            actions.push(symbol_result(batch.request, result));
        } else {
            self.resolving_symbols = Some(batch);
        }
        actions
    }

    fn formatting_request(
        &mut self,
        ready: Ready,
        document: LspDocument,
        request: u64,
        range: Option<std::ops::Range<Pos>>,
        tab_size: u32,
        insert_spaces: bool,
    ) -> Vec<Action> {
        let mut actions = self.track(document.clone());
        let version = document.snapshot.version();
        if self.documents.get(&document.uri).is_none_or(|current| {
            current.snapshot.version() != version
                || !current.snapshot.shares_text(&document.snapshot)
        }) {
            return actions;
        }
        let report = |message: &str| {
            Action::Event(LspMessage::Format {
                request,
                uri: document.uri.clone(),
                version,
                result: Err(message.into()),
            })
        };
        let Ok(uri) = document.uri.parse() else {
            actions.push(report("invalid formatting document URI"));
            return actions;
        };
        let options = FormattingOptions {
            tab_size,
            insert_spaces,
            ..Default::default()
        };
        let text_document = TextDocumentIdentifier { uri };
        let id = self.next_id();
        let message = if let Some(range) = range {
            if !ready.range_formatting {
                actions.push(report("server does not support range formatting"));
                return actions;
            }
            let encode = |pos| ready.encoding.encode(&document.snapshot, pos);
            let (Some(start), Some(end)) = (encode(range.start), encode(range.end)) else {
                actions.push(report("invalid formatting range"));
                return actions;
            };
            rpc_request(
                id,
                "textDocument/rangeFormatting",
                DocumentRangeFormattingParams {
                    text_document,
                    range: lsp_types::Range { start, end },
                    options,
                    work_done_progress_params: Default::default(),
                },
            )
        } else {
            if !ready.formatting {
                actions.push(report("server does not support document formatting"));
                return actions;
            }
            rpc_request(
                id,
                "textDocument/formatting",
                DocumentFormattingParams {
                    text_document,
                    options,
                    work_done_progress_params: Default::default(),
                },
            )
        };
        self.pending.insert(
            id,
            PendingRequest {
                kind: PendingKind::Format,
                request,
                uri: document.uri,
                version,
            },
        );
        actions.push(Action::Send(message));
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

fn cancel_request(id: u64) -> Action {
    Action::Send(notification("$/cancelRequest", json!({ "id": id })))
}

fn symbol_result(request: u64, result: Result<Vec<LspSymbol>, String>) -> Action {
    Action::Event(LspMessage::Symbols { request, result })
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

/// Position `raw` against `snapshot`, clamping out-of-range positions to
/// the text as LSP clients are expected to.
fn decode_diagnostic(
    ready: Ready,
    snapshot: &Snapshot,
    raw: lsp_types::Diagnostic,
) -> LspDiagnostic {
    let utf16 = ready.encoding == PositionEncoding::Utf16;
    let position = |position: lsp_types::Position| {
        let last = snapshot.line_count().saturating_sub(1);
        let line = position.line as usize;
        if line > last {
            let length = snapshot.line(last).map_or(0, |text| text.len());
            return Pos {
                line: last,
                byte: length,
            };
        }
        let text = snapshot.line(line).unwrap_or_default();
        let text = text.strip_suffix('\n').unwrap_or(&text);
        Pos {
            line,
            byte: rv_core::decode_lsp_column(text, position.character, utf16),
        }
    };
    let start = position(raw.range.start);
    let end = position(raw.range.end);
    let end = if (end.line, end.byte) < (start.line, start.byte) {
        start
    } else {
        end
    };
    LspDiagnostic {
        range: start..end,
        severity: match raw.severity {
            Some(lsp_types::DiagnosticSeverity::WARNING) => DiagnosticSeverity::Warning,
            Some(lsp_types::DiagnosticSeverity::INFORMATION) => DiagnosticSeverity::Information,
            Some(lsp_types::DiagnosticSeverity::HINT) => DiagnosticSeverity::Hint,
            _ => DiagnosticSeverity::Error,
        },
        message: raw.message,
        source: raw.source,
        earlier: None,
    }
}

/// Whether `range` addresses existing lines and columns of `snapshot`.
fn fits(ready: Ready, snapshot: &Snapshot, range: &lsp_types::Range) -> bool {
    let utf16 = ready.encoding == PositionEncoding::Utf16;
    [range.start, range.end].into_iter().all(|position| {
        let Some(text) = snapshot.line(position.line as usize) else {
            return false;
        };
        let text = text.strip_suffix('\n').unwrap_or(&text);
        let length = if utf16 {
            text.encode_utf16().count()
        } else {
            text.len()
        };
        position.character as usize <= length
    })
}

fn sort_diagnostics(diagnostics: &mut [LspDiagnostic]) {
    diagnostics.sort_by_key(|diagnostic| {
        let start = diagnostic.range.start;
        (start.line, start.byte, diagnostic.severity)
    });
}

/// Diagnostics for a document that was not tracked when they were published,
/// positioned against the text the editor now tracks.
fn diagnostics_event(
    ready: Ready,
    uri: &str,
    snapshot: &Snapshot,
    raw: Vec<lsp_types::Diagnostic>,
) -> Action {
    let mut diagnostics: Vec<_> = raw
        .into_iter()
        .map(|raw| decode_diagnostic(ready, snapshot, raw))
        .collect();
    sort_diagnostics(&mut diagnostics);
    Action::Event(LspMessage::Diagnostics {
        uri: uri.to_owned(),
        version: Some(snapshot.version()),
        diagnostics,
    })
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

fn decode_references(
    message: &Value,
    encoding: PositionEncoding,
) -> Result<Vec<LspLocation>, String> {
    if let Some(remote) = message.get("error") {
        return Err(remote["message"]
            .as_str()
            .unwrap_or("LSP references failed")
            .into());
    }
    let result = message
        .get("result")
        .ok_or("invalid LSP references response")?;
    let locations = Option::<Vec<lsp_types::Location>>::deserialize(result)
        .map_err(|_| "invalid LSP references response")?;
    Ok(locations
        .into_iter()
        .flatten()
        .map(|location| LspLocation {
            uri: location.uri.as_str().to_owned(),
            line: location.range.start.line,
            character: location.range.start.character,
            utf16: encoding == PositionEncoding::Utf16,
        })
        .collect())
}

fn decode_formatting(
    message: &Value,
    encoding: PositionEncoding,
    snapshot: &Snapshot,
) -> Result<Vec<rv_core::LspTextEdit>, String> {
    if let Some(remote) = message.get("error") {
        return Err(remote["message"]
            .as_str()
            .unwrap_or("LSP formatting failed")
            .into());
    }
    let invalid = "invalid LSP formatting response";
    let result = message.get("result").ok_or(invalid)?;
    let edits = Option::<Vec<lsp_types::TextEdit>>::deserialize(result).map_err(|_| invalid)?;
    let decode = |position| {
        let decoded = encoding.decode(snapshot, position)?;
        (encoding.encode(snapshot, decoded)? == position).then_some(decoded)
    };
    edits
        .into_iter()
        .flatten()
        .map(|edit| {
            Ok(rv_core::LspTextEdit {
                range: decode(edit.range.start).ok_or(invalid)?
                    ..decode(edit.range.end).ok_or(invalid)?,
                text: edit.new_text,
            })
        })
        .collect()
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
