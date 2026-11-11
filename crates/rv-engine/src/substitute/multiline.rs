use super::Replacement;
use crate::{Editor, Motion, SubstituteOptions};
use rv_core::{ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};

impl Editor {
    pub(super) fn substitute_multiline(
        &mut self,
        lines: std::ops::Range<usize>,
        regex: &rv_regex::Regex,
        replacement: &Replacement,
        options: &SubstituteOptions,
    ) -> Result<(), String> {
        let mut scope_end = lines.end as isize;
        let mut row = lines.start;
        let mut resume = None;
        let mut changed = None;
        let mut matches = 0;
        let mut matched_lines = 0;
        let mut last = row;
        let mut got_match = false;
        while (row as isize) < scope_end && row < self.buffer().line_count() {
            let snapshot = self.buffer().snapshot();
            let visual = self.search_visual_range();
            let row_start = self
                .buffer()
                .pos_to_byte(Pos { line: row, byte: 0 })
                .expect("substitute row");
            let row_end = row_start
                + self
                    .buffer()
                    .line_content(row)
                    .expect("substitute row")
                    .len_bytes();
            let mut previous_end = resume.take();
            let mut at = previous_end.unwrap_or(row_start);
            let mut output = Vec::new();
            let mut edit_start = None;
            let mut copied = at;
            let mut advanced_start = false;
            let mut end_row = row;
            let mut virtual_end = false;
            let mut next_row = None;
            let mut exhausted = false;
            let mut counted_line = false;
            loop {
                let Some(found) = regex
                    .find_in_buffer(&snapshot, at, visual.clone())
                    .map_err(|e| e.to_string())?
                else {
                    exhausted = true;
                    break;
                };
                if found.consumed.start > row_end {
                    next_row = self
                        .buffer()
                        .byte_to_pos(found.consumed.start)
                        .map(|p| p.line);
                    break;
                }
                if !got_match {
                    self.set_pcmark();
                    got_match = true;
                }
                // Native may report \zs beyond the virtual final newline.
                // That row is outside the buffer and is never substituted.
                if found.range.start > snapshot.len_bytes() {
                    exhausted = true;
                    break;
                }
                let first = self
                    .buffer()
                    .byte_to_pos(found.range.start.min(snapshot.len_bytes()))
                    .expect("match start");
                if edit_start.is_some() && first.line != row {
                    break;
                }
                if previous_end == Some(found.range.end) && found.range.is_empty() {
                    let pos = self.buffer().byte_to_pos(at).expect("empty match");
                    if let Some(next) = self
                        .buffer()
                        .line_content(pos.line)
                        .expect("match row")
                        .next_boundary(pos.byte)
                    {
                        at += next - pos.byte;
                        continue;
                    }
                    break;
                }
                if options.count_only {
                    matches += 1;
                    if !counted_line {
                        matched_lines += 1;
                        counted_line = true;
                    }
                    // A multiline count leaves the next original row available.
                    if !options.global || found.range.end > row_end {
                        break;
                    }
                    previous_end = Some(found.range.end);
                    at = found.next_start(&snapshot).unwrap_or(row_end);
                    continue;
                }
                if edit_start.is_none() {
                    advanced_start = first.line > row;
                    row = first.line;
                    copied = found.range.start;
                    edit_start = Some(found.range.start);
                }
                let gap = self.buffer().byte_text(copied..found.range.start);
                output.extend_from_slice(&gap.to_bytes());
                output.extend_from_slice(
                    &replacement
                        .render_capture(&found, &snapshot, true)
                        .to_bytes(),
                );
                matches += 1;
                virtual_end = found.range.end > snapshot.len_bytes();
                copied = found.range.end.min(snapshot.len_bytes());
                end_row = self.buffer().byte_to_pos(copied).expect("match end").line;
                previous_end = Some(found.range.end);
                if virtual_end || end_row > row || !options.global {
                    break;
                }
                at = found.next_start(&snapshot).unwrap_or(row_end);
            }
            let Some(start) = edit_start else {
                if exhausted {
                    break;
                }
                row = next_row.unwrap_or(row + 1);
                continue;
            };
            matched_lines += 1;
            let prefix_len = ByteText::from_bytes(&output).len();
            let end_start = self
                .buffer()
                .pos_to_byte(Pos {
                    line: end_row,
                    byte: 0,
                })
                .expect("last match row");
            let end = end_start
                + self
                    .buffer()
                    .line_content(end_row)
                    .expect("last match row")
                    .len_bytes();
            let tail = self.buffer().byte_text(copied..end);
            output.extend_from_slice(&tail.to_bytes());
            let text = ByteText::from_bytes(&output);
            if self.defer_startup_substitute(
                row..end_row + 1,
                &[(row, text.clone())],
                matches,
                options.clone(),
            ) {
                return Ok(());
            }
            let inserted = text.as_str().bytes().filter(|&b| b == b'\n').count();
            let deleted = end_row - row;
            let before = *changed.get_or_insert(Pos { line: row, byte: 0 });
            last = row + inserted;
            self.with_context_marks(|buffer| {
                buffer.apply(Transaction {
                    edits: vec![Edit {
                        range: start..end,
                        text,
                    }],
                    mark_policy: MarkPolicy::SubstituteSpan,
                    undo_save: UndoSave::Save,
                    cursor_before: before,
                    cursor_after: Pos {
                        line: last,
                        byte: 0,
                    },
                })
            });
            let continue_suffix =
                (deleted > 0 || advanced_start) && (end_row as isize) < scope_end && !virtual_end;
            scope_end += inserted as isize - deleted as isize;
            self.set_cursor(Pos {
                line: last,
                byte: 0,
            });
            if continue_suffix {
                row = last;
                resume = Some(start + prefix_len);
            } else {
                row = last + 1;
            }
        }
        if matches == 0 {
            if got_match {
                self.check_pcmark();
            }
            return if options.suppress_error || got_match || self.global.is_some() {
                Ok(())
            } else {
                Err("置換パターンが見つかりません".into())
            };
        }
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(
            Pos {
                line: lines.start,
                byte: 0,
            },
            (scope_end > 0).then(|| Pos {
                line: (scope_end - 1) as usize,
                byte: 0,
            }),
        );
        if let Some(before) = changed {
            self.global_beginline();
            self.buffers[id].set_change_mark(before);
            self.set_cursor(Pos {
                line: last,
                byte: 0,
            });
            self.execute_motion(Motion::FirstNonBlank, None);
        }
        if options.count_only {
            self.report_message(format!("{matches} matches on {matched_lines} lines"));
        } else if options.print {
            self.report_current_line(options.numbered, options.list);
        }
        self.check_pcmark();
        Ok(())
    }
}
