use crate::{Editor, Operator, Register, RegisterKind, RegisterName};
use rv_core::{Edit, Pos, Transaction};

impl Editor {
    pub(super) fn delete_char(&mut self, count: u32, register: Option<RegisterName>) {
        if !self.writable_register(register) {
            return;
        }
        let pos = self.windows[self.active_window].cursor;
        let line = self.buffer().line_content(pos.line).expect("cursor line");
        let deleted: String = line
            .graphemes_from(pos.byte)
            .into_iter()
            .flatten()
            .take(count as usize)
            .map(|(_, g)| g)
            .collect();
        if deleted.is_empty() {
            if !self.buffer().is_empty_buffer() {
                self.with_context_marks(|buffer| buffer.save_undo_lines(pos.line, 1, pos));
            }
            return;
        }
        let start = self.buffer().pos_to_byte(pos).expect("cursor boundary");
        let byte = if pos.byte + deleted.len() < line.len_bytes() {
            pos.byte
        } else {
            line.previous_boundary(pos.byte).unwrap_or(0)
        };
        let after = Pos {
            line: pos.line,
            byte,
        };
        let deleted = self.buffer().byte_text(start..start + deleted.len());
        let id = self.windows[self.active_window].buffer;
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save: rv_core::UndoSave::Save,
                mark_policy: rv_core::MarkPolicy::Text,
                edits: vec![Edit {
                    range: start..start + deleted.len(),
                    text: "".into(),
                }],
                cursor_before: pos,
                cursor_after: after,
            })
        });
        self.buffers[id].set_operation_marks(pos, pos);
        self.buffers[id].set_change_mark(pos);
        self.set_cursor(after);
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

impl Editor {
    pub(super) fn replace_char(&mut self, replacement: char, count: u32) {
        let pos = self.windows[self.active_window].cursor;
        let line = self.buffer().line_content(pos.line).unwrap();
        let mut end = pos.byte;
        for _ in 0..count {
            let Some(next) = line.next_boundary(end) else {
                self.cancel_change();
                return;
            };
            end = next;
        }
        let newline = matches!(replacement, '\r' | '\n');
        let text = if newline {
            "\n".to_owned()
        } else {
            replacement.to_string().repeat(count as usize)
        };
        let after = if newline {
            Pos {
                line: pos.line + 1,
                byte: 0,
            }
        } else {
            Pos {
                byte: pos.byte + text.len() - replacement.len_utf8(),
                ..pos
            }
        };
        let start = self.buffer().pos_to_byte(pos).unwrap();
        let id = self.windows[self.active_window].buffer;
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save: rv_core::UndoSave::Save,
                edits: vec![Edit {
                    range: start..start + end - pos.byte,
                    text: text.into(),
                }],
                mark_policy: rv_core::MarkPolicy::Text,
                cursor_before: pos,
                cursor_after: after,
            })
        });
        self.buffers[id].set_operation_marks(pos, after);
        self.buffers[id].set_change_mark(if newline { pos } else { after });
        self.last_insert = Some(vec![if newline {
            crate::Key::Enter
        } else {
            crate::Key::Char(replacement)
        }]);
        if newline {
            self.buffers[id].set_mark('^', after);
        }
        self.set_cursor(after);
    }
}
