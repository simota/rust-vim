//! `:global` whose command is a bare `:d` on the cursor line.
//!
//! `:g/pat/d` deletes each marked line by itself, one step at a time. A step
//! reads nothing that an earlier step changed except the line numbers, so the
//! remaining lines are deleted in one pass whose text, undo history, journal,
//! marks, registers, cursor and messages are those of running the steps one by
//! one. Anything else keeps the step-by-step path.

use crate::Editor;
use rv_core::{LineDeletion, Pos, UndoSave};

impl Editor {
    pub(super) fn global_delete_batch_allowed(
        &self,
        lines: &std::ops::Range<usize>,
        register: Option<crate::RegisterName>,
    ) -> bool {
        let Some(frame) = self.global.as_ref() else {
            return false;
        };
        let window = &self.windows[self.active_window];
        let id = window.buffer;
        // The step must be the frame's whole command: `:d` with a register,
        // a count, a range or a following command reads or does more.
        let command = frame.command().to_bytes();
        self.global_delete_batching
            && !command.is_empty()
            && b"delete".starts_with(&command)
            && register.is_none()
            && lines.len() == 1
            && lines.start == window.cursor.line
            && window.ex_line_context.is_none()
            && self.pending_readonly.is_none()
            && !self.buffers[id].is_empty_buffer()
            && self.ensure_modifiable().is_ok()
            // The first step would warn about 'readonly'; later ones see the
            // buffer modified and do not.
            && (!self.readonly() || self.is_modified() || self.readonly_warned.contains(&id))
    }

    /// Delete the cursor line and every line `:global` has yet to visit.
    pub(super) fn delete_global_batch(&mut self, first: usize, silence: crate::ExSilence) {
        let id = self.windows[self.active_window].buffer;
        let mut originals = vec![first];
        originals.extend(self.buffers[id].take_global_lines());
        let buffer = &self.buffers[id];
        let total = buffer.line_count();
        let first_non_blank = |line: usize| {
            let text = buffer.line_content(line).expect("marked line");
            let byte = text
                .char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or_else(
                    || {
                        text.editing_previous_boundary(text.len_bytes())
                            .unwrap_or(0)
                    },
                    |(byte, _)| byte,
                );
            buffer.editing_floor_pos(Pos { line, byte }).byte
        };
        // The first non-blank of the line the cursor lands on after a delete.
        let landing = |line: usize| {
            let text = buffer.line_content(line).expect("remaining line");
            text.char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or_else(
                    || text.previous_boundary(text.len_bytes()).unwrap_or(0),
                    |(byte, _)| byte,
                )
        };
        let mut rows = Vec::with_capacity(originals.len());
        for (index, &original) in originals.iter().enumerate() {
            let line = original - index;
            let count = total - index;
            let remaining = count - 1;
            let byte = if remaining == 0 {
                0
            } else if original + 1 < total {
                landing(original + 1)
            } else {
                // The last line: the cursor goes to the nearest kept line
                // before it, which no earlier row deleted.
                let mut source = original - 1;
                let mut row = index;
                while row > 0 && originals[row - 1] == source {
                    source -= 1;
                    row -= 1;
                }
                landing(source)
            };
            rows.push(LineDeletion {
                line,
                cursor_before: Pos {
                    line,
                    byte: first_non_blank(original),
                },
                cursor_after: Pos {
                    line: line.min(remaining.saturating_sub(1)),
                    byte,
                },
            });
        }
        // Each step records its line; only the last nine stay numbered.
        let registers: Vec<_> = originals
            .iter()
            .skip(originals.len().saturating_sub(9))
            .map(|&line| {
                let start = |line| buffer.pos_to_byte(Pos { line, byte: 0 }).expect("line");
                let mut text = if line + 1 < total {
                    buffer.byte_text(start(line)..start(line + 1))
                } else {
                    buffer.byte_text(start(line)..buffer.len_bytes())
                };
                if line + 1 == total {
                    text.push('\n');
                }
                text
            })
            .collect();
        for text in registers {
            self.registers.record(
                crate::Operator::Delete,
                None,
                crate::Register {
                    text,
                    kind: crate::RegisterKind::Linewise,
                },
            );
        }
        let followed = originals.iter().any(|&line| line + 1 < total);
        let last = *rows.last().expect("cursor line");
        self.with_context_marks(|buffer| buffer.delete_lines(rows, UndoSave::Save));
        let at = Pos {
            line: last.line,
            byte: 0,
        };
        self.buffers[id].set_change_mark(at);
        self.set_cursor(last.cursor_after);
        if self.buffer().is_empty_buffer()
            && !self.input_silent
            && silence == crate::ExSilence::Inherit
        {
            self.report_text_cursor_message("--No lines in buffer--".into());
        }
        if followed {
            self.clear_completed_command_line_echo();
        }
        self.buffers[id].set_operation_marks(at, at);
    }
}
