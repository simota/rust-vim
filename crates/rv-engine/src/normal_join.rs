use crate::{Command, Editor, OptionValue};
use rv_core::{ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};

impl Editor {
    pub(super) fn join_normal(&mut self, spaces: bool, requested: Option<u32>) {
        let before = self.windows[self.active_window].cursor;
        let remaining = self.buffer().line_count() - before.line;
        let requested_lines = requested.unwrap_or(2).max(2) as usize;
        if requested_lines > remaining && requested_lines <= 2 {
            self.cancel_change();
            return;
        }
        let count = requested_lines.min(remaining);
        if self.reject_unmodifiable() {
            self.cancel_change();
            return;
        }
        self.set_join_redo_count(u32::try_from(count).expect("bounded join count"));
        if let Some(request) = self.readonly_warning_request() {
            self.suspend_readonly(
                request,
                crate::readonly_warning::ReadonlyIntent::Normal(Command::Join {
                    spaces,
                    count: requested,
                }),
                false,
            );
            return;
        }
        let old_line_count = self.buffer().line_count();
        self.with_context_marks(|buffer| buffer.save_undo_lines(before.line, count, before));
        let first_column = self.buffer().line_content(before.line).unwrap().len_bytes();
        let mut last_column = first_column;
        let mut previous = self
            .buffer()
            .line_content(before.line)
            .unwrap()
            .chars()
            .collect::<String>();
        let joinspaces = self.option("joinspaces") == Some(&OptionValue::Bool(true));
        for _ in 1..count {
            let first = self
                .buffer()
                .pos_to_byte(Pos {
                    line: before.line,
                    byte: 0,
                })
                .unwrap();
            last_column = self.buffer().line_content(before.line).unwrap().len_bytes();
            let following = self
                .buffer()
                .line_content(before.line + 1)
                .unwrap()
                .chars()
                .collect::<String>();
            let indent = if spaces {
                following
                    .bytes()
                    .take_while(|byte| matches!(byte, b' ' | b'\t'))
                    .count()
            } else {
                0
            };
            let part = &following[indent..];
            let mut padding = 0;
            if spaces && !part.is_empty() && !part.starts_with(')') && last_column > 0 {
                let mut chars = previous.chars().rev();
                let last = chars.next();
                if last != Some('\t') {
                    let sentence = if last == Some(' ') {
                        chars.next()
                    } else {
                        last
                    };
                    padding = usize::from(last != Some(' '));
                    if joinspaces && sentence.is_some_and(|c| matches!(c, '.' | '?' | '!')) {
                        padding += 1;
                    }
                }
            }
            previous = part.to_owned();
            let at = first + last_column;
            self.with_context_marks(|buffer| {
                buffer.apply(Transaction {
                    edits: vec![Edit {
                        range: at..at + 1 + indent,
                        text: ByteText::from(" ".repeat(padding)),
                    }],
                    mark_policy: MarkPolicy::Join,
                    undo_save: UndoSave::Continue,
                    cursor_before: before,
                    cursor_after: Pos {
                        line: before.line,
                        byte: last_column,
                    },
                })
            });
        }
        if count == 1 {
            let at = self.buffer().pos_to_byte(before).unwrap();
            self.with_context_marks(|buffer| {
                buffer.apply(Transaction {
                    edits: vec![Edit {
                        range: at..at,
                        text: ByteText::from(""),
                    }],
                    mark_policy: MarkPolicy::Text,
                    undo_save: UndoSave::Continue,
                    cursor_before: before,
                    cursor_after: before,
                })
            });
            // do_join() leaves the cursor at the start of the last joined
            // line, which for a single line is column 0.
            last_column = 0;
        }
        let end_column = self.buffer().line_content(before.line).unwrap().len_bytes();
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(
            Pos {
                line: before.line,
                byte: first_column,
            },
            Pos {
                line: before.line,
                byte: end_column,
            },
        );
        self.buffers[id].set_change_mark(if count == 1 {
            Pos {
                line: before.line,
                byte: end_column,
            }
        } else {
            Pos {
                line: before.line + 1,
                byte: 0,
            }
        });
        let content = self.buffer().line_content(before.line).unwrap();
        if last_column == end_column && end_column > 0 {
            last_column = content.editing_previous_boundary(last_column).unwrap_or(0);
        }
        self.set_cursor(Pos {
            line: before.line,
            byte: last_column,
        });
        if before.line + count < old_line_count {
            self.clear_readonly_after_line_change(old_line_count);
        }
    }
}
