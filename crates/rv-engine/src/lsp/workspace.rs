use crate::{
    BufferFile, BufferId, Editor, Effect, ExSilence, Mode, OptionValue, RequestId, WindowId,
};
use rv_core::{
    Buffer, Edit, EditCoordinates, IoError, Loaded, LspCodeAction, LspDocumentEdits,
    LspEditFollowup, LspPoint, LspRequest, LspWorkspaceEdit, MarkPolicy, Pos, Snapshot,
    Transaction, UndoSave, decode_lsp_column, file_path_from_uri,
};
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::PathBuf;

pub(super) struct Pending {
    request: u64,
    window: WindowId,
    origin: BufferId,
    uri: String,
    documents: HashMap<BufferId, Snapshot>,
    silence: ExSilence,
    utf16: bool,
    targets: Vec<Target>,
    followup: LspEditFollowup,
}

pub(super) struct Menu {
    ticket: u64,
    window: WindowId,
    buffer: BufferId,
    uri: String,
    snapshot: Snapshot,
    documents: HashMap<BufferId, Snapshot>,
    silence: ExSilence,
    choices: Option<Vec<LspCodeAction>>,
}

struct Target {
    path: PathBuf,
    change: LspDocumentEdits,
    text: TargetText,
}

enum TargetText {
    Open(BufferId),
    Read(RequestId, Option<Loaded>),
}

enum Destination {
    Open(BufferId),
    Read(PathBuf, Loaded),
}

struct Prepared {
    destination: Destination,
    edits: Vec<Edit>,
    coordinates: Vec<EditCoordinates>,
}

impl Editor {
    pub fn request_lsp_rename(
        &mut self,
        name: &str,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("E471: Argument required".into());
        }
        if name.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
            return Err("LSP: 新しい名前には空白や制御文字を使用できません".into());
        }
        self.ensure_modifiable()?;
        let (mut effects, document, request, position) = self.lsp_position_request()?;
        effects.extend(self.start_lsp_workspace_edit(request, document.uri.clone(), silence));
        effects.push(Effect::Lsp(LspRequest::Rename {
            request,
            document,
            position,
            new_name: name.into(),
        }));
        Ok(effects)
    }

    fn start_lsp_workspace_edit(
        &mut self,
        request: u64,
        uri: String,
        silence: ExSilence,
    ) -> Vec<Effect> {
        let effects = self.cancel_workspace_edit();
        self.lsp.workspace = Some(Pending {
            request,
            window: self.active_window,
            origin: self.windows[self.active_window].buffer,
            uri,
            documents: self.workspace_snapshots(),
            silence,
            utf16: false,
            targets: Vec::new(),
            followup: LspEditFollowup::None,
        });
        effects
    }

    pub(super) fn cancel_workspace_edit(&mut self) -> Vec<Effect> {
        self.lsp.workspace.take().map_or_else(Vec::new, |pending| {
            let mut effects = answer(pending.followup, Some("workspace edit cancelled".into()));
            effects.push(Effect::Lsp(LspRequest::CancelWorkspaceEdit {
                request: pending.request,
            }));
            effects
        })
    }

    fn workspace_snapshots(&self) -> HashMap<BufferId, Snapshot> {
        self.lsp
            .documents
            .iter()
            .map(|(&id, document)| (id, document.snapshot.clone()))
            .collect()
    }

    pub fn request_lsp_code_actions(
        &mut self,
        lines: Option<Range<usize>>,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        let (mut effects, document, request, position) = self.lsp_position_request()?;
        let lines = lines.unwrap_or(position.line..position.line + 1);
        if lines.is_empty() || lines.end > document.snapshot.line_count() {
            return Err("E16: Invalid range".into());
        }
        let last = lines.end - 1;
        let end = document
            .snapshot
            .line_byte_range(last)
            .expect("selected line")
            .len();
        let range = Pos {
            line: lines.start,
            byte: 0,
        }..Pos {
            line: last,
            byte: end,
        };
        self.lsp.code_actions = Some(Menu {
            ticket: request,
            window: self.active_window,
            buffer: self.windows[self.active_window].buffer,
            uri: document.uri.clone(),
            snapshot: document.snapshot.clone(),
            documents: self.workspace_snapshots(),
            silence,
            choices: None,
        });
        effects.push(Effect::Lsp(LspRequest::CodeActions {
            document,
            request,
            range,
        }));
        Ok(effects)
    }

    pub(super) fn receive_code_actions(
        &mut self,
        request: u64,
        result: Result<Vec<LspCodeAction>, String>,
    ) {
        let Some(mut menu) = self.lsp.code_actions.take_if(|menu| menu.ticket == request) else {
            return;
        };
        if !menu.is_current(self)
            || self.mode != Mode::Normal
            || self.command_line.is_some()
            || self.command_is_pending()
        {
            return;
        }
        match result {
            Err(error) => self.workspace_message(menu.silence, &error),
            Ok(choices) if choices.is_empty() => {
                if menu.silence == ExSilence::Inherit {
                    self.report_text_cursor_message("LSP: コードアクションがありません".into());
                }
            }
            Ok(choices) => {
                if menu.silence == ExSilence::Inherit {
                    let mut lines: Vec<_> = choices
                        .iter()
                        .enumerate()
                        .map(|(index, action)| {
                            let marker = if action.preferred { "* " } else { "" };
                            let kind = action
                                .kind
                                .as_ref()
                                .map_or_else(String::new, |kind| format!("[{kind}] "));
                            let disabled = action
                                .disabled
                                .as_ref()
                                .map_or_else(String::new, |reason| format!(" ({reason})"));
                            let label =
                                format!("{}  {marker}{kind}{}{disabled}", index + 1, action.title);
                            crate::format_native_message(label.as_bytes(), false)
                        })
                        .collect();
                    lines.push("LSP: :lspaction {番号} で適用".to_owned().into());
                    self.show_message_lines_output(lines);
                }
                menu.choices = Some(choices);
                self.lsp.code_actions = Some(menu);
            }
        }
    }

    pub fn select_lsp_code_action(
        &mut self,
        index: usize,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        let menu = self
            .lsp
            .code_actions
            .as_ref()
            .filter(|menu| menu.is_current(self))
            .ok_or("LSP: :lspactions でコードアクションを取得してください")?;
        let choice = menu
            .choices
            .as_ref()
            .ok_or("LSP: コードアクションの取得中です")?
            .get(index)
            .ok_or("LSP: コードアクションの番号が範囲外です")?;
        if let Some(reason) = &choice.disabled {
            let reason = crate::format_native_message(reason.as_bytes(), false);
            return Err(format!("LSP: {}", reason.display()));
        }
        let list = menu.ticket;
        let uri = menu.uri.clone();
        let documents = menu.documents.clone();
        let request = self.next_lsp_request();
        let mut effects = self.start_lsp_workspace_edit(request, uri, silence);
        self.lsp
            .workspace
            .as_mut()
            .expect("workspace edit started")
            .documents = documents;
        effects.push(Effect::Lsp(LspRequest::SelectCodeAction {
            request,
            list,
            index,
        }));
        Ok(effects)
    }

    pub(super) fn finish_code_action(
        &mut self,
        request: u64,
        error: Option<String>,
    ) -> Vec<Effect> {
        let Some(pending) = self
            .lsp
            .workspace
            .take_if(|pending| pending.request == request)
        else {
            return Vec::new();
        };
        if pending.is_current(self) {
            if let Some(error) = error {
                self.workspace_message(pending.silence, &error);
            } else if pending.silence == ExSilence::Inherit {
                self.report_text_cursor_message("LSP: コードアクションを実行しました".into());
            }
        }
        answer(
            pending.followup,
            Some("code action command has finished".into()),
        )
    }

    pub(super) fn receive_workspace_edit(
        &mut self,
        request: u64,
        result: Result<LspWorkspaceEdit, String>,
        followup: LspEditFollowup,
    ) -> Vec<Effect> {
        let Some(mut pending) = self
            .lsp
            .workspace
            .take_if(|pending| pending.request == request)
        else {
            return answer(
                followup,
                Some("workspace edit has no current request".into()),
            );
        };
        if !pending.is_current(self) {
            return answer(
                followup,
                Some("workspace edit no longer matches the editor".into()),
            );
        }
        pending.followup = followup;
        let result = result.and_then(|edit| self.plan_workspace_edit(&mut pending, edit));
        match result {
            Err(error) => self.workspace_edit_error(&pending, &error),
            Ok(effects) if effects.is_empty() => self.apply_workspace_edit(pending),
            Ok(effects) => {
                self.lsp.workspace = Some(pending);
                effects
            }
        }
    }

    fn plan_workspace_edit(
        &mut self,
        pending: &mut Pending,
        edit: LspWorkspaceEdit,
    ) -> Result<Vec<Effect>, String> {
        let mut effects = Vec::new();
        let mut paths = HashSet::new();
        let mut buffers = HashSet::new();
        pending.utf16 = edit.utf16;
        for change in edit.documents {
            if change.edits.is_empty() {
                continue;
            }
            let path = file_path_from_uri(&change.uri).ok_or("ファイル以外の編集先です")?;
            let path = crate::quickfix::normalize(&path);
            if !paths.insert(path.clone()) {
                return Err(format!("編集先が重複しています ({})", path.display()));
            }
            let text = if let Some(id) = self
                .find_named_buffer(&path)
                .filter(|&id| self.workspace_buffer_loaded(id))
            {
                if !buffers.insert(id) {
                    return Err(format!("編集先が重複しています ({})", path.display()));
                }
                TargetText::Open(id)
            } else {
                if change.version.is_some() {
                    return Err(format!(
                        "編集先のバージョンを確認できません ({})",
                        path.display()
                    ));
                }
                let request = RequestId(self.next_lsp_request());
                effects.push(self.file_read_effect(request, path.clone()));
                TargetText::Read(request, None)
            };
            pending.targets.push(Target { path, change, text });
        }
        Ok(effects)
    }

    fn workspace_buffer_loaded(&self, buffer: BufferId) -> bool {
        self.files.contains_key(&buffer)
            || self.windows.values().any(|window| window.buffer == buffer)
    }

    pub(crate) fn is_lsp_workspace_load(&self, request: RequestId) -> bool {
        self.lsp.workspace.as_ref().is_some_and(|pending| {
            pending.targets.iter().any(
                |target| matches!(target.text, TargetText::Read(ticket, None) if ticket == request),
            )
        })
    }

    pub(crate) fn finish_lsp_workspace_load(
        &mut self,
        request: RequestId,
        result: Result<Loaded, IoError>,
        diagnostic: Option<String>,
    ) -> Vec<Effect> {
        let mut pending = self.lsp.workspace.take().expect("workspace edit load");
        if !pending.is_current(self) {
            return answer(
                pending.followup,
                Some("workspace edit no longer matches the editor".into()),
            );
        }
        let target = pending
            .targets
            .iter_mut()
            .find(
                |target| matches!(target.text, TargetText::Read(ticket, None) if ticket == request),
            )
            .expect("matching workspace target");
        let result = match (diagnostic, result) {
            (Some(message), _) | (None, Err(IoError(message))) => Err(message),
            (None, Ok(loaded)) if loaded.meta.is_none() => {
                Err("編集先のファイルが存在しません".into())
            }
            (None, Ok(loaded)) if loaded.recovery.is_some() => {
                Err("編集する前にファイルのリカバリーを確認してください".into())
            }
            (None, Ok(loaded)) => Ok(loaded),
        };
        match result {
            Ok(loaded) => target.text = TargetText::Read(request, Some(loaded)),
            Err(error) => {
                let error = format!("{} ({})", error, target.path.display());
                return self.workspace_edit_error(&pending, &error);
            }
        }
        if pending
            .targets
            .iter()
            .any(|target| matches!(target.text, TargetText::Read(_, None)))
        {
            self.lsp.workspace = Some(pending);
            Vec::new()
        } else {
            self.apply_workspace_edit(pending)
        }
    }

    fn apply_workspace_edit(&mut self, mut pending: Pending) -> Vec<Effect> {
        let targets = std::mem::take(&mut pending.targets);
        if self.fileignorecase()
            && let Some(target) = targets.iter().enumerate().find_map(|(index, target)| {
                targets[..index]
                    .iter()
                    .any(|other| crate::filename_matches_ignore_case(&other.path, &target.path))
                    .then_some(target)
            })
        {
            let error = format!("編集先が重複しています ({})", target.path.display());
            return self.workspace_edit_error(&pending, &error);
        }
        let plans = targets
            .into_iter()
            .map(|target| self.prepare_workspace_target(&pending, target))
            .collect::<Result<Vec<_>, _>>();
        let plans = match plans {
            Ok(plans) => plans,
            Err(error) => return self.workspace_edit_error(&pending, &error),
        };
        let mut count = 0;
        for plan in plans.into_iter().flatten() {
            self.apply_workspace_target(plan);
            count += 1;
        }
        if pending.silence == ExSilence::Inherit && pending.followup == LspEditFollowup::None {
            self.report_text_cursor_message(if count == 0 {
                "LSP: 変更はありません".into()
            } else {
                format!("LSP: {count} 件のバッファを変更しました")
            });
        }
        let mut effects = self.refresh_lsp();
        let followup = std::mem::take(&mut pending.followup);
        match followup {
            LspEditFollowup::None => {}
            LspEditFollowup::ExecuteCodeAction => {
                effects.push(Effect::Lsp(LspRequest::ExecuteCodeAction {
                    request: pending.request,
                }));
            }
            LspEditFollowup::Answer { .. } => effects.extend(answer(followup, None)),
        }
        if followup != LspEditFollowup::None {
            pending.documents = self.workspace_snapshots();
            self.lsp.workspace = Some(pending);
        }
        effects
    }

    fn prepare_workspace_target(
        &self,
        pending: &Pending,
        target: Target,
    ) -> Result<Option<Prepared>, String> {
        let invalid = |error: &str| format!("{error} ({})", target.path.display());
        let current = self.find_named_buffer(&target.path);
        let read_buffer;
        let buffer = match &target.text {
            TargetText::Open(id) => {
                let id = *id;
                if current != Some(id) || !self.workspace_buffer_loaded(id) {
                    return Err(invalid("編集先のバッファが変わりました"));
                }
                let buffer = &self.buffers[id];
                if !pending.matches_snapshot(id, buffer)
                    || target
                        .change
                        .version
                        .is_some_and(|version| version != buffer.version())
                {
                    return Err(invalid("編集中にバッファが変更されました"));
                }
                self.ensure_workspace_modifiable(current).map_err(invalid)?;
                buffer
            }
            TargetText::Read(_, Some(loaded)) => {
                if current.is_some_and(|id| self.workspace_buffer_loaded(id)) {
                    return Err(invalid("編集中にファイルが開かれました"));
                }
                self.ensure_workspace_modifiable(current).map_err(invalid)?;
                if loaded.readonly {
                    return Err(invalid("読み取り専用のファイルです"));
                }
                read_buffer =
                    Buffer::with_empty_buffer(loaded.text.clone(), loaded.is_empty_file());
                &read_buffer
            }
            TargetText::Read(_, None) => unreachable!("pending workspace load"),
        };
        if buffer.snapshot().has_raw_bytes() {
            return Err(invalid("編集先にデコードできなかったバイトがあります"));
        }
        let mut edits = target
            .change
            .edits
            .into_iter()
            .map(|edit| {
                let start = workspace_byte(buffer, edit.range.start, pending.utf16)?;
                let end = workspace_byte(buffer, edit.range.end, pending.utf16)?;
                (start <= end).then(|| Edit {
                    range: start..end,
                    text: edit.text.replace("\r\n", "\n").into(),
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| invalid("編集範囲が無効です"))?;
        edits.sort_by_key(|edit| edit.range.start);
        if edits
            .windows(2)
            .any(|pair| pair[0].range.end > pair[1].range.start)
        {
            return Err(invalid("編集範囲が重複しています"));
        }
        edits.retain(|edit| buffer.byte_text(edit.range.clone()) != edit.text);
        if edits.is_empty() {
            return Ok(None);
        }
        edits.reverse();
        let coordinates = buffer
            .snapshot()
            .edit_coordinates(&edits)
            .ok_or_else(|| invalid("編集範囲が無効です"))?;
        let destination = match target.text {
            TargetText::Open(id) => Destination::Open(id),
            TargetText::Read(_, Some(loaded)) => Destination::Read(target.path, loaded),
            TargetText::Read(_, None) => unreachable!("pending workspace load"),
        };
        Ok(Some(Prepared {
            destination,
            edits,
            coordinates,
        }))
    }

    fn ensure_workspace_modifiable(&self, id: Option<BufferId>) -> Result<(), &'static str> {
        let option = |name| match id {
            Some(id) => self.buffer_options[&id].get(name),
            None => self.global_option(name),
        };
        if matches!(option("modifiable"), Some(OptionValue::Bool(false))) {
            return Err("'modifiable' がオフです");
        }
        if matches!(option("readonly"), Some(OptionValue::Bool(true))) {
            return Err("読み取り専用のバッファです");
        }
        Ok(())
    }

    fn apply_workspace_target(&mut self, plan: Prepared) {
        let id = match plan.destination {
            Destination::Open(id) => id,
            Destination::Read(path, loaded) => self.attach_workspace_file(path, loaded),
        };
        let active = self.windows[self.active_window].buffer == id;
        let cursor_before = if active {
            self.windows[self.active_window].cursor
        } else {
            Pos::default()
        };
        let cursor_after = plan.coordinates.iter().fold(cursor_before, |cursor, edit| {
            if super::key(cursor) < super::key(edit.start) {
                cursor
            } else if super::key(cursor) < super::key(edit.old_end) {
                edit.start
            } else {
                super::completion::move_past_edit(cursor, edit)
            }
        });
        let first = plan.coordinates.last().expect("nonempty changes").start;
        self.with_buffer_context_marks(self.active_window, id, |buffer| {
            buffer.close_undo_group();
            buffer.apply(Transaction {
                edits: plan.edits,
                mark_policy: MarkPolicy::Text,
                undo_save: UndoSave::Save,
                cursor_before,
                cursor_after,
            });
            buffer.set_change_mark(buffer.editing_floor_pos(first));
            buffer.close_undo_group();
        });
        if active {
            self.clear_ex_line_context();
            self.set_cursor(cursor_after);
            self.clamp_normal_cursor();
        }
    }

    fn attach_workspace_file(&mut self, path: PathBuf, loaded: Loaded) -> BufferId {
        let id = self.name_buffer(path.clone());
        let empty = loaded.is_empty_file();
        self.buffers[id] = Buffer::with_empty_buffer(loaded.text, empty);
        crate::visual::initialize_marks(&mut self.buffers[id]);
        self.saved_versions
            .insert(id, self.buffers[id].state_version());
        self.record_read_eol(
            id,
            (!empty && !loaded.options.endofline).then(|| self.buffers[id].line_count()),
        );
        self.files.insert(
            id,
            BufferFile {
                path,
                recovery: None,
                options: loaded.options,
                meta: loaded.meta,
                roundtrip_warning: loaded.roundtrip_warning,
            },
        );
        self.unloaded_file_options.remove(&id);
        self.set_buffer_readonly(id, loaded.readonly);
        self.sync_file_option_values(id);
        self.record_saved_file_options(id);
        self.reset_journal(id);
        self.relist_buffer(id);
        id
    }

    fn workspace_edit_error(&mut self, pending: &Pending, reason: &str) -> Vec<Effect> {
        self.workspace_message(pending.silence, reason);
        answer(pending.followup, Some(reason.into()))
    }

    fn workspace_message(&mut self, silence: ExSilence, reason: &str) {
        if silence != ExSilence::MessagesAndErrors {
            let reason = crate::format_native_message(reason.as_bytes(), false);
            self.report_text_cursor_message(format!("LSP: {}", reason.display()));
        }
    }
}

fn answer(followup: LspEditFollowup, error: Option<String>) -> Vec<Effect> {
    match followup {
        LspEditFollowup::Answer { ticket } => vec![Effect::Lsp(LspRequest::AnswerWorkspaceEdit {
            ticket,
            error,
        })],
        _ => Vec::new(),
    }
}

impl Menu {
    fn is_current(&self, editor: &Editor) -> bool {
        editor.active_window == self.window
            && editor.windows[self.window].buffer == self.buffer
            && editor.buffer().version() == self.snapshot.version()
            && editor.buffer().snapshot().shares_text(&self.snapshot)
            && editor.buffer_uri(self.buffer).as_deref() == Some(self.uri.as_str())
    }
}

impl Pending {
    fn is_current(&self, editor: &Editor) -> bool {
        editor.active_window == self.window
            && editor.windows[self.window].buffer == self.origin
            && self.matches_snapshot(self.origin, editor.buffer())
            && editor.buffer_uri(self.origin).as_deref() == Some(self.uri.as_str())
            && editor.mode == Mode::Normal
            && editor.command_line.is_none()
            && !editor.command_is_pending()
    }

    fn matches_snapshot(&self, id: BufferId, buffer: &Buffer) -> bool {
        self.documents.get(&id).is_some_and(|expected| {
            buffer.version() == expected.version() && buffer.snapshot().shares_text(expected)
        })
    }
}

fn workspace_byte(buffer: &Buffer, position: LspPoint, utf16: bool) -> Option<usize> {
    let line = position.line as usize;
    let range = buffer.snapshot().line_byte_range(line)?;
    let text = buffer.byte_text(range.clone());
    let text = text.as_str();
    let byte = decode_lsp_column(text, position.character, utf16);
    let units = if utf16 {
        text[..byte].encode_utf16().count()
    } else {
        byte
    };
    (units == position.character as usize).then_some(range.start + byte)
}
