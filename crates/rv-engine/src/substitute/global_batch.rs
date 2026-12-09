//! `:global` whose command is one `:s` on the cursor line.
//!
//! `:g/pat/s/a/b/` runs the `:s` once per marked line, each time on the line
//! alone. When nothing a step does can depend on what an earlier step changed,
//! the remaining lines are substituted in one pass whose text, undo history,
//! journal, marks, cursor and report are those of running the steps one by
//! one. Anything else keeps the step-by-step path.

use super::{Replacement, ReplacementPart, SubstituteOptions};
use crate::Editor;
use rv_core::{ByteText, Pos, UndoSave};

impl Editor {
    pub(super) fn global_substitute_batch_allowed(
        &self,
        step: &ByteText,
        lines: &std::ops::Range<usize>,
        regex: &rv_regex::Regex,
        replacement: &Replacement,
        options: &SubstituteOptions,
    ) -> bool {
        let Some(frame) = self.global.as_ref() else {
            return false;
        };
        // The step must be the frame's whole command: a :s run by :normal or
        // another command, or followed by `|`, has a different source.
        self.global_substitute_batching
            && step.to_bytes() == frame.command().to_bytes()
            && lines.len() == 1
            && lines.start == self.windows[self.active_window].cursor.line
            && !options.count_only
            && !options.print
            // Each line is matched by itself: the pattern can neither cross a
            // line break nor read the Visual area, which an edit could move.
            // (`\%V` matches only in Visual mode, which :global does not run
            // in; the check keeps the one pass correct if that changes.)
            && !regex.may_match_newline()
            && !regex.uses_visual_area()
            // `~` takes the previous replacement, which each step changes.
            && !self
                .previous_substitute
                .as_ref()
                .is_some_and(|previous| previous.replacement.to_bytes().contains(&b'~'))
            // A line break in the replacement would renumber the later lines.
            && !replacement.parts.iter().any(|part| match part {
                ReplacementPart::Literal(text) | ReplacementPart::Quoted(text) => {
                    text.to_bytes().contains(&b'\n')
                }
                _ => false,
            })
    }

    /// Substitute the cursor line and every line `:global` has yet to visit.
    pub(super) fn substitute_global_batch(
        &mut self,
        first: usize,
        regex: &rv_regex::Regex,
        replacement: &Replacement,
        options: &SubstituteOptions,
    ) -> Result<(), String> {
        let id = self.windows[self.active_window].buffer;
        let mut rows = vec![first];
        rows.extend(self.buffers[id].take_global_lines());
        let last_selected = *rows.last().expect("cursor line");
        let (plan, error) = match self.plan_substitute(rows, regex, replacement, options) {
            Ok(plan) => (plan, None),
            Err((plan, message)) => (plan, Some(message)),
        };
        // A failing step stops :global on its line, after the earlier ones.
        let failed = error.as_ref().map(|_| plan.visited.unwrap_or(first));
        if let Some(last) = plan.last_line {
            if let Some((text, rows)) = plan.line_texts(None) {
                self.with_context_marks(|buffer| {
                    buffer.apply_line_texts(text, rows, UndoSave::Save)
                });
            } else {
                let replacements = plan
                    .planned()
                    .into_iter()
                    .map(|(line, text)| rv_core::LineReplacement {
                        line,
                        text,
                        cursor_before: Pos { line, byte: 0 },
                        cursor_after: Pos { line, byte: 0 },
                    })
                    .collect();
                self.with_context_marks(|buffer| {
                    buffer.apply_line_replacements(replacements, UndoSave::Save)
                });
            }
            let at = Pos {
                line: last,
                byte: 0,
            };
            self.buffers[id].set_operation_marks(at, at);
            self.global_beginline();
            self.buffers[id].set_change_mark(at);
            // cancel_global() moves to the first non-blank afterwards.
            self.set_cursor(at);
            self.record_global_substitute(plan.matches, plan.lines, None);
        }
        let (cursor, result) = match (failed, error) {
            (Some(line), Some(message)) => (line, Err(message)),
            _ => (last_selected, Ok(())),
        };
        // Each step starts on its line, and the last one leaves the cursor
        // there unless it substituted.
        if plan.last_line != Some(cursor) {
            self.set_cursor(Pos {
                line: cursor,
                byte: 0,
            });
        }
        result
    }
}
