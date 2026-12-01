use crate::{Editor, Operator, Register, RegisterKind, RegisterName};
use rv_core::{Pos, Transaction};

impl Editor {
    pub(super) fn delete_char(&mut self, count: u32, register: Option<RegisterName>) {
        self.delete_char_with_register(count, register, true);
    }

    pub(super) fn resume_delete_char(&mut self, count: u32, register: Option<RegisterName>) {
        self.delete_char_with_register(count, register, false);
    }

    fn delete_char_with_register(
        &mut self,
        count: u32,
        register: Option<RegisterName>,
        record: bool,
    ) {
        self.last_motion_kind = crate::MotionKind::Exclusive;
        if !self.writable_register(register) {
            return;
        }
        if !self.buffer().is_empty_buffer() && self.reject_unmodifiable() {
            self.cancel_change();
            return;
        }
        let pos = self.windows[self.active_window].cursor;
        let line = self.buffer().line_content(pos.line).expect("cursor line");
        let mut end = pos.byte;
        for _ in 0..count {
            let Some(next) = line.editing_next_boundary(end) else {
                break;
            };
            end = next;
        }
        if end == pos.byte {
            if !self.buffer().is_empty_buffer() {
                if record && let Some(request) = self.readonly_warning_request() {
                    self.suspend_readonly(
                        request,
                        crate::readonly_warning::ReadonlyIntent::Delete { count, register },
                        false,
                    );
                    return;
                }
                self.with_context_marks(|buffer| buffer.save_undo_lines(pos.line, 1, pos));
            }
            return;
        }
        let first = self.buffer().native_position(pos).unwrap();
        let last = self
            .buffer()
            .native_position(Pos { byte: end, ..pos })
            .unwrap();
        let deleted = self.buffer().native_byte_text(first..last).unwrap();
        let at_end = end == line.len_bytes();
        // check_cursor_col() lets the cursor stay past the end of the line
        // while a command typed after Insert Ctrl-O runs (restart_edit).
        let byte = if !at_end || self.ctrl_o_restart.is_some() {
            pos.byte
        } else {
            line.editing_previous_boundary(pos.byte).unwrap_or(0)
        };
        if at_end {
            self.last_motion_kind = crate::MotionKind::Inclusive;
        }
        if record && let Some(request) = self.readonly_warning_request() {
            self.registers.record(
                Operator::Delete,
                register,
                Register {
                    text: deleted,
                    kind: RegisterKind::Charwise,
                },
            );
            let start = self.buffer().native_mark_position(first);
            let end = self.buffer().native_mark_position(last);
            let id = self.windows[self.active_window].buffer;
            if register.is_none_or(|name| name.as_char() != '_') {
                self.buffers[id].set_operation_marks(start, end);
            }
            self.suspend_readonly(
                request,
                crate::readonly_warning::ReadonlyIntent::Delete { count, register },
                false,
            );
            return;
        }
        let after = self.buffer().native_position(Pos { byte, ..pos }).unwrap();
        let prepared = self
            .buffer()
            .prepare_native_edit(first..last, "".into(), after)
            .unwrap();
        let after = prepared.cursor_after;
        let id = self.windows[self.active_window].buffer;
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save: rv_core::UndoSave::Save,
                mark_policy: prepared.mark_policy,
                edits: vec![prepared.edit],
                cursor_before: pos,
                cursor_after: after,
            })
        });
        let mark = self.buffer().native_mark_position(first);
        self.buffers[id].set_operation_marks(mark, mark);
        self.buffers[id].set_change_mark(mark);
        self.set_cursor(after);
        if record {
            self.registers.record(
                Operator::Delete,
                register,
                Register {
                    text: deleted,
                    kind: RegisterKind::Charwise,
                },
            );
        }
    }
}

impl Editor {
    pub(super) fn replace_char(&mut self, replacement: rv_core::NativeCodepoint, count: u32) {
        let pos = self.windows[self.active_window].cursor;
        let line = self.buffer().line_content(pos.line).unwrap();
        let mut end = pos.byte;
        for _ in 0..count {
            let Some(next) = line.editing_next_boundary(end) else {
                self.cancel_change();
                return;
            };
            end = next;
        }
        if self.reject_unmodifiable() {
            self.cancel_change();
            return;
        }
        if let Some(request) = self.readonly_warning_request() {
            self.suspend_readonly(
                request,
                crate::readonly_warning::ReadonlyIntent::Normal(crate::Command::Replace {
                    replacement,
                    count: Some(count),
                }),
                false,
            );
            return;
        }
        let newline = matches!(replacement.value(), 10 | 13);
        let unit = rv_core::ByteText::from(replacement);
        let text = if newline {
            "\n".into()
        } else {
            unit.repeat(count as usize)
        };
        let first = self.buffer().native_position(pos).unwrap();
        let last = self
            .buffer()
            .native_position(Pos { byte: end, ..pos })
            .unwrap();
        let after = if newline {
            rv_core::NativePos {
                line: pos.line + 1,
                column: 0,
            }
        } else {
            rv_core::NativePos {
                line: pos.line,
                column: first.column + text.native_offset(text.len())
                    - unit.native_offset(unit.len()),
            }
        };
        let prepared = self
            .buffer()
            .prepare_native_edit(first..last, text, after)
            .unwrap();
        let after = prepared.cursor_after;
        let id = self.windows[self.active_window].buffer;
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save: rv_core::UndoSave::Save,
                edits: vec![prepared.edit],
                mark_policy: prepared.mark_policy,
                cursor_before: pos,
                cursor_after: after,
            })
        });
        let start = self.buffer().native_mark_position(first);
        self.buffers[id].set_operation_marks(start, after);
        self.buffers[id].set_change_mark(if newline { start } else { after });
        self.last_insert = Some(vec![if newline {
            crate::Key::Enter
        } else {
            crate::Key::from_native(replacement)
        }]);
        if newline {
            self.buffers[id].set_mark('^', after);
        }
        self.set_cursor(after);
    }
}
