use super::key;
use crate::{BufferId, Editor, Effect, InsertCompletionMenu, Key, Mode, WindowId};
use rv_core::{
    Buffer, ByteText, Edit, EditCoordinates, LspCompletionItem, LspRequest, MarkPolicy, Pos,
    Snapshot, Transaction, UndoSave,
};
use std::{cmp::Reverse, ops::Range};

pub(super) enum State {
    Prefix,
    Waiting { request: u64, origin: Origin },
    Empty(Origin),
    Menu(Menu),
}

pub(super) struct Origin {
    window: WindowId,
    buffer: BufferId,
    position: Pos,
    snapshot: Snapshot,
}

impl Origin {
    fn is_current(&self, editor: &Editor) -> bool {
        editor.mode == Mode::Insert
            && editor.active_window == self.window
            && editor.windows[self.window].buffer == self.buffer
            && editor.windows[self.window].cursor == self.position
            && editor.buffer().version() == self.snapshot.version()
            && editor.buffer().snapshot().shares_text(&self.snapshot)
    }
}

pub(super) struct Menu {
    origin: Origin,
    labels: Vec<String>,
    candidates: Vec<Candidate>,
    selected: usize,
}

struct Candidate {
    range: Range<Pos>,
    edits: Vec<Edit>,
    primary: usize,
}

fn is_prefix_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || crate::is_composing(c)
}

impl Editor {
    pub(crate) fn clear_lsp_completion(&mut self) {
        self.lsp.completion = None;
    }

    pub(crate) fn lsp_completion_menu(&self) -> Option<InsertCompletionMenu<'_>> {
        let Some(State::Menu(menu)) = &self.lsp.completion else {
            return None;
        };
        menu.origin.is_current(self).then(|| InsertCompletionMenu {
            items: &menu.labels,
            selected: Some(menu.selected),
            start: menu.candidates[menu.selected].range.start,
        })
    }

    pub(crate) fn insert_lsp_key(&mut self, input: Key) -> Option<Vec<Effect>> {
        if !self.lsp.enabled
            || self.insert_literal.is_some()
            || self.insert_register_pending
            || self.replace_stack.is_some()
        {
            return None;
        }
        let key = match input.merge_character_modifier().unwrap_or(input) {
            Key::Control(c) if c.is_ascii_control() => Key::Char(c),
            key => key,
        };
        if key == Key::Char('\x18') {
            self.terminal_insert_run = 0;
            self.insert_completion = None;
            self.lsp.completion = Some(State::Prefix);
            return Some(Vec::new());
        }
        let state = self.lsp.completion.take()?;
        let origin = match &state {
            State::Prefix => {
                return (key == Key::Char('\x0f')).then(|| self.request_lsp_completion());
            }
            State::Waiting { origin, .. } | State::Empty(origin) => origin,
            State::Menu(menu) => &menu.origin,
        };
        if !origin.is_current(self) {
            return None;
        }
        if key == Key::Char('\x05') {
            return Some(Vec::new());
        }
        let edits_prefix = match key {
            Key::Backspace | Key::Char('\x08') => true,
            Key::Char(c) => is_prefix_char(c),
            Key::Native(c) => c.as_char().is_some_and(is_prefix_char),
            _ => false,
        };
        if edits_prefix {
            self.insert_key(input);
            let window = &self.windows[self.active_window];
            if self.mode == Mode::Insert
                && self.active_window == origin.window
                && window.buffer == origin.buffer
                && window.cursor.line == origin.position.line
            {
                if self.buffer().version() != origin.snapshot.version() {
                    return Some(self.request_lsp_completion());
                }
                if window.cursor == origin.position {
                    self.lsp.completion = Some(state);
                }
            }
            return Some(Vec::new());
        }
        let State::Menu(mut menu) = state else {
            return None;
        };
        match key {
            Key::Down | Key::Char('\x0e') => {
                menu.selected = (menu.selected + 1) % menu.candidates.len();
            }
            Key::Up | Key::Char('\x10') => {
                menu.selected = menu
                    .selected
                    .checked_sub(1)
                    .unwrap_or(menu.candidates.len() - 1);
            }
            Key::Enter | Key::Char('\r' | '\x19') => {
                let candidate = menu.candidates.swap_remove(menu.selected);
                self.apply_lsp_completion(menu.origin, candidate);
                return Some(Vec::new());
            }
            _ => return None,
        }
        self.lsp.completion = Some(State::Menu(menu));
        Some(Vec::new())
    }

    fn request_lsp_completion(&mut self) -> Vec<Effect> {
        let (mut effects, document, request, position) = match self.lsp_position_request() {
            Ok(request) => request,
            Err(error) => {
                self.report_text_cursor_message(error);
                return Vec::new();
            }
        };
        let origin = Origin {
            window: self.active_window,
            buffer: self.windows[self.active_window].buffer,
            position,
            snapshot: document.snapshot.clone(),
        };
        self.lsp.completion = Some(State::Waiting { request, origin });
        effects.push(Effect::Lsp(LspRequest::Completion {
            document,
            request,
            position,
        }));
        effects
    }

    pub(super) fn receive_lsp_completion(
        &mut self,
        request: u64,
        uri: &str,
        version: u64,
        result: Result<Vec<LspCompletionItem>, String>,
    ) {
        if !matches!(&self.lsp.completion, Some(State::Waiting { request: pending, origin })
            if *pending == request && origin.snapshot.version() == version && origin.is_current(self))
            || !self.reply_is_current(uri, version)
        {
            return;
        }
        let Some(State::Waiting { origin, .. }) = self.lsp.completion.take() else {
            unreachable!();
        };
        let items = match result {
            Ok(items) => items,
            Err(error) => {
                let message = crate::format_native_message(error.as_bytes(), false);
                self.report_text_cursor_message(format!("LSP: {}", message.display()));
                return;
            }
        };
        let pos = origin.position;
        let line = self.line_string(pos.line);
        let Some(before) = line.get(..pos.byte) else {
            return;
        };
        let prefix = before.trim_end_matches(is_prefix_char);
        let fallback = Pos {
            byte: prefix.len(),
            ..pos
        }..pos;
        let (labels, candidates): (Vec<_>, Vec<_>) = items
            .into_iter()
            .filter_map(|item| {
                let (label, candidate) = Candidate::prepare(self.buffer(), pos, &fallback, item)?;
                let label = crate::format_native_message(label.as_bytes(), false);
                Some((label.display().to_owned(), candidate))
            })
            .unzip();
        if candidates.is_empty() {
            self.report_text_cursor_message("LSP: 補完候補がありません".into());
            self.lsp.completion = Some(State::Empty(origin));
        } else {
            self.lsp.completion = Some(State::Menu(Menu {
                origin,
                labels,
                candidates,
                selected: 0,
            }));
        }
    }

    fn apply_lsp_completion(&mut self, origin: Origin, candidate: Candidate) {
        if self.reject_unmodifiable() {
            return;
        }
        let Candidate {
            range,
            edits,
            primary,
        } = candidate;
        let pos = origin.position;
        let coordinates = origin
            .snapshot
            .edit_coordinates(&edits)
            .expect("completion edits");
        let mut start = coordinates[primary].start;
        let mut after = coordinates[primary].new_end;
        for edit in &coordinates[primary + 1..] {
            start = move_past_edit(start, edit);
            after = move_past_edit(after, edit);
        }
        if edits
            .iter()
            .all(|edit| self.buffer().byte_text(edit.range.clone()) == edit.text)
        {
            self.set_cursor(after);
            return;
        }
        let native = self
            .buffer()
            .native_position(pos)
            .expect("completion cursor");
        self.restart_insert_after_arrow(native);
        let insert_start = self.buffer().native_storage_position(self.insert_start);
        let insert_start = coordinates
            .iter()
            .fold(insert_start.unwrap_or(pos), |pos, edit| {
                if key(pos) <= key(edit.start) {
                    pos
                } else if key(pos) <= key(edit.old_end) {
                    edit.start
                } else {
                    move_past_edit(pos, edit)
                }
            });
        self.record_lsp_completion(pos, range, &edits[primary].text);
        let undo_save = if self.insert_undo_saved {
            UndoSave::Continue
        } else {
            UndoSave::Save
        };
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                edits,
                mark_policy: MarkPolicy::Text,
                undo_save,
                cursor_before: pos,
                cursor_after: after,
            });
            buffer.set_change_mark(start);
        });
        self.insert_undo_saved = true;
        self.insert_start = self
            .buffer()
            .native_position(insert_start)
            .expect("completion insert start");
        self.did_ai = false;
        self.generated_insert_run = false;
        self.terminal_insert_run = 0;
        self.set_cursor(after);
    }

    fn record_lsp_completion(&mut self, pos: Pos, range: Range<Pos>, text: &ByteText) {
        let line = self
            .buffer()
            .line_content(pos.line)
            .expect("completion line");
        let typed = self.buffer().byte_text(
            self.buffer()
                .pos_to_byte(range.start)
                .expect("completion start")
                ..self.buffer().pos_to_byte(pos).expect("completion cursor"),
        );
        let keep_prefix = text.as_str().starts_with(typed.as_str()) && !typed.has_raw_bytes();
        let count = |start, end| {
            line.graphemes_from(line.floor_boundary(start))
                .expect("rounded completion boundary")
                .take_while(|(byte, _)| *byte < end)
                .filter(|(byte, _)| *byte >= start)
                .count()
        };
        let backspaces = if keep_prefix {
            0
        } else {
            count(range.start.byte, pos.byte)
        };
        let deletes = count(pos.byte, range.end.byte);
        if let Some(record) = self.insert_recording.as_mut() {
            record.extend(std::iter::repeat_n(Key::Backspace, backspaces));
            record.extend(std::iter::repeat_n(
                Key::from_terminal_code(*b"kD", 0),
                deletes,
            ));
            let start = if keep_prefix { typed.len() } else { 0 };
            crate::insert::record_insert_text(
                record,
                &text.slice(start..text.len()),
                Key::Native('\n'.into()),
            );
        }
    }
}

impl Candidate {
    fn prepare(
        buffer: &Buffer,
        pos: Pos,
        fallback: &Range<Pos>,
        item: LspCompletionItem,
    ) -> Option<(String, Self)> {
        let range = item.range.unwrap_or_else(|| fallback.clone());
        if range.start.line != pos.line
            || range.end.line != pos.line
            || !(range.start.byte..=range.end.byte).contains(&pos.byte)
        {
            return None;
        }
        let edit = |range: &Range<Pos>, text: String| -> Option<Edit> {
            let start = buffer.pos_to_byte(range.start)?;
            let end = buffer.pos_to_byte(range.end)?;
            (start <= end).then(|| Edit {
                range: start..end,
                text: text.replace("\r\n", "\n").into(),
            })
        };
        let main = edit(&range, item.text)?;
        let mut edits = item
            .additional_edits
            .into_iter()
            .map(|extra| edit(&extra.range, extra.text))
            .collect::<Option<Vec<_>>>()?;
        let primary_start = main.range.start;
        edits.push(main);
        edits.sort_unstable_by_key(|edit| Reverse(edit.range.start));
        if edits.windows(2).any(|pair| {
            let (right, left) = (&pair[0].range, &pair[1].range);
            left.end > right.start || left.start == right.start
        }) {
            return None;
        }
        let primary = edits
            .iter()
            .position(|edit| edit.range.start == primary_start)
            .expect("completion edit");
        Some((
            item.label,
            Self {
                range,
                edits,
                primary,
            },
        ))
    }
}

pub(super) fn move_past_edit(pos: Pos, edit: &EditCoordinates) -> Pos {
    if key(pos) < key(edit.old_end) {
        return edit.start;
    }
    Pos {
        line: edit.new_end.line + (pos.line - edit.old_end.line),
        byte: if pos.line == edit.old_end.line {
            edit.new_end.byte + (pos.byte - edit.old_end.byte)
        } else {
            pos.byte
        },
    }
}
