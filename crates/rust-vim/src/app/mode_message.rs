use rv_engine::Editor;
use rv_tui::TerminalOutput;
use rv_view::{Cell, Frame};
use std::{
    borrow::Cow,
    io::{self, Write},
    ops::Range,
};

#[derive(Default)]
pub(super) struct ModeMessage {
    scrolled: Option<Cow<'static, str>>,
    opened_line: Option<OpenedLine>,
}

struct OpenedLine {
    region: Range<u16>,
    body: (rv_engine::WindowId, rv_engine::BufferId),
    viewport: (usize, usize),
    lines: usize,
}

impl ModeMessage {
    pub(super) fn enter(
        &mut self,
        out: &mut impl Write,
        editor: &Editor,
        previous: Option<&mut Frame>,
        opened_line: bool,
    ) -> io::Result<()> {
        let (cols, rows) = editor.dimensions();
        if self.scrolled.is_some()
            || editor.presentation_message().is_some()
            || editor.readonly_messages_active()
            || editor.history_output().is_some()
            || editor.command_line().is_some()
        {
            return Ok(());
        }
        if let Some(previous) = previous.filter(|frame| frame.dimensions() == (cols, rows))
            && let Some(text) = scrolling_message(editor)
        {
            rv_tui::announce_scrolling_mode(
                out,
                &text,
                (cols, rows),
                super::terminal_output(editor),
            )?;
            clear_row(previous, 0);
            if opened_line {
                let mut frame = Frame::new(cols, rows);
                rv_view::render(editor, &mut frame);
                let body_end = rows - 1 - editor.status_line_rows();
                if let Some((_, row)) = frame.cursor()
                    && row > 0
                    && row + 1 < body_end.saturating_sub(2)
                {
                    self.opened_line = Some(OpenedLine {
                        region: row..body_end,
                        body: body_id(editor),
                        viewport: editor.presentation_viewport(),
                        lines: editor.buffer().line_count(),
                    });
                }
            }
            for (col, byte) in text.bytes().take(usize::from(cols)).enumerate() {
                previous.set_cell(col as u16, rows - 1, Cell::new(char::from(byte), 1));
            }
        }
        Ok(())
    }

    pub(super) fn draw(
        &mut self,
        out: &mut impl Write,
        editor: &Editor,
        previous: &mut Option<Frame>,
        frame: &mut Frame,
        output: TerminalOutput<'_>,
    ) -> io::Result<()> {
        let (cols, rows) = frame.dimensions();
        let mut scroll = scrolling_message(editor).filter(|text| {
            text.bytes()
                .take(usize::from(cols))
                .enumerate()
                .all(|(col, byte)| {
                    frame
                        .cell(col as u16, rows - 1)
                        .is_some_and(|cell| cell.text.as_bytes() == [byte])
                })
        });
        if let Some(previous_message) = &self.scrolled {
            if let Some(old) = previous
                .as_mut()
                .filter(|old| old.dimensions() == (cols, rows))
            {
                if editor.insert_escape_preview() {
                    // The temporary Escape preview leaves the announcement and
                    // the visible cursor at the positions from before Escape.
                    for col in 0..cols {
                        frame.set_cell(col, rows - 1, old.cell(col, rows - 1).unwrap().clone());
                    }
                    frame.set_cursor(old.cursor());
                    scroll = Some(previous_message.clone());
                }
                rv_tui::restore_mode_scroll(out, rows, scroll.is_none(), output)?;
                clear_row(old, 0);
                if scroll.is_none() {
                    clear_row(old, rows - 1);
                }
            } else {
                *previous = None;
            }
        }
        if let Some(opened) = self.opened_line.take()
            && opened.body == body_id(editor)
            && opened.viewport == editor.presentation_viewport()
            && opened.lines == editor.buffer().line_count()
            && opened.region.end == rows.saturating_sub(1 + editor.status_line_rows())
            && let Some(old) = previous
                .as_mut()
                .filter(|old| old.dimensions() == (cols, rows))
        {
            // Match the terminal's inserted row in the old screen before
            // comparing it to the new body. Keep the mode footer in place.
            rv_tui::insert_body_row(out, opened.region.clone(), rows, output)?;
            old.scroll_region(opened.region, -1);
        }
        if let Some(text) = &scroll {
            rv_tui::draw_with_mode_scroll(out, previous.as_ref(), frame, text, output)?;
        } else {
            rv_tui::draw_with_terminal_output(out, previous.as_ref(), frame, output)?;
        }
        self.scrolled = scroll;
        Ok(())
    }
}

pub(super) fn body_id(editor: &Editor) -> (rv_engine::WindowId, rv_engine::BufferId) {
    let active = editor.active_window_id();
    (
        active,
        editor.window(active).expect("active window").buffer_id(),
    )
}

fn scrolling_message(editor: &Editor) -> Option<Cow<'static, str>> {
    let (cols, rows) = editor.dimensions();
    if rows < 3 || cols == 0 {
        return None;
    }
    let cols = usize::from(cols);
    rv_view::mode_message(editor)
        .filter(|text| (cols..cols * 2).contains(&text.len()) && text.is_ascii())
}

fn clear_row(frame: &mut Frame, row: u16) {
    for col in 0..frame.dimensions().0 {
        frame.set_cell(col, row, Cell::default());
    }
}
