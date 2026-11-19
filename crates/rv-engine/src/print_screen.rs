use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PrintControl {
    pub(super) display: Range<usize>,
    pub(super) marks: String,
    pub(super) combining_only: bool,
}

pub(super) fn wrap_print_controls(
    display: &str,
    controls: &[PrintControl],
    offset: usize,
    columns: u16,
    ambiwidth: crate::Ambiwidth,
) -> Option<(Vec<String>, Vec<usize>)> {
    let columns = usize::from(columns).max(1);
    if controls.is_empty()
        || (offset == 0 && ambiwidth.width(display) + 4 * controls.len() < columns - 1)
    {
        return None;
    }
    let text_glyphs = |from, to| {
        display[from..to]
            .grapheme_indices(true)
            .map(move |(byte, text)| {
                (
                    from + byte,
                    from + byte + text.len(),
                    Glyph::Text(text, ambiwidth.width(text)),
                )
            })
    };
    let controls = &controls[controls.partition_point(|control| control.display.start < offset)..];
    let tail = controls
        .last()
        .map_or(offset, |control| control.display.end);
    let glyphs = controls
        .iter()
        .scan(offset, |begin, control| {
            let start = control.display.start;
            let end = control.display.end;
            let ordinary = text_glyphs(*begin, start);
            *begin = end;
            let glyph = if control.combining_only {
                Glyph::Combining(&control.marks)
            } else {
                Glyph::Control(&control.marks)
            };
            Some(ordinary.chain(std::iter::once((start, end, glyph))))
        })
        .flatten()
        .chain(text_glyphs(tail, display.len()));
    Some(print_screen(glyphs, columns))
}

#[derive(Clone, Copy)]
enum Glyph<'a> {
    Text(&'a str, usize),
    Control(&'a str),
    Combining(&'a str),
}

struct Row {
    cells: Vec<String>,
    columns: usize,
    cursor: usize,
}

impl Row {
    fn new(columns: usize) -> Self {
        Self {
            cells: vec![String::from(" "); columns],
            columns,
            cursor: 0,
        }
    }

    fn clear_overlap(&mut self, col: usize) {
        if self.cells[col].is_empty() && col > 0 {
            self.cells[col - 1].replace_range(.., " ");
        }
        if self.cells.get(col + 1).is_some_and(String::is_empty) {
            self.cells[col + 1].push(' ');
        }
    }

    fn put(&mut self, text: &str, width: usize) {
        if self.cursor + width > self.columns || width == 0 {
            return;
        }
        for col in self.cursor..self.cursor + width {
            self.clear_overlap(col);
        }
        let span = &mut self.cells[self.cursor..self.cursor + width];
        span[0].replace_range(.., text);
        for cell in &mut span[1..] {
            cell.clear();
        }
        self.cursor += width;
    }

    fn combine(&mut self, marks: &str) {
        if self.cursor > 0 {
            let mut col = self.cursor - 1;
            while col > 0 && self.cells[col].is_empty() {
                col -= 1;
            }
            self.cells[col].push_str(marks);
        }
    }

    fn take_until(&mut self, end: usize) -> String {
        self.cursor = 0;
        let text = self.cells[..end].concat();
        for cell in &mut self.cells {
            cell.replace_range(.., " ");
        }
        text
    }
}

fn print_screen<'a>(
    glyphs: impl IntoIterator<Item = (usize, usize, Glyph<'a>)>,
    columns: usize,
) -> (Vec<String>, Vec<usize>) {
    let mut row = Row::new(columns);
    let mut rows = Vec::new();
    let mut offsets = Vec::new();
    let mut column = 0;
    // A scroll moves the just-written screen row above the footer. A wide
    // control can also advance past the last row without a scroll. Vim clamps
    // the next write to the footer in that case, and reuses its current cells.
    let move_to_next = |rows: &mut Vec<_>, offsets: &mut Vec<_>, row: &mut Row, next| {
        rows.push(row.take_until(columns));
        offsets.push(next);
    };

    for (start, end, glyph) in glyphs {
        match glyph {
            Glyph::Control(marks) => {
                if column == columns - 1 && columns > 1 {
                    row.cursor = column;
                    row.put(">", 1);
                    move_to_next(&mut rows, &mut offsets, &mut row, start);
                    column = 0;
                }
                let scroll = column >= columns.saturating_sub(2);
                if scroll {
                    row.cursor = column;
                }
                if marks.is_empty() && column + 4 > columns {
                    row.put(">", 1);
                } else {
                    row.combine(marks);
                    row.cursor = (row.cursor + 2).min(columns);
                }
                column += 4;
                if column >= columns {
                    if scroll {
                        move_to_next(&mut rows, &mut offsets, &mut row, end);
                    } else {
                        row.cursor = 0;
                    }
                    column = 0;
                }
            }
            Glyph::Combining(marks) => {
                if column == columns - 1 {
                    row.cursor = column;
                    row.combine(marks);
                    move_to_next(&mut rows, &mut offsets, &mut row, end);
                    column = 0;
                } else {
                    row.combine(marks);
                    row.cursor = column;
                }
            }
            Glyph::Text(text, width) => {
                if column + width > columns && column != 0 {
                    row.cursor = column;
                    row.put(">", 1);
                    move_to_next(&mut rows, &mut offsets, &mut row, start);
                    column = 0;
                }
                let (text, width) = if width > columns {
                    (">", 1)
                } else {
                    (text, width)
                };
                if column + width == columns {
                    row.cursor = column;
                    row.put(text, width);
                    move_to_next(&mut rows, &mut offsets, &mut row, end);
                    column = 0;
                } else {
                    row.put(text, width);
                    column += width;
                }
            }
        }
    }
    rows.push(row.take_until(column));
    (rows, offsets)
}
