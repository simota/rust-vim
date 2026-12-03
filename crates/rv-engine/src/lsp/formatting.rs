use super::{completion::move_past_edit, key};
use crate::{Editor, Effect, ExSilence, Mode, WindowId};
use rv_core::{Buffer, Edit, LspRequest, LspTextEdit, MarkPolicy, Pos, Transaction, UndoSave};
use std::ops::Range;

pub(super) struct Pending {
    request: u64,
    window: WindowId,
    range: Option<Range<Pos>>,
    check: bool,
    silence: ExSilence,
}

impl Editor {
    pub fn request_lsp_format(
        &mut self,
        lines: Option<Range<usize>>,
        check: bool,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        if !check {
            self.ensure_modifiable()?;
        }
        let snapshot = self.buffer().snapshot();
        if snapshot.has_raw_bytes() {
            return Err("LSP: デコードできなかったバイトを含むバッファは整形できません".into());
        }
        let total = snapshot.line_count();
        let range = match lines {
            None => None,
            Some(lines) if lines.start >= lines.end || lines.end > total => {
                return Err("E16: Invalid range".into());
            }
            Some(lines) if lines == (0..total) => None,
            Some(lines) => {
                let start = Pos {
                    line: lines.start,
                    byte: 0,
                };
                let line = lines.end - 1;
                let byte = snapshot.line_byte_range(line).expect("selected line").len();
                let end = Pos { line, byte };
                Some(start..end)
            }
        };
        let (mut effects, document, request, _) = self.lsp_position_request()?;
        self.lsp.formatting = Some(Pending {
            request,
            window: self.active_window,
            range: range.clone(),
            check,
            silence,
        });
        effects.push(Effect::Lsp(LspRequest::Format {
            document,
            request,
            range,
            tab_size: self.shift_width().try_into().unwrap_or(u32::MAX),
            insert_spaces: self.bool_option("expandtab"),
        }));
        Ok(effects)
    }

    pub(super) fn receive_lsp_format(
        &mut self,
        request: u64,
        uri: &str,
        version: u64,
        result: Result<Vec<LspTextEdit>, String>,
    ) {
        let Some(pending) = self
            .lsp
            .formatting
            .take_if(|pending| pending.request == request)
        else {
            return;
        };
        if self.active_window != pending.window
            || self.mode != Mode::Normal
            || self.command_line.is_some()
            || self.command_is_pending()
            || !self.reply_is_current(uri, version)
        {
            return;
        }
        let result = result
            .map_err(|error| format!("LSP: {error}"))
            .and_then(|edits| self.finish_lsp_format(edits, pending.range, pending.check));
        match result {
            Ok(message) if pending.silence == ExSilence::Inherit => {
                self.report_text_cursor_message(message.into());
            }
            Err(error) if pending.silence != ExSilence::MessagesAndErrors => {
                let message = crate::format_native_message(error.as_bytes(), false);
                self.report_text_cursor_message(message.display().into());
            }
            _ => {}
        }
    }

    fn finish_lsp_format(
        &mut self,
        changes: Vec<LspTextEdit>,
        range: Option<Range<Pos>>,
        check: bool,
    ) -> Result<&'static str, String> {
        let invalid = "LSP: 無効な整形編集を受信しました";
        let buffer = self.buffer();
        let edits = prepare_edits(buffer, changes, range).ok_or(invalid)?;
        if edits.is_empty() {
            return Ok("LSP: 整形済みです");
        }
        if check {
            return Ok("LSP: 整形が必要です");
        }
        self.ensure_modifiable()?;
        let cursor_before = self.windows[self.active_window].cursor;
        let coordinates = buffer.snapshot().edit_coordinates(&edits).ok_or(invalid)?;
        let cursor_after = coordinates.iter().fold(cursor_before, |cursor, edit| {
            if key(cursor) < key(edit.start) {
                cursor
            } else if key(cursor) < key(edit.old_end) {
                if key(cursor) <= key(edit.new_end) {
                    cursor
                } else {
                    edit.new_end
                }
            } else {
                move_past_edit(cursor, edit)
            }
        });
        let first = coordinates.last().expect("nonempty edits").start;
        self.with_context_marks(|buffer| {
            buffer.close_undo_group();
            buffer.apply(Transaction {
                edits,
                mark_policy: MarkPolicy::Text,
                undo_save: UndoSave::Save,
                cursor_before,
                cursor_after,
            });
            buffer.set_change_mark(buffer.editing_floor_pos(first));
            buffer.close_undo_group();
        });
        self.clear_ex_line_context();
        self.set_cursor(cursor_after);
        self.clamp_normal_cursor();
        Ok("LSP: 整形しました")
    }
}

fn prepare_edits(
    buffer: &Buffer,
    changes: Vec<LspTextEdit>,
    range: Option<Range<Pos>>,
) -> Option<Vec<Edit>> {
    let mut edits = changes
        .into_iter()
        .map(|change| {
            if range.as_ref().is_some_and(|scope| {
                key(change.range.start) < key(scope.start) || key(change.range.end) > key(scope.end)
            }) {
                return None;
            }
            let start = buffer.pos_to_byte(change.range.start)?;
            let end = buffer.pos_to_byte(change.range.end)?;
            (start <= end).then(|| Edit {
                range: start..end,
                text: change.text.replace("\r\n", "\n").into(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    edits.sort_by_key(|edit| edit.range.start);
    if edits
        .windows(2)
        .any(|pair| pair[0].range.end > pair[1].range.start)
    {
        return None;
    }
    edits.retain(|edit| !edit.range.is_empty() || !edit.text.is_empty());
    // The physical final line ending belongs to FileOptions, outside the LSP snapshot.
    if let Some(last) = edits
        .last_mut()
        .filter(|edit| edit.range.end == buffer.len_bytes())
        && last.text.ends_with('\n')
    {
        last.text.pop();
    }
    edits.retain(|edit| buffer.byte_text(edit.range.clone()) != edit.text);
    edits.reverse();
    Some(edits)
}
