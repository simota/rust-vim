use crate::quickfix::{Item, QuickfixEntry, QuickfixUpdate};
use crate::{BufferId, Editor, Effect, WindowId};
use rv_core::{
    AnchorChanges, Buffer, DiagnosticSeverity, LineChanges, LspDiagnostic, LspDocument,
    LspLocation, LspMessage, LspRequest, NativePos, Pos, file_uri,
};
use std::borrow::Cow;
use std::collections::{HashMap, VecDeque};
use std::ops::Range;

mod completion;
mod formatting;
mod symbols;
pub(super) mod workspace;

/// Line edits kept per buffer so late diagnostics can be carried forward.
const ANCHOR_LOG: usize = 64;

#[derive(Default)]
pub(super) struct LspState {
    enabled: bool,
    /// Documents open in the server: every loaded buffer with a file name.
    documents: HashMap<BufferId, LspDocument>,
    hover: Option<u64>,
    definition: Option<u64>,
    locations: Option<PendingLocations>,
    formatting: Option<formatting::Pending>,
    symbols: Option<symbols::Pending>,
    workspace: Option<workspace::Pending>,
    code_actions: Option<workspace::Menu>,
    completion: Option<completion::State>,
    diagnostics: HashMap<BufferId, BufferDiagnostics>,
    anchors: HashMap<BufferId, AnchorLog>,
    saved: Vec<(BufferId, rv_core::Snapshot)>,
}

struct PendingLocations {
    request: u64,
    window: WindowId,
    cursor: (usize, usize),
    revision: u64,
    title: &'static str,
    label: &'static str,
}

/// Diagnostics positioned against one version of one buffer instance.
struct BufferDiagnostics {
    uri: String,
    instance: u64,
    version: u64,
    items: Vec<LspDiagnostic>,
    spans: Vec<DiagnosticSpan>,
}

#[derive(Default)]
struct AnchorLog {
    instance: u64,
    entries: VecDeque<(u64, u64, Option<LineChanges>)>,
}

/// A non-overlapping diagnostic range in line and byte coordinates, so edits
/// on other lines only renumber it. Where server ranges overlap, the most
/// severe diagnostic decides the style.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticSpan {
    pub start: Pos,
    pub end: Pos,
    pub severity: DiagnosticSeverity,
}

fn key(pos: Pos) -> (usize, usize) {
    (pos.line, pos.byte)
}

impl Editor {
    pub fn enable_lsp(&mut self) {
        self.lsp.enabled = true;
    }

    fn buffer_uri(&self, buffer: BufferId) -> Option<String> {
        let path = self.syntax_path(buffer)?;
        if path.is_absolute() {
            file_uri(path)
        } else {
            file_uri(&self.working_directory.as_ref()?.join(path))
        }
    }

    fn lsp_document_for(&self, buffer: BufferId) -> Option<LspDocument> {
        let path = self.syntax_path(buffer)?;
        let uri = self.buffer_uri(buffer)?;
        let language = match path.extension().and_then(std::ffi::OsStr::to_str) {
            Some("rs") => "rust",
            Some("py") => "python",
            Some("js") => "javascript",
            Some("ts") => "typescript",
            Some("lua") => "lua",
            Some("c") => "c",
            Some("h" | "cpp" | "hpp" | "cc") => "cpp",
            _ => "plaintext",
        };
        Some(LspDocument {
            uri,
            language: language.to_owned(),
            snapshot: self.buffers.get(buffer)?.snapshot(),
        })
    }

    /// The document of the active window's buffer.
    fn lsp_document(&self) -> Option<(BufferId, LspDocument)> {
        let buffer = self.window(self.active_window_id())?.buffer_id();
        Some((buffer, self.lsp_document_for(buffer)?))
    }

    /// Keep the server's open documents equal to the loaded named buffers, so
    /// hidden buffers with unsaved changes are not replaced by file contents.
    pub fn refresh_lsp(&mut self) -> Vec<Effect> {
        if !self.lsp.enabled {
            return Vec::new();
        }
        self.sync_lsp_anchors();
        let mut current: Vec<_> = self
            .buffers
            .keys()
            .filter(|id| {
                self.files.contains_key(id)
                    || self.windows.values().any(|window| window.buffer == *id)
            })
            .filter_map(|id| Some((id, self.lsp_document_for(id)?)))
            .collect();
        current.sort_unstable_by_key(|(id, _)| *id);
        let mut effects = Vec::new();
        let mut closed: Vec<_> = self
            .lsp
            .documents
            .iter()
            .filter(|(id, previous)| {
                current
                    .iter()
                    .all(|(next, document)| next != *id || document.uri != previous.uri)
            })
            .map(|(id, previous)| (*id, previous.uri.clone()))
            .collect();
        closed.sort_unstable();
        for (id, uri) in closed {
            self.lsp.documents.remove(&id);
            effects.push(Effect::Lsp(LspRequest::Close { uri }));
        }
        for (id, document) in current {
            if self
                .lsp
                .documents
                .get(&id)
                .is_some_and(|previous| same_document(previous, &document))
            {
                continue;
            }
            if self
                .windows
                .get(self.active_window)
                .is_some_and(|window| window.buffer == id)
            {
                self.lsp.hover = None;
                self.lsp.definition = None;
                self.lsp.locations = None;
                self.lsp.formatting = None;
            }
            effects.push(Effect::Lsp(LspRequest::Track(document.clone())));
            if let std::collections::hash_map::Entry::Vacant(entry) = self.lsp.anchors.entry(id) {
                // Record edits from the version sent now, not from whenever
                // the buffer last reported changes.
                let changes = self.buffers[id].take_anchor_changes();
                entry.insert(AnchorLog {
                    instance: changes.instance,
                    entries: VecDeque::new(),
                });
            }
            self.lsp.documents.insert(id, document);
        }
        for (id, written) in std::mem::take(&mut self.lsp.saved) {
            if let Some(document) = self.lsp.documents.get(&id) {
                effects.push(Effect::Lsp(LspRequest::Saved {
                    uri: document.uri.clone(),
                    written,
                }));
            }
        }
        effects
    }

    /// Carry stored diagnostics through the line edits made since the last
    /// call, and record those edits for publications that arrive late.
    fn sync_lsp_anchors(&mut self) {
        let mut ids: Vec<_> = self
            .lsp
            .anchors
            .keys()
            .chain(self.lsp.diagnostics.keys())
            .copied()
            .collect();
        ids.sort_unstable();
        ids.dedup();
        for id in ids {
            let Some(buffer) = self.buffers.get_mut(id) else {
                self.lsp.anchors.remove(&id);
                self.lsp.diagnostics.remove(&id);
                continue;
            };
            let changes = buffer.take_anchor_changes();
            let log = self.lsp.anchors.entry(id).or_default();
            if changes.reset || log.instance != changes.instance {
                log.entries.clear();
                log.instance = changes.instance;
            }
            if !changes.reset && changes.from != changes.to {
                if log.entries.len() == ANCHOR_LOG {
                    log.entries.pop_front();
                }
                log.entries
                    .push_back((changes.from, changes.to, changes.lines));
            }
            if let Some(stored) = self.lsp.diagnostics.get_mut(&id) {
                if !carry(stored, changes) {
                    self.lsp.diagnostics.remove(&id);
                    continue;
                }
                if changes.lines.is_some() {
                    stored.spans = spans(&self.buffers[id], &stored.items);
                }
            }
        }
        let documents = &self.lsp.documents;
        let diagnostics = &self.lsp.diagnostics;
        self.lsp
            .anchors
            .retain(|id, _| documents.contains_key(id) || diagnostics.contains_key(id));
    }

    fn buffer_for_uri(&self, uri: &str) -> Option<BufferId> {
        if let Some((&id, _)) = self
            .lsp
            .documents
            .iter()
            .find(|(_, document)| document.uri == uri)
        {
            return Some(id);
        }
        let path = rv_core::file_path_from_uri(uri)?;
        self.find_named_buffer(&path)
            .filter(|&id| self.buffer_uri(id).as_deref() == Some(uri))
    }

    fn store_diagnostics(&mut self, uri: &str, version: Option<u64>, items: Vec<LspDiagnostic>) {
        let Some(id) = self.buffer_for_uri(uri) else {
            return;
        };
        self.lsp.anchors.entry(id).or_default();
        self.sync_lsp_anchors();
        let Some(version) = version else {
            self.lsp.diagnostics.remove(&id);
            return;
        };
        let buffer = &self.buffers[id];
        let log = &self.lsp.anchors[&id];
        let current = buffer.version();
        let sent_current = self.lsp.documents.get(&id).is_some_and(|document| {
            document.snapshot.version() == current
                && document.snapshot.shares_text(&buffer.snapshot())
        });
        // A publication that cannot be related to the current text says
        // nothing about it; keep what is shown.
        if (version == current && !sent_current)
            || (version != current && !log.entries.iter().any(|entry| entry.0 == version))
        {
            return;
        }
        // Prefer where a re-sent diagnostic was first published when the
        // edits since then can carry it; otherwise trust this publication.
        let mut mapped: Vec<_> = items
            .into_iter()
            .filter_map(|mut diagnostic| {
                let range = diagnostic
                    .earlier
                    .take()
                    .and_then(|(first, range)| carry_range(log, first, range, current))
                    .or_else(|| carry_range(log, version, diagnostic.range.clone(), current))?;
                diagnostic.range = range;
                Some(diagnostic)
            })
            .collect();
        mapped.sort_by_key(|diagnostic| {
            let start = diagnostic.range.start;
            (start.line, start.byte, diagnostic.severity)
        });
        let spans = spans(buffer, &mapped);
        self.lsp.diagnostics.insert(
            id,
            BufferDiagnostics {
                uri: uri.into(),
                instance: log.instance,
                version: current,
                items: mapped,
                spans,
            },
        );
    }

    /// Tell the server that `buffer` was written to its file.
    pub(super) fn note_lsp_save(&mut self, buffer: BufferId, written: rv_core::Snapshot) {
        if self.lsp.enabled {
            self.lsp.saved.push((buffer, written));
        }
    }

    /// Diagnostic ranges for rendering `buffer`, present only when they were
    /// positioned against its current text.
    pub fn diagnostic_spans(&self, id: BufferId, buffer: &Buffer) -> Option<&[DiagnosticSpan]> {
        let stored = self.lsp.diagnostics.get(&id)?;
        (stored.version == buffer.version() && !stored.spans.is_empty())
            .then_some(stored.spans.as_slice())
    }

    /// Diagnostics of the current buffer, sorted by start position.
    pub fn current_diagnostics(&self) -> &[LspDiagnostic] {
        let id = self.windows[self.active_window].buffer;
        self.lsp
            .diagnostics
            .get(&id)
            .filter(|stored| stored.version == self.buffer().version())
            .map_or(&[], |stored| stored.items.as_slice())
    }

    pub fn lsp_quickfix(
        &mut self,
        current_only: bool,
        severity: DiagnosticSeverity,
        update: QuickfixUpdate,
        title: String,
    ) -> Result<usize, String> {
        if !self.lsp.enabled {
            return Err("LSPサーバが設定されていません".into());
        }
        self.sync_lsp_anchors();
        let current = self.windows[self.active_window].buffer;
        let mut targets: Vec<_> = self
            .lsp
            .diagnostics
            .iter()
            .filter(|&(&id, _)| !current_only || id == current)
            .filter(|&(&id, stored)| {
                self.lsp.documents.contains_key(&id)
                    && self.buffer_uri(id).as_deref() == Some(&stored.uri)
            })
            .collect();
        targets.sort_unstable_by_key(|&(id, _)| self.buffer_number(*id));

        let mut items = Vec::new();
        for (&id, stored) in targets {
            for diagnostic in stored.items.iter().filter(|item| item.severity <= severity) {
                let start = diagnostic.range.start;
                let end = diagnostic.range.end;
                items.push(Item::from_entry(
                    Some(id),
                    QuickfixEntry {
                        lnum: start.line + 1,
                        col: start.byte + 1,
                        end_lnum: end.line + 1,
                        end_col: end.byte + 1,
                        text: summary(diagnostic),
                        valid: true,
                        ..Default::default()
                    },
                ));
            }
        }
        let count = items.len();
        if count != 0 || update == QuickfixUpdate::Replace {
            self.install_quickfix_items(items, update, title);
        }
        Ok(count)
    }

    pub fn list_lsp_diagnostics(&mut self) -> Result<Vec<Effect>, String> {
        if !self.lsp.enabled {
            return Err("LSPサーバが設定されていません".into());
        }
        let lines: Vec<String> = self
            .current_diagnostics()
            .iter()
            .flat_map(|diagnostic| {
                let start = diagnostic.range.start;
                let mut message = diagnostic.message.lines();
                let first = format!(
                    "{}:{} {}",
                    start.line + 1,
                    start.byte + 1,
                    label(diagnostic, message.next().unwrap_or_default())
                );
                std::iter::once(first).chain(message.map(|line| format!("    {line}")))
            })
            .collect();
        if lines.is_empty() {
            self.report_text_cursor_message("LSP: 診断はありません".into());
        } else {
            let lines = lines
                .iter()
                .map(|line| {
                    crate::format_native_message(line.as_bytes(), false)
                        .display()
                        .to_owned()
                })
                .collect();
            self.show_message_output(lines);
        }
        Ok(Vec::new())
    }

    /// Move to the next (or previous) diagnostic start, wrapping around the
    /// buffer when 'wrapscan' is set.
    pub fn step_lsp_diagnostic(&mut self, forward: bool) -> Result<Vec<Effect>, String> {
        if !self.lsp.enabled {
            return Err("LSPサーバが設定されていません".into());
        }
        let diagnostics = self.current_diagnostics();
        if diagnostics.is_empty() {
            return Err("LSP: 診断はありません".into());
        }
        let (line, byte) = self.cursor();
        let here = (line, byte);
        let key = |diagnostic: &LspDiagnostic| {
            let start = diagnostic.range.start;
            (start.line, start.byte)
        };
        let wrap = self.option("wrapscan") == Some(&crate::OptionValue::Bool(true));
        let found = if forward {
            diagnostics
                .iter()
                .position(|diagnostic| key(diagnostic) > here)
                .or_else(|| wrap.then_some(0))
        } else {
            diagnostics
                .iter()
                .rposition(|diagnostic| key(diagnostic) < here)
                .or_else(|| wrap.then(|| diagnostics.len() - 1))
        };
        let Some(index) = found else {
            return Err(if forward {
                "LSP: 次の診断はありません".into()
            } else {
                "LSP: 前の診断はありません".into()
            });
        };
        let total = diagnostics.len();
        let diagnostic = diagnostics[index].clone();
        let buffer = self.buffer();
        let pos = crate::motion::mark_destination_at(buffer, diagnostic.range.start, false)
            .unwrap_or_else(|| buffer.editing_floor_pos(diagnostic.range.start));
        self.clear_ex_line_context();
        self.set_cursor(pos);
        self.windows[self.active_window].desired_column = None;
        let message = format!("({}/{}) {}", index + 1, total, summary(&diagnostic));
        self.report_text_cursor_message(
            crate::format_native_message(message.as_bytes(), false)
                .display()
                .to_owned(),
        );
        Ok(Vec::new())
    }

    pub fn request_lsp_hover(&mut self) -> Result<Vec<Effect>, String> {
        let (mut effects, document, request, position) = self.lsp_position_request()?;
        self.lsp.hover = Some(request);
        effects.push(Effect::Lsp(LspRequest::Hover {
            document,
            request,
            position,
        }));
        Ok(effects)
    }

    pub fn request_lsp_definition(&mut self) -> Result<Vec<Effect>, String> {
        self.start_lsp_definition(false)
    }

    pub fn request_lsp_definition_list(&mut self) -> Result<Vec<Effect>, String> {
        self.start_lsp_definition(true)
    }

    fn start_lsp_definition(&mut self, list: bool) -> Result<Vec<Effect>, String> {
        let (mut effects, document, request, position) = self.lsp_position_request()?;
        self.lsp.symbols = None;
        if list {
            self.start_lsp_locations(request, ":lspdefinition!", "definition");
        } else {
            self.lsp.locations = None;
            self.lsp.definition = Some(request);
        }
        effects.push(Effect::Lsp(LspRequest::Definition {
            document,
            request,
            position,
        }));
        Ok(effects)
    }

    pub fn request_lsp_references(
        &mut self,
        include_declaration: bool,
    ) -> Result<Vec<Effect>, String> {
        let (mut effects, document, request, position) = self.lsp_position_request()?;
        let title = if include_declaration {
            ":lspreferences!"
        } else {
            ":lspreferences"
        };
        self.start_lsp_locations(request, title, "reference");
        effects.push(Effect::Lsp(LspRequest::References {
            document,
            request,
            position,
            include_declaration,
        }));
        Ok(effects)
    }

    fn start_lsp_locations(&mut self, request: u64, title: &'static str, label: &'static str) {
        self.lsp.definition = None;
        self.lsp.symbols = None;
        self.lsp.locations = Some(PendingLocations {
            request,
            window: self.active_window,
            cursor: self.cursor(),
            revision: self.quickfix.revision,
            title,
            label,
        });
    }

    pub(super) fn cancel_lsp_commands(&mut self) -> Vec<Effect> {
        self.lsp.locations = None;
        self.lsp.formatting = None;
        self.lsp.code_actions = None;
        let mut effects = self.cancel_workspace_edit();
        if let Some(query) = self.lsp.symbols.take() {
            effects.push(Effect::Lsp(LspRequest::CancelSymbols {
                request: query.request,
            }));
        }
        effects
    }

    fn lsp_position_request(&mut self) -> Result<(Vec<Effect>, LspDocument, u64, Pos), String> {
        if !self.lsp.enabled {
            return Err("LSPサーバが設定されていません".into());
        }
        let (_, document) = self.lsp_document().ok_or("LSPにはファイル名が必要です")?;
        let effects = self.refresh_lsp();
        let (line, byte) = self.cursor();
        let request = self.next_lsp_request();
        Ok((effects, document, request, Pos { line, byte }))
    }

    fn next_lsp_request(&mut self) -> u64 {
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("LSP request overflow");
        self.next_request
    }

    /// Whether a reply for `uri` at `version` still describes the current document.
    fn reply_is_current(&self, uri: &str, version: u64) -> bool {
        let Some((id, current)) = self.lsp_document() else {
            return false;
        };
        current.uri == uri
            && current.snapshot.version() == version
            && self
                .lsp
                .documents
                .get(&id)
                .is_some_and(|previous| same_document(previous, &current))
    }

    pub(super) fn receive_lsp(&mut self, message: LspMessage) -> Vec<Effect> {
        match message {
            LspMessage::Error { message } => {
                self.report_text_cursor_message(format!("LSP: {message}"));
            }
            LspMessage::Diagnostics {
                uri,
                version,
                diagnostics,
            } => self.store_diagnostics(&uri, version, diagnostics),
            LspMessage::Definition {
                request,
                uri,
                version,
                locations,
            } => {
                if self
                    .lsp
                    .locations
                    .as_ref()
                    .is_some_and(|query| query.request == request)
                {
                    return self.receive_lsp_locations(request, &uri, version, Ok(locations));
                }
                if self.lsp.definition != Some(request) {
                    return Vec::new();
                }
                self.lsp.definition = None;
                if !self.reply_is_current(&uri, version) {
                    return Vec::new();
                }
                let Some(location) = locations.into_iter().next() else {
                    self.report_text_cursor_message("LSP: 定義が見つかりません".into());
                    return Vec::new();
                };
                return self.jump_to_lsp_location(&uri, location);
            }
            LspMessage::References {
                request,
                uri,
                version,
                result,
            } => {
                return self.receive_lsp_locations(request, &uri, version, result);
            }
            LspMessage::Format {
                request,
                uri,
                version,
                result,
            } => {
                self.receive_lsp_format(request, &uri, version, result);
            }
            LspMessage::Symbols { request, result } => {
                return self.receive_lsp_symbols(request, result);
            }
            LspMessage::WorkspaceEdit {
                request,
                result,
                followup,
            } => {
                return self.receive_workspace_edit(request, result, followup);
            }
            LspMessage::CodeActions { request, result } => {
                self.receive_code_actions(request, result);
            }
            LspMessage::CodeActionFinished { request, error } => {
                return self.finish_code_action(request, error);
            }
            LspMessage::Completion {
                request,
                uri,
                version,
                result,
            } => self.receive_lsp_completion(request, &uri, version, result),
            LspMessage::Hover {
                request,
                uri,
                version,
                text,
                ..
            } => {
                if self.lsp.hover != Some(request) {
                    return Vec::new();
                }
                self.lsp.hover = None;
                if !self.reply_is_current(&uri, version) {
                    return Vec::new();
                }
                if let Some(text) = text {
                    let lines = text
                        .lines()
                        .map(|line| {
                            crate::format_native_message(line.as_bytes(), false)
                                .display()
                                .to_owned()
                        })
                        .collect();
                    self.show_message_output(lines);
                } else {
                    self.report_text_cursor_message("LSP: 表示する情報がありません".into());
                }
            }
        }
        Vec::new()
    }

    fn receive_lsp_locations(
        &mut self,
        request: u64,
        uri: &str,
        version: u64,
        result: Result<Vec<LspLocation>, String>,
    ) -> Vec<Effect> {
        let Some(query) = self.lsp.locations.take_if(|query| query.request == request) else {
            return Vec::new();
        };
        if !self.reply_is_current(uri, version)
            || query.window != self.active_window
            || query.cursor != self.cursor()
            || query.revision != self.quickfix.revision
            || self.mode != crate::Mode::Normal
            || self.command_line.is_some()
            || self.command_is_pending()
        {
            return Vec::new();
        }
        match result {
            Ok(locations) => {
                return self.show_lsp_locations(
                    locations
                        .into_iter()
                        .map(|location| (location, query.label.into())),
                    query.title.into(),
                    Some("LSP: ファイル内の位置が見つかりません"),
                );
            }
            Err(message) => self.report_text_cursor_message(format!("LSP: {message}")),
        }
        Vec::new()
    }

    fn show_lsp_locations<'a>(
        &mut self,
        locations: impl IntoIterator<Item = (LspLocation, Cow<'a, str>)>,
        title: String,
        empty: Option<&str>,
    ) -> Vec<Effect> {
        if !self.install_lsp_locations(locations, title) {
            if let Some(message) = empty {
                self.report_text_cursor_message(message.into());
            }
        } else {
            match self.open_quickfix_window(None) {
                Ok(effects) => return effects,
                Err(message) => self.report_text_cursor_message(message),
            }
        }
        Vec::new()
    }

    fn jump_to_lsp_location(&mut self, origin: &str, location: LspLocation) -> Vec<Effect> {
        let current = self.windows[self.active_window].buffer;
        let target = if location.uri == origin {
            Some(current)
        } else {
            rv_core::file_path_from_uri(&location.uri).map(|path| self.name_buffer(path))
        };
        let Some(target) = target else {
            self.report_text_cursor_message(format!("LSP: 開けない場所です: {}", location.uri));
            return Vec::new();
        };
        let line = location.line as usize;
        let loaded = target == current || self.files.contains_key(&target);
        let destination = if loaded {
            let buffer = &self.buffers[target];
            let line = line.min(buffer.line_count().saturating_sub(1));
            let text = buffer.line(line).unwrap_or_default();
            let text = text.strip_suffix('\n').unwrap_or(&text);
            let byte = rv_core::decode_lsp_column(text, location.character, location.utf16);
            let pos = Pos { line, byte };
            crate::jumplist::JumpDestination {
                position: NativePos {
                    line,
                    column: buffer.native_byte_column(pos),
                },
                linewise: false,
                utf16: false,
            }
        } else {
            crate::jumplist::JumpDestination {
                position: NativePos {
                    line,
                    column: location.character as usize,
                },
                linewise: false,
                utf16: location.utf16,
            }
        };
        self.set_pcmark();
        if target == current {
            let buffer = self.buffer();
            let pos = destination.resolve(buffer);
            self.clear_ex_line_context();
            self.set_cursor(pos);
            self.windows[self.active_window].desired_column = None;
            return Vec::new();
        }
        self.jump_to_file_position(target, destination)
    }
}

/// One-line form for the message area: message lines joined by spaces.
fn summary(diagnostic: &LspDiagnostic) -> String {
    let message = diagnostic
        .message
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    label(diagnostic, &message)
}

fn label(diagnostic: &LspDiagnostic, message: &str) -> String {
    match &diagnostic.source {
        Some(source) => format!("{}: {message} [{source}]", diagnostic.severity.label()),
        None => format!("{}: {message}", diagnostic.severity.label()),
    }
}

/// Move `stored` across one recorded step. Returns `false` when the step does
/// not continue from the stored version or the text was replaced.
fn carry(stored: &mut BufferDiagnostics, changes: AnchorChanges) -> bool {
    if changes.reset || stored.instance != changes.instance {
        return false;
    }
    if stored.version == changes.to {
        return true;
    }
    if stored.version != changes.from {
        return false;
    }
    if let Some(lines) = changes.lines {
        stored.items.retain_mut(|diagnostic| {
            let (start, end) = (diagnostic.range.start, diagnostic.range.end);
            let Some((first, last)) = lines.map_unchanged(start.line, end.line) else {
                return false;
            };
            diagnostic.range = Pos {
                line: first,
                byte: start.byte,
            }..Pos {
                line: last,
                byte: end.byte,
            };
            true
        });
    }
    stored.version = changes.to;
    true
}

/// Carry `range`, positioned against version `from`, through the logged
/// edits up to version `to`.
fn carry_range(log: &AnchorLog, from: u64, range: Range<Pos>, to: u64) -> Option<Range<Pos>> {
    if from == to {
        return Some(range);
    }
    let start = log.entries.iter().position(|entry| entry.0 == from)?;
    let mut version = from;
    let (mut first, mut last) = (range.start.line, range.end.line);
    for &(before, after, lines) in log.entries.iter().skip(start) {
        if before != version {
            return None;
        }
        if let Some(lines) = lines {
            (first, last) = lines.map_unchanged(first, last)?;
        }
        version = after;
        if version == to {
            return Some(
                Pos {
                    line: first,
                    byte: range.start.byte,
                }..Pos {
                    line: last,
                    byte: range.end.byte,
                },
            );
        }
    }
    None
}

/// Flatten diagnostics into sorted, non-overlapping ranges. An empty range
/// covers the character it points at so the problem stays visible.
fn spans(buffer: &Buffer, items: &[LspDiagnostic]) -> Vec<DiagnosticSpan> {
    let ranges = items.iter().filter_map(|diagnostic| {
        let (start, end) = (diagnostic.range.start, diagnostic.range.end);
        if key(start) < key(end) {
            return Some((start, end, diagnostic.severity));
        }
        let line = buffer.line(start.line)?;
        let width = line
            .get(start.byte..)?
            .chars()
            .next()
            .filter(|&scalar| scalar != '\n')?
            .len_utf8();
        let end = Pos {
            line: start.line,
            byte: start.byte + width,
        };
        Some((start, end, diagnostic.severity))
    });
    // Sweep the range boundaries keeping a count of open ranges per
    // severity; the most severe open one styles each piece.
    let mut events: Vec<(Pos, bool, DiagnosticSeverity)> = ranges
        .flat_map(|(start, end, severity)| [(start, true, severity), (end, false, severity)])
        .collect();
    events.sort_unstable_by_key(|&(at, _, _)| key(at));
    let mut open = [0usize; 4];
    let mut result: Vec<DiagnosticSpan> = Vec::new();
    let mut index = 0;
    while index < events.len() {
        let at = events[index].0;
        while index < events.len() && events[index].0 == at {
            let (_, starts, severity) = events[index];
            let count = &mut open[severity as usize];
            *count = if starts { *count + 1 } else { *count - 1 };
            index += 1;
        }
        let Some(&(next, _, _)) = events.get(index) else {
            break;
        };
        let Some(level) = open.iter().position(|&count| count > 0) else {
            continue;
        };
        let severity = [
            DiagnosticSeverity::Error,
            DiagnosticSeverity::Warning,
            DiagnosticSeverity::Information,
            DiagnosticSeverity::Hint,
        ][level];
        match result.last_mut() {
            Some(last) if last.end == at && last.severity == severity => last.end = next,
            _ => result.push(DiagnosticSpan {
                start: at,
                end: next,
                severity,
            }),
        }
    }
    result
}

/// The most severe diagnostic style for `bytes` of `line`, if any span
/// intersects them.
pub fn diagnostic_at(
    spans: &[DiagnosticSpan],
    line: usize,
    bytes: Range<usize>,
) -> Option<DiagnosticSeverity> {
    let (start, end) = ((line, bytes.start), (line, bytes.end));
    let first = spans.partition_point(|span| key(span.end) <= start);
    spans[first..]
        .iter()
        .take_while(|span| key(span.start) < end)
        .map(|span| span.severity)
        .min()
}

fn same_document(left: &LspDocument, right: &LspDocument) -> bool {
    left.uri == right.uri
        && left.snapshot.version() == right.snapshot.version()
        && left.snapshot.shares_text(&right.snapshot)
}
