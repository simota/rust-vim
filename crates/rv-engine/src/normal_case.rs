use crate::{Command, Editor, MotionKind, MotionResult, Operator};
use rv_core::{Edit, MarkPolicy, Pos, Transaction, UndoSave};

impl Editor {
    pub(super) fn case_range(&mut self, op: Operator, result: MotionResult) {
        // do_pending_operator() puts the cursor on oap->start before
        // op_tilde() runs; op_tilde() only moves the start of a linewise
        // range to column 0 for the '[ mark, so the cursor keeps its column.
        let cursor = result.range.start;
        self.case_range_with_cursor(op, result, cursor);
    }

    pub(super) fn case_range_with_cursor(
        &mut self,
        op: Operator,
        result: MotionResult,
        cursor: Pos,
    ) {
        let mut first = result.range.start;
        let mut last = result.range.end;
        // op_tilde() makes an exclusive end inclusive with dec(&oap->end).
        // For an empty region in column 0 that does not stay empty: at the
        // start of the buffer dec() fails and one character is converted, and
        // on a later line the end moves to the end of the previous line, so
        // the rest of the start line is converted. The '] mark keeps the
        // decremented end.
        let mut native_end_override = None;
        if result.kind == MotionKind::Exclusive && first == last && first.byte == 0 {
            let text = self.buffer().line_content(first.line).unwrap();
            if first.line == 0 {
                last.byte = text.editing_next_boundary(0).unwrap_or(0);
                native_end_override = Some(Pos { line: 0, byte: 0 });
            } else {
                last.byte = text.len_bytes();
                let previous = first.line - 1;
                let len = self.buffer().line_content(previous).unwrap().len_bytes();
                native_end_override = Some(Pos {
                    line: previous,
                    byte: self
                        .buffer()
                        .native_byte_column(Pos {
                            line: previous,
                            byte: len,
                        })
                        .unwrap(),
                });
            }
        }
        if result.kind == MotionKind::Linewise {
            first.byte = 0;
            last.byte = self.buffer().line_content(last.line).unwrap().len_bytes();
        } else if result.kind == MotionKind::Inclusive {
            last.byte = self
                .buffer()
                .line_content(last.line)
                .unwrap()
                .editing_next_boundary(last.byte)
                .unwrap_or(last.byte);
        }
        self.set_cursor(cursor);
        if self.reject_unmodifiable() {
            self.cancel_change();
            return;
        }
        if let Some(request) = self.readonly_warning_request() {
            self.suspend_readonly(
                request,
                crate::readonly_warning::ReadonlyIntent::CaseRange { op, result },
                false,
            );
            return;
        }
        self.with_context_marks(|buffer| {
            buffer.save_undo_lines(first.line, last.line - first.line + 1, cursor)
        });
        let mut mark_end = last;
        // An exclusive end in column 0 ends on the previous line; a linewise
        // range ends on its last line even when that line is empty.
        if result.kind != MotionKind::Linewise && mark_end.byte == 0 && mark_end.line > first.line {
            mark_end.line -= 1;
            mark_end.byte = self
                .buffer()
                .line_content(mark_end.line)
                .unwrap()
                .len_bytes();
        }
        let native_end = if result.kind == MotionKind::Exclusive {
            mark_end.byte = self
                .buffer()
                .line_content(mark_end.line)
                .unwrap()
                .editing_previous_boundary(mark_end.byte)
                .unwrap_or(0);
            self.buffer().native_byte_column(mark_end).unwrap()
        } else {
            self.buffer()
                .native_byte_column(mark_end)
                .unwrap()
                .saturating_sub(1)
        };
        let mut changed = false;
        for row in first.line..=last.line {
            let start = self
                .buffer()
                .pos_to_byte(Pos { line: row, byte: 0 })
                .unwrap();
            let len = self.buffer().line_content(row).unwrap().len_bytes();
            let begin = if row == first.line { first.byte } else { 0 };
            let end = if row == last.line { last.byte } else { len };
            let old = self.buffer().byte_text(start..start + len);
            let converted = crate::substitute::operator_case_text(&old.slice(begin..end), op);
            let mut text = old.slice(0..begin);
            text.push_text(&converted);
            text.push_text(&old.slice(end..len));
            if text != old {
                changed = true;
                self.with_context_marks(|buffer| {
                    buffer.apply(Transaction {
                        edits: vec![Edit {
                            range: start..start + len,
                            text,
                        }],
                        mark_policy: MarkPolicy::Substitute,
                        undo_save: UndoSave::Continue,
                        cursor_before: cursor,
                        cursor_after: cursor,
                    })
                });
            }
        }
        let native_first = self.buffer().native_byte_column(first).unwrap();
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_native_operation_marks(
            Pos {
                line: first.line,
                byte: native_first,
            },
            native_end_override.unwrap_or(Pos {
                line: mark_end.line,
                byte: native_end,
            }),
        );
        if changed {
            self.buffers[id].set_change_mark(first);
        }
        self.set_cursor(cursor);
    }

    pub(super) fn swap_case_chars(&mut self, count: u32) {
        let before = self.windows[self.active_window].cursor;
        let line = self.buffer().line_content(before.line).unwrap();
        if line.is_empty() {
            self.cancel_change();
            return;
        }
        let mut end = before.byte;
        for _ in 0..count {
            let Some(next) = line.editing_next_boundary(end) else {
                break;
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
                crate::readonly_warning::ReadonlyIntent::Normal(Command::SwapCase {
                    count: Some(count),
                }),
                false,
            );
            return;
        }
        self.with_context_marks(|buffer| buffer.save_undo_lines(before.line, 1, before));
        let start = self
            .buffer()
            .pos_to_byte(Pos {
                line: before.line,
                byte: 0,
            })
            .unwrap();
        let len = self.buffer().line_content(before.line).unwrap().len_bytes();
        let old = self.buffer().byte_text(start..start + len);
        let converted =
            crate::substitute::operator_case_text(&old.slice(before.byte..end), Operator::SwapCase);
        let after_column = before.byte + converted.len();
        let mut text = old.slice(0..before.byte);
        text.push_text(&converted);
        text.push_text(&old.slice(end..len));
        let changed = text != old;
        if changed {
            self.with_context_marks(|buffer| {
                buffer.apply(Transaction {
                    edits: vec![Edit {
                        range: start..start + len,
                        text,
                    }],
                    mark_policy: MarkPolicy::Substitute,
                    undo_save: UndoSave::Continue,
                    cursor_before: before,
                    cursor_after: before,
                })
            });
        }
        let line = self.buffer().line_content(before.line).unwrap();
        let after = Pos {
            line: before.line,
            byte: if after_column >= line.len_bytes() {
                line.editing_previous_boundary(line.len_bytes())
                    .unwrap_or(0)
            } else {
                after_column
            },
        };
        if changed {
            let id = self.windows[self.active_window].buffer;
            let first = self.buffer().native_byte_column(before).unwrap();
            let last = self
                .buffer()
                .native_byte_column(after)
                .unwrap()
                .saturating_sub(1);
            self.buffers[id].set_native_operation_marks(
                Pos {
                    line: before.line,
                    byte: first,
                },
                Pos {
                    line: before.line,
                    byte: last,
                },
            );
            self.buffers[id].set_change_mark(before);
        }
        self.set_cursor(after);
    }
}
