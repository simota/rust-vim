use crate::{Editor, Key};
use rv_core::{Buffer, Pos};
use unicode_segmentation::UnicodeSegmentation;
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

fn column_of(text: &str, byte: usize) -> usize {
    text[..byte]
        .graphemes(true)
        .fold(0, |col, g| col + width(g, col))
}

/// 移動先と次回の上下移動に使う希望桁。バッファを変更しない。
fn destination(
    buffer: &Buffer,
    pos: Pos,
    key: char,
    desired: Option<Column>,
) -> Option<(Pos, Column)> {
    let text = buffer.line(pos.line)?;
    let text = text.strip_suffix('\n').unwrap_or(&text);
    let starts: Vec<_> = text.grapheme_indices(true).map(|(byte, _)| byte).collect();
    let last = starts.last().copied().unwrap_or(0);
    let column = desired.unwrap_or(Column::Cells(column_of(text, pos.byte)));
    let mut next = pos;
    match key {
        'w' | 'b' | 'e' => next = crate::word::destination(buffer, pos, key),
        'h' => {
            next.byte = starts
                .iter()
                .copied()
                .take_while(|&b| b < pos.byte)
                .last()
                .unwrap_or(0)
        }
        'l' => {
            next.byte = starts
                .iter()
                .copied()
                .find(|&b| b > pos.byte)
                .unwrap_or(last)
        }
        '0' => next.byte = 0,
        '^' => {
            next.byte = text
                .char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or(last, |(byte, _)| byte)
        }
        '$' => return Some((Pos { byte: last, ..pos }, Column::End)),
        'j' | 'k' => {
            next.line = if key == 'j' {
                (pos.line + 1).min(buffer.line_count() - 1)
            } else {
                pos.line.saturating_sub(1)
            };
            let line = buffer.line(next.line)?;
            let line = line.strip_suffix('\n').unwrap_or(&line);
            let mut cell = 0;
            next.byte = 0;
            for (byte, g) in line.grapheme_indices(true) {
                match column {
                    Column::Cells(target) if cell > target => break,
                    _ => {}
                }
                next.byte = byte;
                cell += width(g, cell);
            }
            return Some((next, column));
        }
        'g' | 'G' => {
            next.line = if key == 'g' {
                0
            } else {
                buffer.line_count() - 1
            };
            let line = buffer.line(next.line)?;
            let line = line.strip_suffix('\n').unwrap_or(&line);
            next.byte = line
                .char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or_else(
                    || {
                        line.grapheme_indices(true)
                            .next_back()
                            .map_or(0, |(b, _)| b)
                    },
                    |(b, _)| b,
                );
        }
        _ => return None,
    }
    let line = buffer.line(next.line)?;
    Some((next, Column::Cells(column_of(&line, next.byte))))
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
            self.windows[self.active_window].desired_column = Some(column);
        }
    }
}
