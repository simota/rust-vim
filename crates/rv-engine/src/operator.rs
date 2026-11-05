use crate::{Editor, Operator, Register, RegisterKind, RegisterName};
use rv_core::{Edit, MarkPolicy, Pos, Transaction};

impl Editor {
    pub(super) fn operate_lines(
        &mut self,
        op: Operator,
        count: u32,
        register: Option<RegisterName>,
    ) {
        if count > 1
            && self.windows[self.active_window].cursor.line == self.buffer().line_count() - 1
        {
            return;
        }
        if !self.writable_register(register) {
            return;
        }
        if op != Operator::Yank && self.buffer().len_bytes() == 0 {
            if op == Operator::Change {
                self.enter_insert('i');
            }
            return;
        }
        let pos = self.windows[self.active_window].cursor;
        let first = pos.line;
        let end = first
            .saturating_add(count as usize)
            .min(self.buffer().line_count());
        let mut text = String::new();
        for line in first..end {
            for chunk in self
                .buffer()
                .line_content(line)
                .expect("selected line")
                .chunks()
            {
                text.push_str(chunk);
            }
            text.push('\n');
        }
        self.registers.record(
            op,
            register,
            Register {
                text,
                kind: RegisterKind::Linewise,
            },
        );
        if op == Operator::Yank {
            return;
        }
        let start = self
            .buffer()
            .pos_to_byte(Pos {
                line: first,
                byte: 0,
            })
            .expect("line start");
        let next = if end < self.buffer().line_count() {
            self.buffer()
                .pos_to_byte(Pos { line: end, byte: 0 })
                .expect("next line")
        } else {
            self.buffer().len_bytes()
        };
        let (range, text, policy, after) = if op == Operator::Change {
            (
                start..next,
                if end < self.buffer().line_count() {
                    "\n"
                } else {
                    ""
                },
                MarkPolicy::Linewise {
                    at: first + 1,
                    deleted: end - first - 1,
                    inserted: 0,
                },
                Pos {
                    line: first,
                    byte: 0,
                },
            )
        } else {
            let deleting_tail = end == self.buffer().line_count();
            let start = if deleting_tail && first > 0 {
                start - 1
            } else {
                start
            };
            let remaining = self.buffer().line_count() - (end - first);
            let line = first.min(remaining.saturating_sub(1));
            let byte = if remaining == 0 {
                0
            } else {
                let source = if deleting_tail { first - 1 } else { end };
                let content = self.buffer().line_content(source).expect("remaining line");
                content
                    .char_indices()
                    .find(|(_, c)| !matches!(c, ' ' | '\t'))
                    .map_or_else(
                        || content.previous_boundary(content.len_bytes()).unwrap_or(0),
                        |(byte, _)| byte,
                    )
            };

            (
                start..next,
                "",
                MarkPolicy::Linewise {
                    at: first,
                    deleted: end - first,
                    inserted: 0,
                },
                Pos { line, byte },
            )
        };
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].apply(Transaction {
            edits: vec![Edit {
                range,
                text: text.into(),
            }],
            mark_policy: policy,
            cursor_before: pos,
            cursor_after: after,
        });
        self.set_cursor(after);
        if op == Operator::Change {
            self.enter_insert('i');
        }
    }
}
