use crate::{Editor, Motion};
use rv_core::{Buffer, Line, Pos};
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy)]
pub(super) enum Column {
    Cells(usize),
    End,
}

fn width(text: &str, raw: bool, column: usize) -> usize {
    if text == "\t" {
        8 - column % 8
    } else if raw {
        4
    } else if text.chars().next().is_some_and(|c| c.is_ascii_control()) {
        2
    } else if text.chars().next().is_some_and(char::is_control) {
        4
    } else {
        text.width().max(1)
    }
}

fn column_of(text: Line<'_>, byte: usize) -> usize {
    text.graphemes()
        .take_while(|(start, _)| *start < byte)
        .fold(0, |col, (start, g)| {
            col + width(&g, text.raw_byte_at(start).is_some(), col)
        })
}

/// 希望桁は上下移動で初めて必要になる。水平移動では行の先頭から走査しない。
pub(super) fn destination(
    buffer: &Buffer,
    pos: Pos,
    key: char,
    desired: Option<Column>,
    count: u32,
) -> Option<(Pos, Option<Column>)> {
    let text = buffer.line_content(pos.line)?;
    let last = || text.previous_boundary(text.len_bytes()).unwrap_or(0);
    let mut next = pos;
    match key {
        'w' | 'b' | 'e' => next = crate::word::destination(buffer, pos, key),
        'h' => next.byte = text.previous_boundary(pos.byte).unwrap_or(0),
        'l' => {
            next.byte = text
                .next_boundary(pos.byte)
                .filter(|&byte| byte < text.len_bytes())
                .unwrap_or_else(last)
        }
        '0' => next.byte = 0,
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
            let column = desired.unwrap_or_else(|| Column::Cells(column_of(text, pos.byte)));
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
                Column::End => next.byte = line.previous_boundary(line.len_bytes()).unwrap_or(0),
                Column::Cells(target) => {
                    let mut cell = 0;
                    for (byte, g) in line.graphemes() {
                        if cell > target {
                            break;
                        }
                        next.byte = byte;
                        cell += width(&g, line.raw_byte_at(byte).is_some(), cell);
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
                    || line.previous_boundary(line.len_bytes()).unwrap_or(0),
                    |(b, _)| b,
                );
        }
        _ => return None,
    }
    Some((next, None))
}

impl Editor {
    pub(super) fn execute_motion(&mut self, motion: Motion, count: Option<u32>) {
        let key = match motion {
            Motion::Left => 'h',
            Motion::Right => 'l',
            Motion::Up => 'k',
            Motion::Down => 'j',
            Motion::LineStart => '0',
            Motion::FirstNonBlank => '^',
            Motion::LineEnd => '$',
            Motion::FirstLine => 'g',
            Motion::LastLine => 'G',
            Motion::WordForward => 'w',
            Motion::WordBack => 'b',
            Motion::WordEnd => 'e',
        };
        if matches!(
            motion,
            Motion::WordForward | Motion::WordBack | Motion::WordEnd
        ) {
            let (pos, success) = crate::word::normal_destination(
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
        } else if matches!(motion, Motion::Up | Motion::Down | Motion::LineEnd) {
            if motion == Motion::LineEnd {
                pos.line = pos
                    .line
                    .saturating_add(repeats as usize - 1)
                    .min(self.buffer().line_count() - 1);
                pos.byte = 0;
            }
            if let Some((next, column)) = destination(self.buffer(), pos, key, desired, repeats) {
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
        self.set_cursor(pos);
        self.windows[self.active_window].desired_column = desired;
        if pos == original && matches!(motion, Motion::Left | Motion::Right) {
            self.flush_generated_input();
        }
    }
}
