use crate::{Editor, RegisterKind, RegisterName};
use rv_core::{Edit, MarkPolicy, Pos, Transaction};
#[derive(Clone)]
pub(super) struct PutPlan {
    pub start: usize,
    pub text: rv_core::ByteText,
    pub policy: MarkPolicy,
    pub before: Pos,
    pub after: Pos,
}
impl Editor {
    pub(super) fn reject_unmodifiable_put(&mut self) -> bool {
        if self.ensure_modifiable().is_ok() {
            return false;
        }
        let pos = self.windows[self.active_window].cursor;
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(pos, pos);
        self.reject_unmodifiable();
        self.cancel_change();
        true
    }
    pub(super) fn interrupt_readonly_put(
        &mut self,
        before: bool,
        count: u32,
        register: Option<RegisterName>,
    ) {
        let name = register.unwrap_or_else(|| RegisterName::new('"').unwrap());
        let empty =
            self.buffer().line_count() == 1 && self.buffer().line_content(0).unwrap().is_empty();
        let stop = if name.as_char() == '_' {
            true
        } else if let Some(value) = self.register(name) {
            value.kind != RegisterKind::Linewise || empty
        } else {
            false
        };
        if stop {
            let pos = self.windows[self.active_window].cursor;
            self.with_context_marks(|buffer| buffer.save_undo_lines(pos.line + 1, 0, pos));
        } else {
            self.put(before, count, register);
        }
    }
    pub(super) fn put(&mut self, before: bool, count: u32, register: Option<RegisterName>) {
        if self.reject_unmodifiable_put() {
            return;
        }
        let name = register.unwrap_or_else(|| RegisterName::new('"').unwrap());
        if name.as_char() == '.' {
            self.put_last_insert(before, count);
            return;
        }
        let old_line_count = self.buffer().line_count();
        let pos = self.windows[self.active_window].cursor;
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(pos, pos);
        if let Some(request) = self.readonly_warning_request() {
            self.suspend_readonly(
                request,
                crate::readonly_warning::ReadonlyIntent::Put {
                    before,
                    count,
                    register,
                },
                false,
            );
            return;
        }
        self.with_context_marks(|buffer| buffer.save_undo_lines(pos.line + 1, 0, pos));
        let value = if name.as_char() == '_' {
            Some(crate::Register {
                text: "".into(),
                kind: RegisterKind::Charwise,
            })
        } else {
            self.register_for_buffer(name)
                .map(std::borrow::Cow::into_owned)
        };
        let Some(mut value) = value else {
            if self.normal_ex_silence() != crate::ExSilence::MessagesAndErrors {
                self.flush_generated_input();
                self.report_text_cursor_message(format!(
                    "E353: Nothing in register {}",
                    name.as_char()
                ));
            }
            return;
        };
        if ":/%#".contains(name.as_char()) {
            value.text = value.text.replace('\n', "\0");
        }
        let pos = self.windows[self.active_window].cursor;
        let line = self.buffer().line_content(pos.line).expect("cursor line");
        let (start, text, policy, after) = match value.kind {
            RegisterKind::Linewise => {
                let target = pos.line + usize::from(!before);
                let lines =
                    value.text.as_str().bytes().filter(|&b| b == b'\n').count() * count as usize;
                let repeated = value.text.repeat(count as usize);
                let (start, text) = if target < self.buffer().line_count() {
                    (
                        self.buffer()
                            .pos_to_byte(Pos {
                                line: target,
                                byte: 0,
                            })
                            .unwrap(),
                        repeated,
                    )
                } else {
                    let mut text = rv_core::ByteText::from("\n");
                    text.push_text(
                        &repeated
                            .strip_suffix('\n')
                            .expect("linewise trailing newline"),
                    );
                    (self.buffer().len_bytes(), text)
                };
                let first = value.text.split('\n').next().unwrap();
                let byte = first
                    .as_str()
                    .char_indices()
                    .find(|(_, c)| !matches!(c, ' ' | '\t'))
                    .map_or_else(|| line_end(&first), |(byte, _)| byte);
                (
                    start,
                    text,
                    MarkPolicy::Linewise {
                        at: target,
                        deleted: 0,
                        inserted: lines,
                    },
                    Pos { line: target, byte },
                )
            }
            RegisterKind::Charwise => {
                if value.text.is_empty() {
                    let changed = if before {
                        pos
                    } else {
                        Pos {
                            byte: line.editing_next_boundary(pos.byte).unwrap_or(pos.byte),
                            ..pos
                        }
                    };
                    let at = self.buffer().pos_to_byte(pos).unwrap();
                    self.with_context_marks(|buffer| {
                        buffer.apply(Transaction {
                            undo_save: rv_core::UndoSave::Save,
                            edits: vec![Edit {
                                range: at..at,
                                text: "".into(),
                            }],
                            mark_policy: MarkPolicy::Text,
                            cursor_before: pos,
                            cursor_after: pos,
                        })
                    });
                    self.buffers[id].set_change_mark(changed);
                    return;
                }
                let byte = if before
                    || line
                        .raw_utf8_at(pos.byte)
                        .is_some_and(|(value, _)| value == 0)
                {
                    pos.byte
                } else {
                    line.editing_next_boundary(pos.byte).unwrap_or(pos.byte)
                };
                let text = value.text.repeat(count as usize);
                let insertion = Pos { byte, ..pos };
                let Some(start) = self.buffer().pos_to_byte(insertion) else {
                    self.put_partial_charwise(insertion, pos, text);
                    self.finish_put(old_line_count, pos.line + 1 < old_line_count);
                    return;
                };
                let after = if text.starts_with('\n') {
                    Pos {
                        byte: line.editing_previous_boundary(byte).unwrap_or(0),
                        ..pos
                    }
                } else if text.contains('\n') {
                    Pos { byte, ..pos }
                } else {
                    let byte = byte + last_native_byte(&text);
                    Pos { byte, ..pos }
                };
                (start, text, MarkPolicy::Text, after)
            }
            RegisterKind::Blockwise { width } => {
                self.put_block(before, count, value, width);
                self.finish_put(old_line_count, false);
                return;
            }
        };
        let plan = PutPlan {
            start,
            text,
            policy,
            before: pos,
            after,
        };
        if self.defer_startup_put(&plan) {
            return;
        }
        let undo_save =
            if matches!(policy, MarkPolicy::Linewise { .. }) && self.buffer().is_empty_buffer() {
                self.with_context_marks(|buffer| buffer.save_undo_lines(0, 1, pos));
                rv_core::UndoSave::Continue
            } else {
                rv_core::UndoSave::Save
            };
        self.apply_put_plan(plan, start, undo_save);
    }

    pub(super) fn apply_put_plan(
        &mut self,
        plan: PutPlan,
        end: usize,
        undo_save: rv_core::UndoSave,
    ) {
        let PutPlan {
            start,
            text,
            policy,
            before: pos,
            mut after,
        } = plan;
        let id = self.windows[self.active_window].buffer;
        let old_line_count = self.buffer().line_count();
        let inserted_len = text.len();
        let single_line_charwise = matches!(policy, MarkPolicy::Text) && !text.contains('\n');
        let operation_start = match policy {
            MarkPolicy::Linewise { at, .. } => Pos { line: at, byte: 0 },
            _ => self.buffer().byte_to_pos(start).unwrap(),
        };
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save,
                edits: vec![Edit {
                    range: start..end,
                    text,
                }],
                mark_policy: policy,
                cursor_before: pos,
                cursor_after: after,
            })
        });
        let operation_end = if single_line_charwise {
            let (mark, cursor) = self.single_line_put_end(after);
            after = cursor;
            mark
        } else {
            match policy {
                MarkPolicy::Linewise { at, inserted, .. } => {
                    let row = at + inserted - 1;
                    let byte = self
                        .buffer()
                        .line_content(row)
                        .unwrap()
                        .char_indices()
                        .last()
                        .map_or(0, |(byte, _)| byte);
                    Pos { line: row, byte }
                }
                _ => {
                    let mut end = self.buffer().byte_to_pos(start + inserted_len).unwrap();
                    if end.byte > 0 {
                        end.byte = self
                            .buffer()
                            .line_content(end.line)
                            .unwrap()
                            .char_indices()
                            .take_while(|(byte, _)| *byte < end.byte)
                            .last()
                            .map_or(0, |(byte, _)| byte);
                    }
                    end
                }
            }
        };
        self.buffers[id].set_operation_marks(operation_start, operation_end);
        self.buffers[id].set_change_mark(operation_start);
        let line = self
            .buffer()
            .line_content(after.line)
            .expect("put cursor line");
        if after.byte >= line.len_bytes() {
            after.byte = line
                .editing_previous_boundary(line.len_bytes())
                .unwrap_or(0);
        }
        self.set_cursor(after);
        let has_following_line = match policy {
            MarkPolicy::Linewise { at, .. } => at < old_line_count,
            _ => pos.line + 1 < old_line_count,
        };
        self.finish_put(old_line_count, has_following_line);
    }

    fn finish_put(&mut self, old_line_count: usize, has_following_line: bool) {
        self.clear_readonly_after_line_change(old_line_count);
        let inserted = self.buffer().line_count().saturating_sub(old_line_count);
        if inserted > 0 && has_following_line {
            self.clear_completed_command_line_echo();
        }
        if self.global.is_none()
            && self.normal_ex_silence() == crate::ExSilence::Inherit
            && self.message.is_none()
            && let Some(message) = self.line_delta_report(inserted as isize)
        {
            self.report_text_cursor_message(message);
        }
    }

    fn put_partial_charwise(&mut self, insertion: Pos, before: Pos, text: rv_core::ByteText) {
        let first = self.buffer().native_position(insertion).unwrap();
        let inserted = rv_core::Buffer::with_empty_buffer(text.clone(), false);
        let after = if text.starts_with('\n') {
            let line = self.buffer().line_content(insertion.line).unwrap();
            let byte = line.editing_previous_boundary(insertion.byte).unwrap_or(0);
            self.buffer()
                .native_position(Pos { byte, ..insertion })
                .unwrap()
        } else if text.contains('\n') {
            first
        } else {
            rv_core::NativePos {
                line: first.line,
                column: first.column
                    + inserted
                        .native_byte_column(Pos {
                            line: 0,
                            byte: text.len(),
                        })
                        .unwrap()
                    - 1,
            }
        };
        let single_line = !text.contains('\n');
        let last_line = inserted.line_count() - 1;
        let content = inserted.line_content(last_line).unwrap();
        let byte = content.char_indices().last().map_or(0, |(byte, _)| byte);
        let last = rv_core::NativePos {
            line: first.line + last_line,
            column: usize::from(last_line == 0) * first.column
                + inserted
                    .native_byte_column(Pos {
                        line: last_line,
                        byte,
                    })
                    .unwrap(),
        };
        let prepared = self
            .buffer()
            .prepare_native_edit(first..first, text, after)
            .unwrap();
        let after = prepared.cursor_after;
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save: rv_core::UndoSave::Save,
                edits: vec![prepared.edit],
                mark_policy: prepared.mark_policy,
                cursor_before: before,
                cursor_after: after,
            })
        });
        let start = self.buffer().native_mark_position(first);
        let last = self.buffer().native_mark_position(last);
        let (last, after) = if single_line {
            self.single_line_put_end(after)
        } else {
            (last, after)
        };
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(start, last);
        self.buffers[id].set_change_mark(start);
        self.set_cursor(after);
    }
    fn single_line_put_end(&self, pos: Pos) -> (Pos, Pos) {
        let line = self.buffer().line_content(pos.line).unwrap();
        // Vim computes mb_head_off in the final line, then adjusts a NUL cursor.
        let mark = Pos {
            byte: line.native_head(pos.byte).unwrap(),
            ..pos
        };
        let mut cursor = mark;
        if mark.byte > 0
            && line
                .native_character(mark.byte)
                .is_some_and(|(value, _)| value == 0)
        {
            cursor.byte = line.native_previous_byte(mark.byte).unwrap_or(0);
        }
        (mark, cursor)
    }
}
fn line_end(text: &rv_core::ByteText) -> usize {
    use unicode_segmentation::UnicodeSegmentation;
    if text.has_raw_bytes() {
        let buffer = rv_core::Buffer::with_empty_buffer(text.clone(), false);
        let line = buffer.line_content(0).unwrap();
        return line
            .editing_previous_boundary(line.len_bytes())
            .unwrap_or(0);
    }
    text.as_str()
        .grapheme_indices(true)
        .next_back()
        .map_or(0, |(byte, _)| byte)
}

fn last_native_byte(text: &rv_core::ByteText) -> usize {
    if !text.has_raw_bytes() {
        return text.len() - 1;
    }
    let buffer = rv_core::Buffer::with_empty_buffer(text.clone(), false);
    let length = buffer
        .native_byte_column(Pos {
            line: 0,
            byte: text.len(),
        })
        .unwrap();
    buffer
        .native_storage_position(rv_core::NativePos {
            line: 0,
            column: length - 1,
        })
        .unwrap()
        .byte
}
