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
        self.buffers[id].apply(Transaction {
            mark_policy: rv_core::MarkPolicy::Text,
            edits: vec![Edit {
                range: start..start + deleted.len(),
                text: "".into(),
            }],
            cursor_before: pos,
            cursor_after: after,
        });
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
