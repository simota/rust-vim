use super::{TerminalOutput, move_cursor};
use crossterm::{
    cursor::{Hide, Show},
    queue,
};
use std::io::{self, Write};

/// Replay the temporary placeholder and repaint the changed command cells.
/// Both commands contain single-cell ASCII and fit on the reserved rows.
pub fn draw_narrow_completion(
    out: &mut impl Write,
    (cols, rows): (u16, u16),
    (old, old_rows): (&str, u16),
    (new, new_rows): (&str, u16),
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    let width = usize::from(cols);
    let first = rows - new_rows;
    let old_first = rows - old_rows;
    let mut line = CommandPaint {
        cols,
        first,
        cells: old.bytes().chain(b"...".iter().copied()).collect(),
        cursor: Some((
            (old.len() % width) as u16,
            old_first + (old.len() / width) as u16,
        )),
        output,
    };
    let mut placeholder_first = old_first;
    for position in old.len()..line.cells.len() {
        let col = (position % width) as u16;
        let mut row = placeholder_first + (position / width) as u16;
        if row == rows - 1 && col == cols - 1 {
            out.write_all(b"\r\n")?;
            placeholder_first -= 1;
            row -= 1;
            line.cursor = None;
        }
        line.move_to(out, col, row)?;
        out.write_all(b".")?;
        line.cursor = Some((col + 1, row));
    }

    if let Some(hide) = output.hide_cursor {
        out.write_all(hide)?;
    } else {
        queue!(out, Hide)?;
    }
    for (position, byte) in new.bytes().enumerate() {
        if line.cells.get(position).copied().unwrap_or(b' ') != byte {
            let (col, row) = line.position(position);
            line.move_to(out, col, row)?;
            out.write_all(&[byte])?;
            line.cursor = Some((col + 1, row));
            if line.cells.len() <= position {
                line.cells.resize(position + 1, b' ');
            }
            line.cells[position] = byte;
        }
    }
    let (col, row) = line.position(new.len());
    for erase in row..rows {
        let first_cell = if erase == row { col } else { 0 };
        let from = usize::from(erase - first) * width + usize::from(first_cell);
        if line.cells.get(from..).is_some_and(|rest| {
            rest.iter()
                .take(width - usize::from(first_cell))
                .any(|&b| b != b' ')
        }) {
            move_cursor(out, first_cell, erase, output.cursor_address)?;
            out.write_all(output.clear_to_end_of_line.unwrap_or(b"\x1b[K"))?;
            line.cursor = None;
        }
    }
    line.move_to(out, col, row)?;
    if let Some(show) = output.show_cursor {
        out.write_all(show)?;
    } else {
        queue!(out, Show)?;
    }
    out.flush()
}

struct CommandPaint<'a> {
    cols: u16,
    first: u16,
    cells: Vec<u8>,
    cursor: Option<(u16, u16)>,
    output: TerminalOutput<'a>,
}

impl CommandPaint<'_> {
    fn position(&self, index: usize) -> (u16, u16) {
        let cols = usize::from(self.cols);
        ((index % cols) as u16, self.first + (index / cols) as u16)
    }

    fn move_to(&self, out: &mut impl Write, col: u16, row: u16) -> io::Result<()> {
        if let Some((current_col, current_row)) = self.cursor
            && current_col < self.cols
            && current_row <= row
        {
            let down = row - current_row;
            let left = current_col.saturating_sub(col);
            if down == 0 && col < current_col && left <= col + 1 && left < 7 {
                out.write_all(&[8; 6][..usize::from(left)])?;
                return Ok(());
            }
            let start = if down != 0 || col < current_col {
                0
            } else {
                current_col
            };
            let cost = if down > 0 {
                2 * usize::from(down)
            } else {
                usize::from(col < current_col)
            };
            if cost + usize::from(col - start) < 7 {
                if down > 0 {
                    for _ in 0..down {
                        out.write_all(b"\r\n")?;
                    }
                } else if col < current_col {
                    out.write_all(b"\r")?;
                }
                let offset = usize::from(row - self.first) * usize::from(self.cols);
                for at in start..col {
                    out.write_all(&[self
                        .cells
                        .get(offset + usize::from(at))
                        .copied()
                        .unwrap_or(b' ')])?;
                }
                return Ok(());
            }
        }
        move_cursor(out, col, row, self.output.cursor_address)
    }
}
