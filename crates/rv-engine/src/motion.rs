use crate::{Editor, Motion};
use rv_core::{Buffer, Line, Pos};

#[derive(Clone, Copy)]
pub(super) enum Column {
    Cells(usize),
    End,
}

pub(super) fn column_of(text: Line<'_>, byte: usize, metrics: crate::TextMetrics) -> usize {
    text.graphemes()
        .take_while(|(start, grapheme)| *start + grapheme.len() <= byte)
        .fold(0, |col, (start, g)| {
            col + metrics.cells(text, start, &g, col).total()
        })
}

pub(super) fn byte_at_column(text: Line<'_>, target: usize, metrics: crate::TextMetrics) -> usize {
    let mut byte = 0;
    let mut column = 0;
    for (at, g) in text.graphemes() {
        if column > target {
            break;
        }
        byte = at;
        column += metrics.cells(text, at, &g, column).total();
    }
    byte
}

pub(super) fn cursor_column(text: Line<'_>, byte: usize, metrics: crate::TextMetrics) -> usize {
    let byte = text.display_boundary(byte);
    let column = column_of(text, byte, metrics);
    text.graphemes_from(byte)
        .and_then(|mut items| items.next())
        .map_or(column, |(_, g)| {
            let cells = metrics.cells(text, byte, &g, column);
            column
                + if g == "\t" {
                    cells.width - 1
                } else {
                    cells.head
                }
        })
}

impl Editor {
    pub fn ruler_cursor_columns(
        &self,
        drawn_column: Option<usize>,
        tab_end: bool,
    ) -> Option<(usize, usize)> {
        let (line, byte) = self.presentation_cursor();
        let buffer = self.presentation_buffer();
        let text = buffer.line_content(line)?;
        let pos = Pos { line, byte };
        let column = if text.len_bytes() == 0 && self.mode() != crate::Mode::Insert {
            0
        } else {
            buffer.native_byte_column(pos) + 1
        };
        let display = drawn_column.unwrap_or_else(|| {
            let metrics = self.presentation_text_metrics();
            if tab_end {
                cursor_column(text, byte, metrics)
            } else {
                column_of(text, byte, metrics)
            }
        });
        Some((column, display + 1))
    }
}

impl Editor {
    /// Ruler columns for a non-current window: its Normal-mode cursor, measured
    /// with that window's options and `columns` wide, as Vim draws in the
    /// window's status line. `drawn_column` is the 0-based virtual column the
    /// view painted the cursor at, when known.
    pub fn window_ruler_columns(
        &self,
        window: crate::WindowId,
        drawn_column: Option<usize>,
        columns: u16,
    ) -> Option<(usize, usize)> {
        let state = self.windows.get(window)?;
        let buffer = self.buffers.get(state.buffer)?;
        let pos = state.cursor;
        let text = buffer.line_content(pos.line)?;
        let column = if text.len_bytes() == 0 {
            0
        } else {
            buffer.native_byte_column(pos) + 1
        };
        let display = match drawn_column {
            Some(drawn) => drawn,
            None => cursor_column(text, pos.byte, self.window_text_metrics(window, columns)?.0),
        };
        Some((column, display + 1))
    }
}

/// 希望桁は上下移動で初めて必要になる。水平移動では行の先頭から走査しない。
pub(super) fn destination(
    buffer: &Buffer,
    pos: Pos,
    key: char,
    desired: Option<Column>,
    count: u32,
) -> Option<(Pos, Option<Column>)> {
    destination_with_columns(
        buffer,
        pos,
        key,
        desired,
        count,
        crate::TextMetrics::default(),
    )
}
pub(super) fn destination_with_columns(
    buffer: &Buffer,
    pos: Pos,
    key: char,
    desired: Option<Column>,
    count: u32,
    metrics: crate::TextMetrics,
) -> Option<(Pos, Option<Column>)> {
    destination_in_mode(buffer, pos, key, desired, count, false, metrics)
}
pub(super) fn visual_destination(
    buffer: &Buffer,
    pos: Pos,
    key: char,
    desired: Option<Column>,
    count: u32,
    metrics: crate::TextMetrics,
) -> Option<(Pos, Option<Column>)> {
    destination_in_mode(buffer, pos, key, desired, count, true, metrics)
}
fn destination_in_mode(
    buffer: &Buffer,
    pos: Pos,
    key: char,
    desired: Option<Column>,
    count: u32,
    visual: bool,
    metrics: crate::TextMetrics,
) -> Option<(Pos, Option<Column>)> {
    let text = buffer.line_content(pos.line)?;
    let last = || {
        text.editing_previous_boundary(text.len_bytes())
            .unwrap_or(0)
    };
    let mut next = pos;
    match key {
        'w' | 'b' | 'e' => next = crate::word::destination(buffer, pos, key),
        'h' => next.byte = text.editing_previous_boundary(pos.byte).unwrap_or(0),
        'l' => {
            next.byte = text
                .editing_next_boundary(pos.byte)
                .filter(|&byte| byte < text.len_bytes())
                .unwrap_or_else(last)
        }
        '0' => next.byte = 0,
        '|' => {
            let column = count.saturating_sub(1) as usize;
            next.byte = byte_at_column(text, column, metrics);
            return Some((next, Some(Column::Cells(column))));
        }
        '^' => {
            next.byte = text
                .char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or_else(last, |(byte, _)| byte)
        }
        '$' => {
            return Some((
                Pos {
                    byte: last(),
                    ..pos
                },
                Some(Column::End),
            ));
        }
        'j' | 'k' => {
            let column =
                desired.unwrap_or_else(|| Column::Cells(cursor_column(text, pos.byte, metrics)));
            next.line = if key == 'j' {
                pos.line
                    .saturating_add(count as usize)
                    .min(buffer.line_count() - 1)
            } else {
                pos.line.saturating_sub(count as usize)
            };
            let line = buffer.line_content(next.line)?;
            next.byte = 0;
            match column {
                Column::End => {
                    next.byte = if visual {
                        line.len_bytes()
                    } else {
                        line.editing_previous_boundary(line.len_bytes())
                            .unwrap_or(0)
                    }
                }
                Column::Cells(target) => {
                    let mut cell = 0;
                    for (byte, g) in line.graphemes() {
                        if cell > target {
                            break;
                        }
                        next.byte = byte;
                        cell += metrics.cells(line, byte, &g, cell).total();
                    }
                    if visual && cell <= target {
                        next.byte = line.len_bytes();
                    }
                }
            }
            return Some((next, Some(column)));
        }
        'g' | 'G' => {
            next.line = if key == 'g' {
                0
            } else {
                buffer.line_count() - 1
            };
            let line = buffer.line_content(next.line)?;
            next.byte = line
                .char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or_else(
                    || {
                        line.editing_previous_boundary(line.len_bytes())
                            .unwrap_or(0)
                    },
                    |(b, _)| b,
                );
        }
        _ => return None,
    }
    Some((next, None))
}

impl Editor {
    pub(super) fn execute_motion(&mut self, motion: Motion, count: Option<u32>) {
        if motion.is_extra() {
            self.execute_extra_motion(motion, count);
            return;
        }
        if motion == Motion::LastLineEnd {
            self.execute_motion(Motion::LastLine, count);
            self.execute_motion(Motion::LineEnd, None);
            return;
        }
        if let Some(line) = self.windows[self.active_window].ex_line_context {
            if motion == Motion::Up {
                self.flush_generated_input();
                return;
            }
            if motion == Motion::Down {
                let line = line
                    .saturating_add(i64::from(count.unwrap_or(1)))
                    .min(self.buffer().line_count() as i64);
                let window = &self.windows[self.active_window];
                let (pos, desired) = destination_with_columns(
                    self.buffer(),
                    window.cursor,
                    'j',
                    window.desired_column,
                    line.max(1) as u32 - 1,
                    self.text_metrics(),
                )
                .expect("projected cursor line");
                self.set_cursor(pos);
                let window = &mut self.windows[self.active_window];
                window.ex_line_context = (line <= 0).then_some(line);
                window.desired_column = desired;
                return;
            }
            if matches!(motion, Motion::FirstLine | Motion::LastLine) {
                self.clear_ex_line_context();
            }
        }
        if let Motion::SearchRepeat { reverse } = motion {
            self.repeat_search(reverse, count, None, None);
            return;
        }
        if motion == Motion::SpaceRight {
            for step in 0..count.unwrap_or(1) {
                let pos = self.windows[self.active_window].cursor;
                let line = self.buffer().line_content(pos.line).unwrap();
                let next = line.editing_next_boundary(pos.byte).filter(|&byte| {
                    byte < line.len_bytes() || matches!(self.mode, crate::Mode::Visual { .. })
                });
                if let Some(byte) = next {
                    self.set_cursor(Pos { byte, ..pos });
                } else if pos.line + 1 < self.buffer().line_count() {
                    self.set_cursor(Pos {
                        line: pos.line + 1,
                        byte: 0,
                    });
                } else {
                    if step == 0 {
                        self.flush_generated_input();
                    }
                    break;
                }
            }
            self.windows[self.active_window].desired_column = None;
            return;
        }

        if matches!(self.mode, crate::Mode::Visual { .. })
            && matches!(motion, Motion::Right | Motion::LineEnd)
        {
            let mut pos = self.windows[self.active_window].cursor;
            let original_column = self.windows[self.active_window].desired_column;
            let original = pos;
            if motion == Motion::LineEnd
                && count.unwrap_or(1) > 1
                && pos.line == self.buffer().line_count() - 1
            {
                self.windows[self.active_window].desired_column = Some(Column::End);
                self.flush_generated_input();
                return;
            }
            if motion == Motion::LineEnd {
                pos.line = pos
                    .line
                    .saturating_add(count.unwrap_or(1) as usize - 1)
                    .min(self.buffer().line_count() - 1);
                pos.byte = self.buffer().line_content(pos.line).unwrap().len_bytes();
                self.windows[self.active_window].desired_column = Some(Column::End);
            } else {
                let text = self.buffer().line_content(pos.line).unwrap();
                for _ in 0..count.unwrap_or(1) {
                    let Some(next) = text.editing_next_boundary(pos.byte) else {
                        break;
                    };
                    pos.byte = next;
                }
                self.windows[self.active_window].desired_column = None;
            }
            self.set_cursor(pos);
            if motion == Motion::LineEnd {
                self.windows[self.active_window].desired_column = Some(Column::End);
            }
            if motion == Motion::Right && pos == original {
                self.windows[self.active_window].desired_column = original_column;
                self.flush_generated_input();
            }
            return;
        }
        if let Motion::Mark { name, linewise } = motion {
            let effects = self.jump_to_mark(name, linewise);
            debug_assert!(effects.is_empty(), "operator mark cannot change buffers");
            return;
        }
        let key = match motion {
            Motion::RelativeMark { .. }
            | Motion::Find { .. }
            | Motion::RepeatFind { .. }
            | Motion::WordEndBack
            | Motion::WordEndBackBig
            | Motion::UnmatchedParen { .. }
            | Motion::UnmatchedBrace { .. }
            | Motion::Section { .. }
            | Motion::CommentBoundary { .. }
            | Motion::ConditionalBoundary { .. }
            | Motion::MatchPair
            | Motion::Percent
            | Motion::ParagraphForward
            | Motion::ParagraphBack
            | Motion::ScreenTop
            | Motion::ScreenMiddle
            | Motion::ScreenBottom => unreachable!("handled extra motion"),
            Motion::SearchRepeat { .. } => unreachable!("handled search motion"),
            Motion::SpaceRight => unreachable!("handled space motion"),
            Motion::Mark { .. } => unreachable!("handled mark motion"),
            Motion::Left => 'h',
            Motion::Right => 'l',
            Motion::Up => 'k',
            Motion::Down => 'j',
            Motion::LineStart => '0',
            Motion::Column => '|',
            Motion::FirstNonBlank => '^',
            Motion::LineEnd => '$',
            Motion::FirstLine => 'g',
            Motion::LastLine => 'G',
            Motion::LastLineEnd => unreachable!("handled file-end motion"),
            Motion::WordForward => 'w',
            Motion::WordForwardBig => 'W',
            Motion::WordBack => 'b',
            Motion::WordBackBig => 'B',
            Motion::WordEnd => 'e',
            Motion::WordEndBig => 'E',
        };
        if matches!(
            motion,
            Motion::WordForward
                | Motion::WordForwardBig
                | Motion::WordBack
                | Motion::WordBackBig
                | Motion::WordEnd
                | Motion::WordEndBig
        ) {
            let destination = if matches!(self.mode, crate::Mode::Visual { .. }) {
                crate::word::visual_destination
            } else {
                crate::word::normal_destination
            };
            let (pos, success) = destination(
                self.buffer(),
                self.windows[self.active_window].cursor,
                key,
                count.unwrap_or(1),
            );
            self.set_cursor(pos);
            self.windows[self.active_window].desired_column = None;
            if !success {
                self.flush_generated_input();
            }
            return;
        }
        if matches!(motion, Motion::FirstLine | Motion::LastLine) {
            self.set_pcmark();
        }
        let window = &self.windows[self.active_window];
        let mut pos = window.cursor;
        let mut desired = window.desired_column;
        let repeats = count.unwrap_or(1);
        let last_line = self.buffer().line_count() - 1;
        if motion == Motion::LineEnd && repeats > 1 && pos.line == last_line {
            self.windows[self.active_window].desired_column = Some(Column::End);
            self.flush_generated_input();
            return;
        }
        if (motion == Motion::Down && pos.line == last_line)
            || (motion == Motion::Up && pos.line == 0)
        {
            self.flush_generated_input();
            return;
        }
        let original = pos;
        if matches!(motion, Motion::FirstLine | Motion::LastLine) {
            let target = count.map(|n| n as usize - 1).unwrap_or_else(|| {
                if motion == Motion::FirstLine {
                    0
                } else {
                    self.buffer().line_count() - 1
                }
            });
            pos.line = target.min(self.buffer().line_count() - 1);
            pos.byte = 0;
            if let Some((next, column)) = destination(self.buffer(), pos, '^', None, 1) {
                pos = next;
                desired = column;
            }
        } else if matches!(
            motion,
            Motion::Up | Motion::Down | Motion::LineEnd | Motion::Column
        ) {
            if motion == Motion::LineEnd {
                pos.line = pos
                    .line
                    .saturating_add(repeats as usize - 1)
                    .min(self.buffer().line_count() - 1);
                pos.byte = 0;
            }
            let resolve = if matches!(self.mode, crate::Mode::Visual { .. }) {
                visual_destination
            } else {
                destination_with_columns
            };
            if let Some((next, column)) = resolve(
                self.buffer(),
                pos,
                key,
                desired,
                repeats,
                self.text_metrics(),
            ) {
                pos = next;
                desired = column;
            }
        } else {
            for _ in 0..repeats {
                let Some((next, column)) = destination(self.buffer(), pos, key, desired, 1) else {
                    break;
                };
                desired = column;
                if next == pos {
                    break;
                }
                pos = next;
            }
        }
        if matches!(self.mode, crate::Mode::Visual { .. }) && matches!(desired, Some(Column::End)) {
            pos.byte = self.buffer().line_content(pos.line).unwrap().len_bytes();
        }
        self.set_cursor(pos);
        self.windows[self.active_window].desired_column = desired;
        if pos == original && matches!(motion, Motion::Left | Motion::Right) {
            self.flush_generated_input();
        }
    }
}

pub(super) fn mark_destination(buffer: &Buffer, name: char, linewise: bool) -> Option<Pos> {
    mark_destination_at(buffer, buffer.mark(name)?, linewise)
}
pub(super) fn mark_destination_at(buffer: &Buffer, pos: Pos, linewise: bool) -> Option<Pos> {
    let mut pos = buffer.editing_floor_pos(pos);
    let text = buffer.line_content(pos.line)?;
    if linewise {
        pos.byte = text
            .char_indices()
            .find(|(_, c)| !matches!(c, ' ' | '\t'))
            .map_or(text.len_bytes(), |(byte, _)| byte);
    }
    if pos.byte == text.len_bytes() && pos.byte > 0 {
        pos.byte = text.editing_previous_boundary(pos.byte).unwrap_or(0);
    }
    Some(pos)
}
