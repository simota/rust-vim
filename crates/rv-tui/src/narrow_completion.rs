use super::{
    TerminalOutput, append_narrow_command_line, cell_attributes, finish_style, move_cursor,
    restore_mode_scroll, write_cell_attributes,
};
use crossterm::{
    cursor::{Hide, Show},
    queue,
};
use rv_view::{Frame, Style};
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
    draw_completion(
        out,
        (cols, rows),
        (old, old_rows),
        (new, new_rows),
        output,
        None,
        None,
    )
}

/// What occupied the menu row before processing this completion.
pub enum WildmenuBefore<'a> {
    New,
    Listing,
    ListedStage,
    Status(&'a Frame),
    Menu(&'a Frame),
}

pub fn draw_narrow_wildmenu(
    out: &mut impl Write,
    frame: &Frame,
    previous: WildmenuBefore<'_>,
    (before, old_rows): (&str, u16),
    (after, new_rows): (&str, u16),
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    let (cols, rows) = frame.dimensions();
    let row = rows - new_rows - 1;
    let mut starting_cursor = None;
    let replay_rows = if !matches!(
        previous,
        WildmenuBefore::Menu(_) | WildmenuBefore::ListedStage
    ) {
        // Vim expands once, restores the original input, and opens the menu.
        draw_narrow_completion(
            out,
            (cols, rows),
            (before, old_rows),
            (after, new_rows),
            output,
        )?;
        let reverse_rows = new_rows.max(((after.len() + 3) / usize::from(cols) + 1) as u16);
        draw_narrow_completion(
            out,
            (cols, rows),
            (after, new_rows),
            (before, reverse_rows),
            output,
        )?;
        if reverse_rows == 1 {
            if matches!(previous, WildmenuBefore::Listing) {
                out.write_all(b"\r\n")?;
                move_cursor(out, 0, row, output.cursor_address)?;
                write_menu_cells(out, frame, row, 0..cols, true, output)?;
                move_cursor(out, 0, rows - 1, output.cursor_address)?;
                starting_cursor = Some((0, rows - 1));
            } else if let WildmenuBefore::Status(old) = previous {
                starting_cursor = MenuRedraw {
                    frame,
                    previous: Some((old, row)),
                    row,
                    opens_after_listing: false,
                }
                .draw(out, row, true, output)?;
            } else {
                move_cursor(out, 0, row, output.cursor_address)?;
                write_menu_cells(out, frame, row, 0..cols, true, output)?;
                starting_cursor = Some((cols, row));
            }
            old_rows
        } else {
            let width = usize::from(cols);
            let wraps = before.len() >= width;
            if wraps {
                move_cursor(out, 0, rows - reverse_rows, output.cursor_address)?;
            } else {
                out.write_all(b"\r")?;
            }
            write_menu_cells(out, frame, row, 0..cols, true, output)?;
            // Making room for the scrolled menu advances the command by one logical row.
            let replay_rows = reverse_rows - 1;
            if wraps {
                for (row, part) in (rows - replay_rows..).zip(before.as_bytes().chunks(width)) {
                    move_cursor(out, 0, row, output.cursor_address)?;
                    out.write_all(part)?;
                }
                if before.len().is_multiple_of(width) {
                    let cursor = rows - replay_rows + (before.len() / width) as u16;
                    move_cursor(out, 0, cursor, output.cursor_address)?;
                }
            } else {
                append_narrow_command_line(
                    out,
                    (cols, rows - replay_rows + 1),
                    0,
                    before.as_bytes(),
                    true,
                    output,
                )?;
            }
            replay_rows
        }
    } else {
        old_rows
    };
    draw_completion(
        out,
        (cols, rows),
        (before, replay_rows),
        (after, new_rows),
        output,
        Some(MenuRedraw {
            frame,
            previous: match previous {
                WildmenuBefore::Menu(old) => Some((old, rows - old_rows - 1)),
                _ => None,
            },
            row,
            opens_after_listing: matches!(previous, WildmenuBefore::ListedStage),
        }),
        starting_cursor,
    )
}

/// Restore the real status line before putting back the scrolled body row.
pub fn restore_narrow_status_line(
    out: &mut impl Write,
    frame: &Frame,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    let (cols, rows) = frame.dimensions();
    let row = rows - 2;
    move_cursor(out, 0, row, output.cursor_address)?;
    write_menu_cells(out, frame, row, 0..cols, false, output)?;
    restore_mode_scroll(out, rows, true, output)
}

struct MenuRedraw<'a> {
    frame: &'a Frame,
    previous: Option<(&'a Frame, u16)>,
    row: u16,
    opens_after_listing: bool,
}

impl MenuRedraw<'_> {
    fn draw(
        self,
        out: &mut impl Write,
        paint_row: u16,
        unselected: bool,
        output: TerminalOutput<'_>,
    ) -> io::Result<Option<(u16, u16)>> {
        let cols = self.frame.dimensions().0;
        let unselected_attrs =
            cell_attributes(Style::WildMenu, output.color_count, output.syntax_colors);
        let changed = |col| {
            let cell = self.frame.cell(col, self.row).unwrap();
            match self.previous {
                Some((old, row)) if unselected => {
                    let old = old.cell(col, row).unwrap();
                    old.text != cell.text
                        || old.width != cell.width
                        || old.native_codepoint != cell.native_codepoint
                        || cell_attributes(old.style, output.color_count, output.syntax_colors)
                            != unselected_attrs
                }
                Some((old, row)) => old.cell(col, row) != Some(cell),
                None => cell.style == Style::Search,
            }
        };
        let Some(start) = (0..cols).find(|&col| changed(col)) else {
            return Ok(None);
        };
        let last = (start..cols).rfind(|&col| changed(col)).unwrap();
        let (before, row) = self.previous.unwrap_or((self.frame, self.row));
        // Repaint the adjacent cell when the old glyph can have bold pixels
        // extending into it. An untouched trailing space must remain untouched.
        let extend = before.cell(last, row).is_some_and(|cell| cell.text != " ");
        let inside_wide_cell = unselected
            && [before.cell(start, row), self.frame.cell(start, self.row)]
                .into_iter()
                .flatten()
                .any(|cell| cell.width == 0);
        let range = start.saturating_sub(u16::from(inside_wide_cell))
            ..(last + 1 + u16::from(extend)).min(cols);
        move_cursor(out, range.start, paint_row, output.cursor_address)?;
        let end = range.end;
        write_menu_cells(out, self.frame, self.row, range, unselected, output)?;
        Ok(Some((end, paint_row)))
    }
}

fn write_menu_cells(
    out: &mut impl Write,
    frame: &Frame,
    row: u16,
    columns: std::ops::Range<u16>,
    unselected: bool,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    let mut active = cell_attributes(Style::Normal, output.color_count, output.syntax_colors);
    for col in columns {
        let cell = frame.cell(col, row).unwrap();
        if cell.width == 0 {
            continue;
        }
        let style = if unselected {
            Style::WildMenu
        } else {
            cell.style
        };
        let next = cell_attributes(style, output.color_count, output.syntax_colors);
        if next != active {
            finish_style(out, &active, output.reset_attributes)?;
            write_cell_attributes(out, &next, output)?;
            active = next;
        }
        out.write_all(&cell.terminal_bytes())?;
    }
    finish_style(out, &active, output.reset_attributes)
}

fn draw_completion(
    out: &mut impl Write,
    (cols, rows): (u16, u16),
    (old, old_rows): (&str, u16),
    (new, new_rows): (&str, u16),
    output: TerminalOutput<'_>,
    menu: Option<MenuRedraw<'_>>,
    starting_cursor: Option<(u16, u16)>,
) -> io::Result<()> {
    let width = usize::from(cols);
    let old_first = rows - old_rows;
    let mut line = CommandPaint {
        cols,
        first: old_first,
        cells: old.bytes().chain(b"...".iter().copied()).collect(),
        cursor: Some(starting_cursor.unwrap_or((
            (old.len() % width) as u16,
            old_first + (old.len() / width) as u16,
        ))),
        output,
    };
    for position in old.len()..line.cells.len() {
        let (col, row) = line.position_for_write(out, position, rows)?;
        line.move_to(out, col, row)?;
        out.write_all(b".")?;
        line.cursor = Some((col + 1, row));
    }

    if let Some(menu) = menu {
        if menu.opens_after_listing {
            let menu_row = line.first.min(rows - 2);
            if line.first == rows - 1 {
                out.write_all(b"\r\n")?;
            }
            move_cursor(out, 0, menu_row, output.cursor_address)?;
            write_menu_cells(out, menu.frame, menu.row, 0..cols, true, output)?;
            menu.draw(out, menu_row, false, output)?;
            line.first = menu_row + 1;
            line.cells.clear();
            line.cursor = None;
        } else if let Some(cursor) = menu.draw(out, line.first - 1, false, output)? {
            line.cursor = Some(cursor);
        }
    }

    if let Some(hide) = output.hide_cursor {
        out.write_all(hide)?;
    } else {
        queue!(out, Hide)?;
    }
    for (position, byte) in new.bytes().enumerate() {
        let (col, row) = line.position_for_write(out, position, rows)?;
        if line.cells.get(position).copied().unwrap_or(b' ') != byte {
            line.move_to(out, col, row)?;
            out.write_all(&[byte])?;
            line.cursor = Some((col + 1, row));
            if line.cells.len() <= position {
                line.cells.resize(position + 1, b' ');
            }
            line.cells[position] = byte;
        }
    }
    debug_assert_eq!(line.first, rows - new_rows);
    let (col, row) = line.position(new.len());
    for erase in row..rows {
        let first_cell = if erase == row { col } else { 0 };
        let from = usize::from(erase - line.first) * width + usize::from(first_cell);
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

    fn position_for_write(
        &mut self,
        out: &mut impl Write,
        index: usize,
        rows: u16,
    ) -> io::Result<(u16, u16)> {
        let (col, row) = self.position(index);
        if row == rows - 1 && col == self.cols - 1 {
            out.write_all(b"\r\n")?;
            self.first -= 1;
            self.cursor = None;
            return Ok((col, row - 1));
        }
        Ok((col, row))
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
