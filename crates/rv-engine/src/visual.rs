use crate::{Editor, Mode, Motion, MotionKind, MotionResult, Operator, RegisterName};
use rv_core::Pos;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisualKind {
    Character,
    Line,
}
#[derive(Clone, Copy)]
pub(super) struct Shape {
    pub kind: VisualKind,
    pub lines: usize,
    pub columns: usize,
    pub end_of_line: bool,
}
impl Editor {
    pub fn visual_selection(&self) -> Option<(Pos, Pos, VisualKind)> {
        let Mode::Visual { anchor, kind, .. } = self.mode else {
            return None;
        };
        Some((anchor, self.windows[self.active_window].cursor, kind))
    }
    pub(super) fn visual_shape(&self) -> Option<Shape> {
        let (anchor, cursor, kind) = self.visual_selection()?;
        let (first, last) = if (anchor.line, anchor.byte) <= (cursor.line, cursor.byte) {
            (anchor, cursor)
        } else {
            (cursor, anchor)
        };
        let start_text = self.buffer().line_content(first.line).unwrap();
        let end_text = self.buffer().line_content(last.line).unwrap();
        let start = crate::motion::column_of(start_text, first.byte, self.text_metrics());
        let mut end = crate::motion::column_of(end_text, last.byte, self.text_metrics());
        if let Some((byte, g)) = end_text
            .graphemes_from(end_text.floor_boundary(last.byte))
            .unwrap()
            .next()
        {
            end += self.text_metrics().cells(end_text, byte, &g, end).total() - 1;
        }
        let columns = if first.line == last.line {
            end - start + 1
        } else {
            end
        };
        Some(Shape {
            kind,
            lines: last.line - first.line + 1,
            columns,
            end_of_line: matches!(
                self.windows[self.active_window].desired_column,
                Some(crate::motion::Column::End)
            ),
        })
    }
    pub(super) fn enter_visual(&mut self, linewise: bool, count: Option<u32>) {
        self.command_line_redraw_generation = self.command_line_redraw_generation.wrapping_add(1);
        let kind = if linewise {
            VisualKind::Line
        } else {
            VisualKind::Character
        };
        if let Mode::Visual {
            anchor, kind: old, ..
        } = self.mode
        {
            if old == kind {
                self.leave_visual();
            } else {
                self.mode = Mode::Visual {
                    anchor,
                    kind,
                    replay: false,
                };
            }
            return;
        }
        if let Some(count) = count
            && let Some(shape) = self.last_visual
        {
            self.reselect_visual(shape, count);
            return;
        }
        let anchor = self.windows[self.active_window].cursor;
        self.mode = Mode::Visual {
            anchor,
            kind,
            replay: false,
        };
        if let Some(count) = count.filter(|&n| n > 1) {
            self.execute_motion(
                if linewise {
                    Motion::Down
                } else {
                    Motion::Right
                },
                Some(count - 1),
            );
        }
    }
    pub(super) fn leave_visual(&mut self) {
        if !matches!(self.mode, Mode::Visual { replay: true, .. })
            && let Some((anchor, cursor, kind)) = self.visual_selection()
        {
            let id = self.windows[self.active_window].buffer;
            self.buffers[id].set_visual_marks(anchor, cursor, kind == VisualKind::Line);
            self.gv_end_of_line = matches!(
                self.windows[self.active_window].desired_column,
                Some(crate::motion::Column::End)
            );
        }
        self.mode = Mode::Normal;
        self.windows[self.active_window].desired_column = None;
        self.parser.reset();
        self.clamp_normal_cursor();
    }
    pub(super) fn clamp_normal_cursor(&mut self) {
        let pos = self.windows[self.active_window].cursor;
        let text = self.buffer().line_content(pos.line).unwrap();
        if pos.byte == text.len_bytes() && pos.byte > 0 {
            self.set_cursor(Pos {
                byte: text.editing_previous_boundary(pos.byte).unwrap_or(0),
                ..pos
            });
        }
    }
    pub(super) fn replay_visual(&mut self, shape: Shape) {
        let anchor = self.windows[self.active_window].cursor;
        let mut end = anchor;
        end.line = anchor
            .line
            .saturating_add(shape.lines - 1)
            .min(self.buffer().line_count() - 1);
        let text = self.buffer().line_content(end.line).unwrap();
        if shape.kind == VisualKind::Character {
            if shape.end_of_line {
                let start = crate::motion::cursor_column(
                    self.buffer().line_content(anchor.line).unwrap(),
                    anchor.byte,
                    self.text_metrics(),
                );
                // Vim stores MAXCOL and the redo virtual column in signed 32-bit columns.
                let target = if shape.lines == 1 {
                    (start as i32).wrapping_add(i32::MAX).wrapping_sub(1)
                } else {
                    i32::MAX
                };
                end.byte = if target < 0 { 0 } else { text.len_bytes() };
            } else {
                let target = if shape.lines == 1 {
                    crate::motion::cursor_column(
                        self.buffer().line_content(anchor.line).unwrap(),
                        anchor.byte,
                        self.text_metrics(),
                    ) + shape.columns
                        - 1
                } else {
                    shape.columns
                };
                let mut col = 0;
                end.byte = text.len_bytes();
                for (byte, g) in text.graphemes() {
                    let width = self.text_metrics().cells(text, byte, &g, col).total();
                    if target < col + width {
                        end.byte = byte;
                        break;
                    }
                    col += width;
                }
            }
        } else {
            end.byte = 0;
        }
        self.mode = Mode::Visual {
            anchor,
            kind: shape.kind,
            replay: true,
        };
        self.set_cursor(end);
    }
    pub(super) fn operate_visual(&mut self, op: Operator, register: Option<RegisterName>) {
        let replaying = matches!(self.mode, Mode::Visual { replay: true, .. });
        let Some((anchor, cursor, kind)) = self.visual_selection() else {
            self.cancel_change();
            return;
        };
        let (mut first, last) = if (anchor.line, anchor.byte) <= (cursor.line, cursor.byte) {
            (anchor, cursor)
        } else {
            (cursor, anchor)
        };
        let version = self.buffer().version();
        if kind == VisualKind::Line && anchor.line <= cursor.line {
            first.byte = 0;
        }
        if !replaying {
            self.last_visual = self.visual_shape();
        }
        self.leave_visual();
        let mut end = last;
        let mut motion_kind = MotionKind::Inclusive;
        let end_on_nul = last.byte == self.buffer().line_content(last.line).unwrap().len_bytes();
        if kind == VisualKind::Line {
            motion_kind = MotionKind::Linewise;
        } else if end_on_nul && last.line + 1 < self.buffer().line_count() {
            end = Pos {
                line: last.line + 1,
                byte: 0,
            };
            motion_kind = MotionKind::Exclusive;
        } else if end_on_nul && op.is_case() {
            // do_pending_operator() makes an area ending on the NUL of the
            // last line exclusive; op_tilde() then moves the end back with
            // dec(), which matters for '] and an empty last line.
            motion_kind = MotionKind::Exclusive;
        }
        self.operate_range_in_context(
            op,
            MotionResult {
                range: first..end,
                kind: motion_kind,
            },
            register,
            false,
            crate::operator::OperatorContext::Visual,
        );
        if op == Operator::Yank {
            let (start, end) = if kind == VisualKind::Line {
                (Pos { byte: 0, ..first }, self.buffer().mark('>').unwrap())
            } else {
                (
                    first,
                    if motion_kind == MotionKind::Exclusive {
                        end
                    } else {
                        last
                    },
                )
            };
            let id = self.windows[self.active_window].buffer;
            let mut end = end;
            if kind == VisualKind::Character && motion_kind == MotionKind::Inclusive {
                let text = self.buffer().line_content(last.line).unwrap();
                if let Some(next) = text.editing_next_boundary(last.byte) {
                    end.byte = next - 1;
                }
            }
            if register.is_none_or(|name| name.as_char() != '_') {
                self.buffers[id].set_operation_marks(start, end);
            }
            self.set_cursor(first);
            self.clamp_normal_cursor();
        } else if op == Operator::Delete {
            let mut start = first;
            if kind == VisualKind::Line && replaying {
                start.byte = anchor.byte;
            }
            let id = self.windows[self.active_window].buffer;
            if self.buffer().version() != version {
                self.buffers[id].set_operation_marks(start, start);
            }
        }
    }
}

pub(super) fn initialize_marks(buffer: &mut rv_core::Buffer) {
    buffer.set_mark('"', Pos::default());
    buffer.set_mark('[', Pos::default());
    if !buffer.is_empty_buffer() {
        buffer.set_mark(
            ']',
            Pos {
                line: buffer.line_count() - 1,
                byte: 0,
            },
        );
    }
}

impl Editor {
    pub(super) fn select_visual_object(&mut self, object: crate::TextObject, count: u32) {
        let Some((anchor, cursor, kind)) = self.visual_selection() else {
            return;
        };
        if let crate::TextObject::Paragraph { around } = object {
            let visual = (anchor.line != cursor.line).then_some(anchor.line);
            // current_par() extends an area that spans lines; on one line it
            // selects the paragraph, extending only a linewise area whose
            // paragraph starts on the cursor line ("Vipip"). A characterwise
            // area on one line, as after `3v`, selects like a fresh `v`.
            let fresh = anchor.line == cursor.line && kind == VisualKind::Character;
            let probe = if fresh { None } else { Some(anchor.line) };
            match crate::text_object::paragraph(
                self.buffer(),
                cursor.line,
                count,
                around,
                probe,
                self.paragraph_macros(),
            ) {
                Some((start, end)) => {
                    let kind = if visual.is_some() {
                        kind
                    } else {
                        VisualKind::Line
                    };
                    let anchor = if visual.is_some() {
                        anchor
                    } else {
                        Pos {
                            line: start,
                            byte: 0,
                        }
                    };
                    self.mode = Mode::Visual {
                        anchor,
                        kind,
                        replay: false,
                    };
                    self.set_cursor(Pos { line: end, byte: 0 });
                }
                None => self.flush_generated_input(),
            }
            return;
        }
        if anchor == cursor
            && matches!(
                object,
                crate::TextObject::InnerParen
                    | crate::TextObject::AroundParen
                    | crate::TextObject::Block { .. }
            )
        {
            self.set_pcmark();
        }
        match crate::text_object::select_visual(self.buffer(), anchor, cursor, object, count) {
            Ok((anchor, cursor)) => {
                self.mode = Mode::Visual {
                    anchor,
                    kind: VisualKind::Character,
                    replay: false,
                };
                self.set_cursor(cursor);
            }
            Err((anchor, cursor)) => {
                self.mode = Mode::Visual {
                    anchor,
                    kind,
                    replay: false,
                };
                self.set_cursor(cursor);
                self.flush_generated_input();
            }
        }
    }
}

impl Editor {
    fn reselect_visual(&mut self, shape: Shape, count: u32) {
        let anchor = self.windows[self.active_window].cursor;
        let mut end = anchor;
        let lines = if shape.kind != VisualKind::Character || shape.lines > 1 {
            shape.lines.saturating_mul(count as usize)
        } else {
            1
        };
        end.line = anchor
            .line
            .saturating_add(lines - 1)
            .min(self.buffer().line_count() - 1);
        end = self.buffer().floor_pos(end);
        let text = self.buffer().line_content(end.line).unwrap();
        if shape.end_of_line {
            end.byte = text.len_bytes();
        } else if shape.kind == VisualKind::Character {
            let signed = if shape.lines <= 1 {
                let start = crate::motion::cursor_column(
                    self.buffer().line_content(anchor.line).unwrap(),
                    anchor.byte,
                    self.text_metrics(),
                );
                (start as i64)
                    .wrapping_add((shape.columns as i64).wrapping_mul(i64::from(count)))
                    .wrapping_sub(1) as i32
            } else {
                shape.columns as i32
            };
            let target = signed.max(0) as usize;
            let mut col = 0;
            end.byte = text.len_bytes();
            for (byte, g) in text.graphemes() {
                let width = self.text_metrics().cells(text, byte, &g, col).total();
                if target < col + width {
                    end.byte = byte;
                    break;
                }
                col += width;
            }
        }
        self.mode = Mode::Visual {
            anchor,
            kind: shape.kind,
            replay: false,
        };
        self.set_cursor(end);
        if shape.end_of_line {
            self.windows[self.active_window].desired_column = Some(crate::motion::Column::End);
        }
    }
}

impl Editor {
    pub(super) fn lowercase_visual(&mut self) {
        let Some((anchor, cursor, kind)) = self.visual_selection() else {
            return;
        };
        let (mut first, mut last) = if (anchor.line, anchor.byte) <= (cursor.line, cursor.byte) {
            (anchor, cursor)
        } else {
            (cursor, anchor)
        };
        if kind == VisualKind::Line {
            first.byte = 0;
            last.byte = self.buffer().line_content(last.line).unwrap().len_bytes();
        } else {
            let line = self.buffer().line_content(last.line).unwrap();
            last.byte = line
                .editing_next_boundary(last.byte)
                .unwrap_or(line.len_bytes());
        }
        self.last_visual = self.visual_shape();
        self.leave_visual();
        if let Err(message) = self.ensure_modifiable() {
            self.set_cursor(first);
            self.report_text_cursor_message(message);
            self.cancel_change();
            return;
        }
        self.with_context_marks(|buffer| {
            buffer.save_undo_lines(first.line, last.line - first.line + 1, first)
        });
        let mut changed = false;
        let native_end = self
            .buffer()
            .native_byte_column(last)
            .unwrap()
            .saturating_sub(1);
        for row in first.line..=last.line {
            let start = self
                .buffer()
                .pos_to_byte(Pos { line: row, byte: 0 })
                .unwrap();
            let length = self.buffer().line_content(row).unwrap().len_bytes();
            let begin = if row == first.line { first.byte } else { 0 };
            let finish = if row == last.line { last.byte } else { length };
            let old = self.buffer().byte_text(start..start + length);
            let lower = crate::substitute::lowercase_text(&old.slice(begin..finish));
            let mut text = old.slice(0..begin);
            text.push_text(&lower);
            text.push_text(&old.slice(finish..length));
            if text != old {
                changed = true;
                self.with_context_marks(|buffer| {
                    buffer.apply(rv_core::Transaction {
                        edits: vec![rv_core::Edit {
                            range: start..start + length,
                            text,
                        }],
                        mark_policy: rv_core::MarkPolicy::Substitute,
                        undo_save: rv_core::UndoSave::Continue,
                        cursor_before: first,
                        cursor_after: first,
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
            Pos {
                line: last.line,
                byte: native_end,
            },
        );
        if changed {
            self.buffers[id].set_change_mark(first);
        }
        self.set_cursor(first);
    }
}
