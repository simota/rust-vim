use crate::{Cell, Frame};
use rv_engine::Editor;
use unicode_segmentation::UnicodeSegmentation;

pub(super) fn paint(editor: &Editor, frame: &mut Frame) {
    let Some(lines) = editor.range_confirmation_lines() else {
        return;
    };
    let (cols, rows) = frame.dimensions();
    if cols == 0 || rows == 0 {
        return;
    }
    let mut wrapped: Vec<Vec<Cell>> = Vec::new();
    for line in lines {
        let mut cells: Vec<Cell> = Vec::new();
        for grapheme in line.graphemes(true) {
            let width = editor.ambiwidth().width(grapheme);
            if width == 0 {
                if !grapheme.chars().any(char::is_control)
                    && let Some(cell) = cells.last_mut()
                {
                    cell.text.push_str(grapheme);
                }
                continue;
            }
            if width > usize::from(cols) {
                continue;
            }
            if cells.len() + width > usize::from(cols) {
                wrapped.push(std::mem::take(&mut cells));
            }
            cells.push(Cell::new(grapheme, width as u16));
            for _ in 1..width {
                cells.push(Cell::new("", 0));
            }
        }
        let full = cells.len() == usize::from(cols);
        wrapped.push(cells);
        if full {
            wrapped.push(Vec::new());
        }
    }
    let shift = wrapped.len().saturating_sub(1);
    if shift == 0 {
        return;
    }
    for row in 0..usize::from(rows) {
        for col in 0..cols {
            let cell = if row + shift < usize::from(rows) {
                frame
                    .cell(col, (row + shift) as u16)
                    .cloned()
                    .unwrap_or_default()
            } else {
                Cell::default()
            };
            frame.set_cell(col, row as u16, cell);
        }
    }
    let skipped = wrapped.len().saturating_sub(usize::from(rows));
    let start = usize::from(rows).saturating_sub(wrapped.len());
    for (index, cells) in wrapped.iter().skip(skipped).enumerate() {
        let row = (start + index) as u16;
        for col in 0..cols {
            frame.set_cell(col, row, Cell::default());
        }
        for (col, cell) in cells.iter().enumerate() {
            frame.set_cell(col as u16, row, cell.clone());
        }
    }
    if wrapped.last().is_some_and(Vec::is_empty)
        && wrapped.len() > 1
        && wrapped[wrapped.len() - 2].len() == usize::from(cols)
    {
        frame.set_pending_wrap_cursor(rows.saturating_sub(2));
    } else {
        let column = wrapped
            .last()
            .map_or(0, Vec::len)
            .min(usize::from(cols - 1));
        frame.set_cursor(Some((column as u16, rows - 1)));
    }
}
