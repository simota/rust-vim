use super::{TerminalOutput, cell_attributes, color_index, move_cursor, terminal_parameters};
use rv_view::{Cell, Frame, Style};
use std::io::{self, Write};

const BUFFER_SIZE: usize = 2047;
const MAX_ESCAPE: usize = 80;

#[derive(Clone, Copy)]
enum Paint<'a> {
    None,
    Move(u16, u16),
    CarriageReturn,
    LineFeed,
    Erase,
    EraseLineEnd,
    InsertRows(u16),
    Cell(&'a Cell),
}

#[derive(Default)]
struct Drawing<'a> {
    bytes: Vec<u8>,
    events: Vec<(usize, Paint<'a>)>,
    flushed: usize,
    cursor_address: Option<&'a [u8]>,
}

impl<'a> Drawing<'a> {
    fn push(&mut self, bytes: &[u8], special: bool, paint: Paint<'a>) {
        if special && self.bytes.len() - self.flushed > BUFFER_SIZE - MAX_ESCAPE {
            self.flushed = self.bytes.len();
        }
        self.bytes.extend_from_slice(bytes);
        self.flushed += (self.bytes.len() - self.flushed) / BUFFER_SIZE * BUFFER_SIZE;
        self.events.push((self.bytes.len(), paint));
    }

    fn position(&mut self, col: u16, row: u16) -> io::Result<()> {
        let mut bytes = Vec::new();
        move_cursor(&mut bytes, col, row, self.cursor_address)?;
        self.push(&bytes, true, Paint::Move(col, row));
        Ok(())
    }

    fn style(&mut self, bytes: &[u8]) {
        if !bytes.is_empty() {
            self.push(bytes, true, Paint::None);
        }
    }

    fn color(&mut self, index: u8, capability: Option<&[u8]>, background: bool) {
        if let Some(format) = capability {
            if let Some(bytes) = terminal_parameters::color_sequence(format, index) {
                self.style(&bytes);
            }
            return;
        }
        let sgr = match index {
            0..=7 => format!("\x1b[{}m", if background { 40 } else { 30 } + index),
            8..=15 => format!("\x1b[{}m", if background { 100 } else { 90 } + index - 8),
            _ => format!("\x1b[{};5;{index}m", if background { 48 } else { 38 }),
        };
        self.style(sgr.as_bytes());
    }

    fn reach(
        &mut self,
        cursor: Option<(u16, u16)>,
        col: u16,
        row: u16,
        cols: u16,
        blank: &'a Cell,
    ) -> io::Result<()> {
        if cursor == Some((col, row)) {
            return Ok(());
        }
        if let Some((last, above)) = cursor.filter(|&(last, above)| last < cols && above <= row)
            && (above < row || last < col)
        {
            let start = if above == row { last } else { 0 };
            // Vim compares the cost of writing through blank cells with an absolute move.
            if usize::from(row - above) * 2 + usize::from(col - start) < 7 {
                for _ in above..row {
                    self.push(b"\r", false, Paint::CarriageReturn);
                    self.push(b"\n", false, Paint::LineFeed);
                }
                for _ in start..col {
                    self.push(b" ", false, Paint::Cell(blank));
                }
                return Ok(());
            }
        }
        self.position(col, row)
    }
}

struct Screen<'a> {
    frame: &'a mut Frame,
    column: u16,
    row: u16,
}

impl Screen<'_> {
    fn line_feed(&mut self) {
        if self.row + 1 < self.frame.dimensions().1 {
            self.row += 1;
        } else {
            self.frame.scroll_rows(1);
        }
    }

    fn apply(&mut self, event: Paint<'_>) {
        let (cols, rows) = self.frame.dimensions();
        match event {
            Paint::None => {}
            Paint::Move(col, row) => {
                self.column = col;
                self.row = row;
            }
            Paint::CarriageReturn => self.column = 0,
            Paint::LineFeed => self.line_feed(),
            Paint::Erase => {
                for row in self.row..rows {
                    let start = if row == self.row {
                        self.column.min(cols - 1)
                    } else {
                        0
                    };
                    for col in start..cols {
                        self.frame.set_cell(col, row, Cell::default());
                    }
                }
            }
            Paint::EraseLineEnd => {
                for col in self.column.min(cols - 1)..cols {
                    self.frame.set_cell(col, self.row, Cell::default());
                }
            }
            Paint::InsertRows(count) => {
                let bottom = rows - 1;
                for row in (count..bottom).rev() {
                    for col in 0..cols {
                        let cell = self.frame.cell(col, row - count).unwrap().clone();
                        self.frame.set_cell(col, row, cell);
                    }
                }
                for row in 0..count {
                    for col in 0..cols {
                        self.frame.set_cell(col, row, Cell::default());
                    }
                }
                self.column = 0;
                self.row = 0;
            }
            Paint::Cell(cell) => {
                if self.column.saturating_add(cell.width) > cols {
                    self.column = 0;
                    self.line_feed();
                }
                self.frame.set_cell(self.column, self.row, cell.clone());
                for offset in 1..cell.width {
                    self.frame
                        .set_cell(self.column + offset, self.row, Cell::new("", 0));
                }
                self.column += cell.width;
            }
        }
    }
}

#[derive(Clone, Copy)]
pub struct CookedQuestionErase {
    display: &'static [u8],
    line: &'static [u8],
    configured: bool,
}

impl CookedQuestionErase {
    pub fn new(display: Option<&[u8]>, line: Option<&[u8]>) -> Option<Self> {
        let configured = display.is_some() || line.is_some();
        let display: &[u8] = match display {
            None | Some(b"\x1b[J") => b"\x1b[J",
            Some(b"\x1b[0J") => b"\x1b[0J",
            Some(b"") => b"",
            Some(_) => return None,
        };
        let line: &[u8] = match line {
            None | Some(b"\x1b[K") => b"\x1b[K",
            Some(b"\x1b[0K") => b"\x1b[0K",
            Some(b"") => b"",
            Some(_) => return None,
        };
        Some(Self {
            display,
            line,
            configured,
        })
    }

    fn message(self) -> (&'static [u8], Paint<'static>) {
        if !self.display.is_empty() {
            (self.display, Paint::Erase)
        } else if !self.line.is_empty() {
            (self.line, Paint::EraseLineEnd)
        } else {
            (b"", Paint::None)
        }
    }
}

fn erase_body_line<'a>(
    drawing: &mut Drawing<'a>,
    origin: (u16, u16),
    cols: u16,
    blank: &'a Cell,
    line: &[u8],
) -> io::Result<()> {
    drawing.position(origin.0, origin.1)?;
    if line.is_empty() {
        for _ in origin.0..cols {
            drawing.push(b" ", false, Paint::Cell(blank));
        }
    } else {
        drawing.push(line, true, Paint::EraseLineEnd);
    }
    Ok(())
}

fn draw_body<'a>(
    drawing: &mut Drawing<'a>,
    body: &'a Frame,
    wraps: &[bool],
    prior: Option<&Frame>,
    blank: &'a Cell,
    question: &CookedQuestion<'_>,
) -> io::Result<()> {
    let (cols, rows) = body.dimensions();
    let mut cursor = None;
    let mut style = Style::Normal;
    let mut numbering = false;
    let colors = question.output.color_count.or(Some(256));
    let reset = question.output.reset_attributes.unwrap_or(b"\x1b[m");
    let bold = question.output.bold_attributes.unwrap_or(b"\x1b[1m");
    let reverse = question.output.reverse_attributes.unwrap_or(b"\x1b[7m");
    let fill_end_of_buffer = !matches!(colors, Some(..=1)) || question.erase.line.is_empty();
    let number_color = match colors {
        Some(..=1) => None,
        Some(8 | 16) => Some(3),
        Some(88) => Some(32),
        Some(..=255) => Some(6),
        _ => Some(130),
    };
    for row in 0..rows - 1 {
        let first = body.cell(0, row).unwrap();
        let end_of_buffer = first.style == Style::EndOfBuffer;
        let fill_end_of_buffer = end_of_buffer && fill_end_of_buffer;
        if end_of_buffer
            && !fill_end_of_buffer
            && prior.is_some_and(|old| (1..cols).any(|col| old.cell(col, row) != Some(blank)))
        {
            if style != Style::Normal || numbering {
                drawing.style(reset);
                style = Style::Normal;
                numbering = false;
            }
            erase_body_line(drawing, (1, row), cols, blank, question.erase.line)?;
            cursor = None;
        }
        for col in 0..cols {
            let cell = body.cell(col, row).unwrap();
            let number = col < question.number_width && !end_of_buffer;
            if cell.width == 0 || (!(number || fill_end_of_buffer) && cell == blank) {
                continue;
            }
            let next_style = if end_of_buffer {
                Style::EndOfBuffer
            } else {
                cell.style
            };
            let style_changed = style != next_style || number != numbering;
            if style_changed && (style != Style::Normal || numbering) {
                drawing.style(reset);
            }
            drawing.reach(cursor, col, row, cols, blank)?;
            if style_changed {
                let attrs = cell_attributes(next_style, colors, question.output.syntax_colors);
                if attrs.bold {
                    drawing.style(bold);
                }
                if attrs.reversed {
                    drawing.style(reverse);
                }
                if !number && let Some(index) = attrs.foreground.and_then(color_index) {
                    drawing.color(index, question.output.foreground_color, false);
                }
                if let Some(index) = attrs.background.and_then(color_index) {
                    drawing.color(index, question.output.background_color, true);
                }
                if number {
                    if let Some(index) = number_color {
                        drawing.color(index, question.output.foreground_color, false);
                    } else {
                        drawing.style(b"\x1b[4m");
                    }
                }
                style = next_style;
                numbering = number;
            }
            let bytes = cell.terminal_bytes();
            drawing.push(&bytes, bytes.len() > 1, Paint::Cell(cell));
            let end = if cell.terminal_cursor_is_uncertain() {
                u16::MAX
            } else {
                col + cell.width
            };
            cursor = Some((end, row));
        }

        let row_end = cursor
            .filter(|&(_, drawn)| drawn == row)
            .map_or(0, |(col, _)| col);
        if !end_of_buffer
            && let Some(prior) = prior
            && let Some(col) = (row_end..cols).find(|&col| prior.cell(col, row) != Some(blank))
        {
            erase_body_line(drawing, (col, row), cols, blank, question.erase.line)?;
            cursor = None;
        }
        if wraps[usize::from(row)]
            && row + 1 < rows - 1
            && cursor.is_some_and(|(_, drawn)| drawn == row)
        {
            let last = body.cell(cols - 1, row).unwrap();
            if last.width == 1 && body.cell(0, row + 1).unwrap().width != 2 {
                if cursor != Some((cols, row)) {
                    drawing.reach(cursor, cols - 1, row, cols, blank)?;
                    let bytes = last.terminal_bytes();
                    drawing.push(&bytes, bytes.len() > 1, Paint::Cell(last));
                }
                let repeated = if last.terminal_bytes().len() == 1 {
                    last
                } else {
                    blank
                };
                drawing.push(&repeated.terminal_bytes(), false, Paint::Cell(repeated));
                cursor = None;
            }
        }
    }
    Ok(())
}

pub struct CookedQuestion<'a> {
    pub origin: (u16, u16),
    pub cells: &'a [Cell],
    pub prefix: CookedQuestionPrefix,
    pub first_body: Option<(&'a Frame, &'a [bool])>,
    pub number_width: u16,
    pub erase: CookedQuestionErase,
    pub output: TerminalOutput<'a>,
    pub leading_resets: &'a [Vec<u8>],
    pub highlight_search: bool,
}

impl TerminalOutput<'_> {
    pub fn supports_cooked_confirmation(self, leading_resets: &[Vec<u8>]) -> bool {
        self.cursor_address.is_none_or(|address| {
            let template = address
                .strip_prefix(b"\x1b[?12l")
                .or_else(|| address.strip_prefix(b"\x1b[?12h"))
                .unwrap_or(address);
            matches!(
                template,
                b"\x1b[%i%p1%d;%p2%dH" | b"\x1b[%i%p1%02d;%p2%03dH"
            )
        }) && [
            self.reset_attributes,
            self.bold_attributes,
            self.reverse_attributes,
        ]
        .into_iter()
        .flatten()
        .all(is_sgr_sequence)
            && [self.hide_cursor, self.show_cursor]
                .into_iter()
                .flatten()
                .all(is_cursor_visibility_sequence)
            && [self.foreground_color, self.background_color]
                .into_iter()
                .flatten()
                .all(is_palette_sequence)
            && leading_resets.iter().all(|reset| is_sgr_sequence(reset))
    }
}

fn is_palette_sequence(format: &[u8]) -> bool {
    // The cooked body uses ANSI colors and the extended LineNr palette entries.
    (0..16).chain([32, 130]).all(|index| {
        terminal_parameters::color_sequence(format, index)
            .is_some_and(|bytes| is_sgr_sequence(&bytes))
    })
}

fn is_sgr_sequence(mut bytes: &[u8]) -> bool {
    while !bytes.is_empty() {
        let Some(parameters) = bytes.strip_prefix(b"\x1b[") else {
            return false;
        };
        let Some(end) = parameters.iter().position(|&byte| byte == b'm') else {
            return false;
        };
        if !parameters[..end]
            .iter()
            .all(|byte| byte.is_ascii_digit() || *byte == b';')
        {
            return false;
        }
        bytes = &parameters[end + 1..];
    }
    true
}

fn is_cursor_visibility_sequence(bytes: &[u8]) -> bool {
    bytes.len().is_multiple_of(6)
        && bytes.chunks_exact(6).all(|code| {
            matches!(
                code,
                b"\x1b[?25h" | b"\x1b[?25l" | b"\x1b[?12h" | b"\x1b[?12l"
            )
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CookedQuestionPrefix {
    None,
    Print,
    ReadReport,
    ReadReportAndPrint,
}

/// Draw the first cooked xterm question between flushed and pending body output.
pub fn draw_buffered_startup_question(
    out: &mut impl Write,
    body: &Frame,
    wraps: &[bool],
    restored_rows: u16,
    display: &mut Frame,
    question: CookedQuestion<'_>,
) -> io::Result<bool> {
    let (cols, rows) = body.dimensions();
    if cols == 0 || rows < 2 {
        return Ok(false);
    }
    let output = question.output;
    let mut drawing = Drawing {
        cursor_address: output.cursor_address,
        ..Default::default()
    };
    let hide = output.hide_cursor.unwrap_or(b"\x1b[?25l");
    let show = output.show_cursor.unwrap_or(b"\x1b[?25h");
    let has_report = matches!(
        question.prefix,
        CookedQuestionPrefix::ReadReport | CookedQuestionPrefix::ReadReportAndPrint
    );
    let (message_erase, erase_event) = question.erase.message();
    if !has_report {
        for reset in question.leading_resets {
            drawing.style(reset);
        }
    }
    if !has_report && !hide.is_empty() {
        drawing.push(hide, true, Paint::None);
    }
    if !message_erase.is_empty()
        && matches!(
            question.prefix,
            CookedQuestionPrefix::Print | CookedQuestionPrefix::ReadReportAndPrint
        )
    {
        drawing.push(message_erase, true, erase_event);
    }
    if restored_rows != 0 {
        drawing.push(
            format!("\x1b[1;{}r", rows - 1).as_bytes(),
            true,
            Paint::None,
        );
        drawing.position(0, 0)?;
        drawing.push(
            format!("\x1b[{restored_rows}L").as_bytes(),
            true,
            Paint::InsertRows(restored_rows),
        );
        drawing.push(format!("\x1b[1;{rows}r").as_bytes(), true, Paint::None);
    }

    let blank = Cell::default();
    let prior = if let Some((first, wraps)) = question.first_body {
        draw_body(&mut drawing, first, wraps, None, &blank, &question)?;
        Some(first)
    } else {
        None
    };
    draw_body(&mut drawing, body, wraps, prior, &blank, &question)?;
    if !message_erase.is_empty() {
        drawing.push(message_erase, true, erase_event);
    }
    if drawing.flushed == 0
        && question.first_body.is_none()
        && question.prefix != CookedQuestionPrefix::ReadReport
        && output.color_count.is_none()
        && !question.erase.configured
        && output.hide_cursor.is_none()
        && output.show_cursor.is_none()
        && output.cursor_address.is_none()
        && output.reset_attributes.is_none()
        && output.bold_attributes.is_none()
        && output.reverse_attributes.is_none()
        && output.foreground_color.is_none()
        && output.background_color.is_none()
        && question.leading_resets.is_empty()
        && !question.highlight_search
    {
        return Ok(false);
    }

    let (before, after) = drawing.bytes.split_at(drawing.flushed);
    if has_report {
        for reset in question.leading_resets {
            out.write_all(reset)?;
        }
        // The read report consumes the initial hide sequence before the body is buffered.
        out.write_all(hide)?;
    }
    if question.prefix == CookedQuestionPrefix::ReadReport {
        out.write_all(message_erase)?;
    }
    out.write_all(before)?;
    out.flush()?;
    for cell in question.cells {
        out.write_all(cell.text.as_bytes())?;
    }
    out.write_all(after)?;
    if !has_report {
        out.write_all(message_erase)?;
    }
    let question_len: usize = question.cells.iter().map(|cell| cell.text.len()).sum();
    let column = question_len.min(usize::from(cols - 1)) as u16;
    move_cursor(out, column, rows - 1, output.cursor_address)?;
    out.write_all(show)?;
    out.flush()?;

    let mut screen = Screen {
        frame: display,
        column: question.origin.0,
        row: question.origin.1,
    };
    if question.prefix == CookedQuestionPrefix::ReadReport {
        screen.apply(erase_event);
    }
    let mut events = drawing.events.into_iter().peekable();
    while events
        .peek()
        .is_some_and(|&(end, _)| end <= drawing.flushed)
    {
        screen.apply(events.next().unwrap().1);
    }
    for cell in question.cells {
        screen.apply(Paint::Cell(cell));
    }
    for (_, event) in events {
        screen.apply(event);
    }
    if !has_report {
        screen.apply(erase_event);
    }
    display.clear_terminal_scrolls();
    display.set_cursor(Some((column, rows - 1)));
    Ok(true)
}
