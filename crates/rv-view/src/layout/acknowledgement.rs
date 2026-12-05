use crate::{Cell, Frame, Style, history_cell, put_history_cell};
use rv_engine::{
    Ambiwidth, Editor, HistoryOutput, HistoryReplayChunk, HistoryScreenChange, MessageHighlight,
};
use std::rc::Weak;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Default)]
pub(super) struct Screen {
    identity: Weak<()>,
    frame: Option<Frame>,
    seen: usize,
    prompt: String,
    more: bool,
}
fn clip(previous: &Frame, cols: u16, rows: u16) -> Frame {
    let mut frame = Frame::new(cols, rows);
    frame.set_preserve_on_resize(
        previous.preserve_on_resize() || previous.dimensions() != (cols, rows),
    );
    for y in 0..rows.min(previous.dimensions().1) {
        for x in 0..cols.min(previous.dimensions().0) {
            frame.set_cell(x, y, previous.cell(x, y).unwrap().clone());
        }
    }
    frame.set_cursor(
        previous
            .cursor()
            .filter(|_| cols > 0 && rows > 0)
            .map(|(x, y)| (x.min(cols - 1), y.min(rows - 1))),
    );
    if previous.cursor_pending_wrap()
        && (cols, rows) == previous.dimensions()
        && let Some((_, row)) = frame.cursor()
    {
        frame.set_pending_wrap_cursor(row);
    }
    frame
}
fn clear_last(frame: &mut Frame) {
    let (cols, rows) = frame.dimensions();
    if rows > 0 {
        for x in 0..cols {
            frame.set_cell(x, rows - 1, Cell::default());
        }
    }
}
fn prompt(frame: &mut Frame, text: &str, previous: &str) {
    let (cols, rows) = frame.dimensions();
    if rows == 0 || cols == 0 {
        return;
    }
    let mut last = None;
    for (x, ch) in text.chars().enumerate().take(usize::from(cols)) {
        if previous.as_bytes().get(x) != Some(&(ch as u8)) {
            let mut cell = Cell::new(ch.to_string(), 1);
            // Vim draws the hit-enter and more prompts in MoreMsg.
            cell.style = Style::MessagePrompt;
            frame.set_cell(x as u16, rows - 1, cell);
            last = Some(x + 1);
        }
    }
    if let Some(last) = last {
        if last == usize::from(cols) {
            frame.set_pending_wrap_cursor(rows - 1);
        } else {
            frame.set_cursor(Some((last as u16, rows - 1)));
        }
    }
}

fn replay_line(
    frame: &mut Frame,
    mut row: u16,
    column: usize,
    line: &str,
    ambiwidth: Ambiwidth,
    highlights: &[MessageHighlight],
) {
    let (cols, rows) = frame.dimensions();
    let bottom = rows.saturating_sub(1);
    let mut col = (column % usize::from(cols).max(1)) as u16;
    let mut glyphs = line.grapheme_indices(true);
    let line_style = crate::message_line_style(line);
    if column >= usize::from(cols) {
        glyphs.next();
        row = row.saturating_add(1);
        col = 0;
    }
    // The next saved line overwrites only the cells it paints, including
    // when this line wraps into its row at the current width.
    for (byte, glyph) in glyphs {
        let cells = ambiwidth.width(glyph) as u16;
        if row >= bottom || cols == 0 {
            break;
        }
        if cells == 0 {
            continue;
        }
        if cells > cols - col {
            if col < cols {
                let mut edge = Cell::new(">", 1);
                edge.style = Style::EndOfBuffer;
                overlay_history_cell(frame, col, row, edge);
            }
            row += 1;
            col = 0;
        }
        if row >= bottom || cells > cols {
            continue;
        }
        overlay_history_cell(
            frame,
            col,
            row,
            history_cell(glyph, cells, byte, highlights, line_style),
        );
        col += cells;
    }
}

fn replay_row(
    frame: &mut Frame,
    row: u16,
    line: &str,
    chunks: Option<&[(usize, String)]>,
    ambiwidth: Ambiwidth,
    highlights: &[MessageHighlight],
) {
    if let Some(chunks) = chunks {
        for (col, text) in chunks {
            replay_line(frame, row, *col, text, ambiwidth, &[]);
        }
    } else {
        replay_line(frame, row, 0, line, ambiwidth, highlights);
    }
}

fn replay_positioned_row(
    frame: &mut Frame,
    row: u16,
    chunks: &[HistoryReplayChunk],
    ambiwidth: Ambiwidth,
) {
    for chunk in chunks {
        replay_line(
            frame,
            row,
            usize::from(chunk.column),
            &chunk.text,
            ambiwidth,
            &chunk.highlights,
        );
    }
}

fn overlay_history_cell(frame: &mut Frame, col: u16, row: u16, cell: Cell) {
    let is_continuation = |cell: &Cell| cell.width == 0 && cell.text.is_empty();
    let mut first = col;
    while first > 0 && frame.cell(first, row).is_some_and(is_continuation) {
        first -= 1;
    }
    for x in first..col {
        frame.set_cell(x, row, Cell::default());
    }
    let mut end = col + cell.width;
    while frame.cell(end, row).is_some_and(is_continuation) {
        frame.set_cell(end, row, Cell::default());
        end += 1;
    }
    put_history_cell(frame, col, row, cell);
}
impl Screen {
    pub(super) fn paint(
        &mut self,
        output: Option<&HistoryOutput>,
        frame: &mut Frame,
        ambiwidth: Ambiwidth,
    ) {
        let Some(output) = output else {
            *self = Self::default();
            return;
        };
        let identity = output.display_identity();
        if self.identity.ptr_eq(&identity)
            && let Some(previous) = &self.frame
        {
            if !output.screen_changes().is_empty() {
                *frame = previous.clone();
                frame.clear_terminal_scrolls();
                for change in &output.screen_changes()[self.seen..] {
                    match change {
                        HistoryScreenChange::Resize { cols, rows, more } => {
                            *frame = clip(frame, *cols, *rows);
                            if *more {
                                let text = "-- More -- SPACE/d/j: screen/page/line down, b/u/k: up, q: quit ";
                                prompt(frame, text, &self.prompt);
                                self.prompt = text.into();
                            }
                        }
                        HistoryScreenChange::Forward {
                            lines,
                            highlights,
                            positioned,
                            prompt: text,
                            ..
                        } => {
                            clear_last(frame);
                            for chunks in positioned {
                                frame.scroll_rows(1);
                                if frame.dimensions().1 >= 2 {
                                    let row = frame.dimensions().1 - 2;
                                    replay_positioned_row(frame, row, chunks, ambiwidth);
                                }
                            }
                            for (index, line) in lines.iter().enumerate() {
                                frame.scroll_rows(1);
                                if frame.dimensions().1 >= 2 {
                                    super::super::render_highlighted_history_line(
                                        frame,
                                        frame.dimensions().1 - 2,
                                        line,
                                        ambiwidth,
                                        highlights.get(&index).map_or(&[], Vec::as_slice),
                                    );
                                }
                            }
                            prompt(frame, text, "");
                            self.prompt = (*text).into();
                        }
                        HistoryScreenChange::Backward {
                            lines,
                            highlights,
                            chunks,
                            positioned,
                            insert,
                            moved,
                        } => {
                            if *moved {
                                if *insert {
                                    frame.scroll_rows(-1);
                                    if let Some(first) = positioned.first() {
                                        replay_positioned_row(frame, 0, first, ambiwidth);
                                    } else {
                                        replay_row(
                                            frame,
                                            0,
                                            &lines[0],
                                            chunks.get(&0).map(Vec::as_slice),
                                            ambiwidth,
                                            highlights.get(&0).map_or(&[], Vec::as_slice),
                                        );
                                    }
                                } else {
                                    *frame = Frame::new(frame.dimensions().0, frame.dimensions().1);
                                    frame.set_preserve_on_resize(true);
                                    for (y, chunks) in positioned.iter().enumerate() {
                                        replay_positioned_row(frame, y as u16, chunks, ambiwidth);
                                    }
                                    for (y, line) in lines.iter().enumerate() {
                                        replay_row(
                                            frame,
                                            y as u16,
                                            line,
                                            chunks.get(&y).map(Vec::as_slice),
                                            ambiwidth,
                                            highlights.get(&y).map_or(&[], Vec::as_slice),
                                        );
                                    }
                                }
                            }
                            clear_last(frame);
                            prompt(frame, "-- More --", "");
                            self.prompt = "-- More --".into();
                        }
                        HistoryScreenChange::Replace {
                            rows_back,
                            lines,
                            highlights,
                        } => {
                            let first =
                                usize::from(frame.dimensions().1).saturating_sub(1 + rows_back);
                            for (offset, line) in lines.iter().enumerate() {
                                let row = first + offset;
                                if row < usize::from(frame.dimensions().1.saturating_sub(1)) {
                                    super::super::render_highlighted_history_line(
                                        frame,
                                        row as u16,
                                        line,
                                        ambiwidth,
                                        highlights.get(&offset).map_or(&[], Vec::as_slice),
                                    );
                                }
                            }
                        }
                        HistoryScreenChange::Prompt { text, clear } => {
                            if *clear {
                                clear_last(frame);
                                prompt(frame, text, "");
                            } else {
                                prompt(frame, text, &self.prompt);
                            }
                            self.prompt = (*text).into();
                        }
                    }
                }
            } else if !output.more() && !self.more {
                *frame = clip(previous, frame.dimensions().0, frame.dimensions().1);
            }
        }
        self.more = output.more();
        self.identity = identity;
        self.seen = output.screen_changes().len();
        let text = output.prompt();
        self.prompt = text[..text.len().min(usize::from(frame.dimensions().0))].into();
        self.frame = Some(frame.clone());
    }
}

/// Message output scrolls the cells already visible before option updates.
#[derive(Default)]
pub(super) struct Background {
    previous: Option<Frame>,
    initial: Option<Frame>,
    identity: Weak<()>,
    terminal_screen: bool,
}
impl Background {
    pub(super) fn paint(&mut self, editor: &Editor, frame: &mut Frame, terminal: Option<&Frame>) {
        let Some(output) = editor.history_output() else {
            self.initial = None;
            self.identity = Weak::new();
            self.terminal_screen = false;
            return;
        };
        let identity = output.display_identity();
        if !self.identity.ptr_eq(&identity) {
            self.terminal_screen = terminal.is_some();
            self.initial = terminal
                .or_else(|| self.previous.as_ref().filter(|_| output.uses_cached_body()))
                .cloned();
            self.identity = identity;
        }
        if !self.terminal_screen && !output.uses_cached_body() {
            self.initial = None;
            self.identity = Weak::new();
        }
        if let Some(initial) = &self.initial
            && initial.dimensions() == frame.dimensions()
        {
            let (cols, rows) = frame.dimensions();
            for y in 0..rows.saturating_sub(1) {
                for x in 0..cols {
                    frame.set_cell(x, y, initial.cell(x, y).unwrap().clone());
                }
            }
        }
    }
    pub(super) fn remember(&mut self, frame: &Frame) {
        frame.store_in(&mut self.previous);
    }
}
