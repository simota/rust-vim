use crate::{Editor, Key};
use rv_core::{Buffer, Line, Pos};
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy)]
pub(super) enum Column {
    Cells(usize),
    End,
}

fn width(text: &str, column: usize) -> usize {
    if text == "\t" {
        8 - column % 8
    } else {
        text.width().max(1)
    }
}

fn column_of(text: Line<'_>, byte: usize) -> usize {
    text.graphemes()
        .take_while(|(start, _)| *start < byte)
        .fold(0, |col, (_, g)| col + width(&g, col))
}

/// 希望桁は上下移動で初めて必要になる。水平移動では行の先頭から走査しない。
fn destination(
    buffer: &Buffer,
    pos: Pos,
    key: char,
    desired: Option<Column>,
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
                (pos.line + 1).min(buffer.line_count() - 1)
            } else {
                pos.line.saturating_sub(1)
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
                        cell += width(&g, cell);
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
    pub(super) fn normal_key(&mut self, key: Key) {
        let key = if self.pending_g {
            self.pending_g = false;
            if key != Key::Char('g') {
                return;
            }
            'g'
        } else if key == Key::Char('g') {
            self.pending_g = true;
            return;
        } else if let Key::Char(c) = key {
            c
        } else {
            return;
        };
        if key == 'x' {
            self.delete_char();
            return;
        }
        let window = &self.windows[self.active_window];
        if let Some((pos, column)) =
            destination(self.buffer(), window.cursor, key, window.desired_column)
        {
            self.set_cursor(pos);
            self.windows[self.active_window].desired_column = column;
        }
    }
}
