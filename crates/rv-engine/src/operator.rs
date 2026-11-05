use crate::{Editor, Operator, Register, RegisterKind, RegisterName};
use rv_core::{Edit, MarkPolicy, Pos, Transaction};

impl Editor {
    pub(super) fn operate_motion(
        &mut self,
        op: Operator,
        motion: crate::Motion,
        count: Option<u32>,
        register: Option<RegisterName>,
    ) {
        let pos = self.windows[self.active_window].cursor;
        let Some(mut result) =
            crate::resolve_operator_motion(self.buffer(), pos, motion, count, op)
        else {
            self.cancel_change();
            if motion == crate::Motion::WordBack {
                self.execute_motion(motion, count);
            }
            return;
        };
        if result.kind == crate::MotionKind::Linewise
            && matches!(motion, crate::Motion::Up | crate::Motion::Down)
        {
            let (next, _) = crate::motion::destination(
                self.buffer(),
                pos,
                if motion == crate::Motion::Up {
                    'k'
                } else {
                    'j'
                },
                self.windows[self.active_window].desired_column,
                count.unwrap_or(1),
            )
            .expect("resolved vertical motion");
            result.range.start = if (pos.line, pos.byte) <= (next.line, next.byte) {
                pos
            } else {
                next
            };
        }
        let backward = op == Operator::Yank
            && result.kind == crate::MotionKind::Linewise
            && (result.range.start.line, result.range.start.byte) < (pos.line, pos.byte);
        self.operate_range(op, result, register);
        if backward {
            self.execute_motion(motion, count);
        }
    }
    pub(super) fn operate_object(
        &mut self,
        op: Operator,
        object: crate::TextObject,
        count: u32,
        register: Option<RegisterName>,
    ) {
        let pos = self.windows[self.active_window].cursor;
        match crate::text_object::select(self.buffer(), pos, object, count, op) {
            Ok(result) => {
                let start = result.range.start;
                let linewise = result.kind == crate::MotionKind::Linewise;
                self.operate_range(op, result, register);
                if op == Operator::Yank && linewise {
                    self.set_cursor(start);
                }
            }
            Err(pos) => {
                self.cancel_change();
                let mut pos = self.buffer().floor_pos(pos);
                let line = self.buffer().line_content(pos.line).unwrap();
                if pos.byte == line.len_bytes() && pos.byte > 0 {
                    pos.byte = line.previous_boundary(pos.byte).unwrap();
                }
                self.set_cursor(pos);
            }
        }
    }
    fn operate_range(
        &mut self,
        op: Operator,
        result: crate::MotionResult,
        register: Option<RegisterName>,
    ) {
        if result.kind == crate::MotionKind::Linewise {
            self.operate_line_range(
                op,
                result.range.start.line,
                result.range.end.line + 1,
                register,
                result.range.start,
            );
            return;
        }
        let start = result.range.start;
        let empty_region = result.kind == crate::MotionKind::Exclusive && start == result.range.end;
        if (op == Operator::Yank || !empty_region) && !self.writable_register(register) {
            self.set_cursor(start);
            if op == Operator::Change {
                self.enter_insert('i');
            }
            return;
        }
        let mut end = result.range.end;
        if result.kind == crate::MotionKind::Inclusive {
            end.byte = self
                .buffer()
                .line_content(end.line)
                .unwrap()
                .next_boundary(end.byte)
                .unwrap_or(end.byte);
        }
        let text = selected_text(self.buffer(), start, end);
        let empty = text.is_empty();
        if op == Operator::Yank
            || !empty
            || (op == Operator::Change
                && result.kind == crate::MotionKind::Inclusive
                && self.buffer().len_bytes() > 0)
        {
            self.registers.record(
                op,
                register,
                Register {
                    text,
                    kind: RegisterKind::Charwise,
                },
            );
        }
        if op == Operator::Yank {
            self.set_cursor(start);
            return;
        }
        if empty {
            self.set_cursor(start);
            if op == Operator::Change {
                self.enter_insert('i');
            }
            return;
        }
        let first = self.buffer().pos_to_byte(start).unwrap();
        let last = self.buffer().pos_to_byte(end).unwrap();
        let mut after = start;
        if op == Operator::Delete
            && end.byte == self.buffer().line_content(end.line).unwrap().len_bytes()
            && start.byte > 0
        {
            after.byte = self
                .buffer()
                .line_content(start.line)
                .unwrap()
                .previous_boundary(start.byte)
                .unwrap_or(0);
        }
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].apply(Transaction {
            edits: vec![Edit {
                range: first..last,
                text: "".into(),
            }],
            mark_policy: MarkPolicy::Text,
            cursor_before: start,
            cursor_after: after,
        });
        self.set_cursor(after);
        if op == Operator::Change {
            self.enter_insert('i');
        }
    }
    pub(super) fn operate_lines(
        &mut self,
        op: Operator,
        count: u32,
        register: Option<RegisterName>,
    ) {
        if count > 1
            && self.windows[self.active_window].cursor.line == self.buffer().line_count() - 1
        {
            self.cancel_change();
            return;
        }
        let first = self.windows[self.active_window].cursor.line;
        let end = first
            .saturating_add(count as usize)
            .min(self.buffer().line_count());
        let line = self
            .buffer()
            .line_content(end - 1)
            .expect("line operator end");
        let byte = if op == Operator::Delete {
            0
        } else {
            line.char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or_else(
                    || line.previous_boundary(line.len_bytes()).unwrap_or(0),
                    |(byte, _)| byte,
                )
        };
        let destination = Pos {
            line: end - 1,
            byte,
        };
        let original = self.windows[self.active_window].cursor;
        let undo_start = if (original.line, original.byte) <= (destination.line, destination.byte) {
            original
        } else {
            destination
        };
        self.operate_line_range(op, first, end, register, undo_start);
    }
    fn operate_line_range(
        &mut self,
        op: Operator,
        first: usize,
        end: usize,
        register: Option<RegisterName>,
        undo_start: Pos,
    ) {
        if !self.writable_register(register) {
            if op != Operator::Yank {
                self.set_cursor(undo_start);
            }
            if op == Operator::Change {
                self.enter_insert('i');
            }
            return;
        }
        if op != Operator::Yank && self.buffer().len_bytes() == 0 {
            if op == Operator::Change {
                self.enter_insert('i');
            }
            return;
        }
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
            cursor_before: if op == Operator::Change && end - first > 1 {
                Pos {
                    line: first + 1,
                    byte: undo_start.byte,
                }
            } else {
                undo_start
            },
            cursor_after: after,
        });
        self.set_cursor(after);
        if op == Operator::Change {
            self.enter_insert('i');
        }
    }
}

fn selected_text(buffer: &rv_core::Buffer, start: Pos, end: Pos) -> String {
    let mut text = String::new();
    for row in start.line..=end.line {
        let line = buffer.line_content(row).expect("selected line");
        let first = if row == start.line { start.byte } else { 0 };
        let last = if row == end.line {
            end.byte
        } else {
            line.len_bytes()
        };
        let mut offset = 0;
        for chunk in line.chunks() {
            let low = first.saturating_sub(offset).min(chunk.len());
            let high = last.saturating_sub(offset).min(chunk.len());
            if low < high {
                text.push_str(&chunk[low..high]);
            }
            offset += chunk.len();
            if offset >= last {
                break;
            }
        }
        if row < end.line {
            text.push('\n');
        }
    }
    text
}
