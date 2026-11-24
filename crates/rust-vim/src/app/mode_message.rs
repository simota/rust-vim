use rv_engine::Editor;
use rv_tui::TerminalOutput;
use rv_view::{Cell, Frame};
use std::{
    borrow::Cow,
    io::{self, Write},
};

#[derive(Default)]
pub(super) struct ModeMessage {
    scrolled: Option<Cow<'static, str>>,
}

impl ModeMessage {
    pub(super) fn enter(
        &self,
        out: &mut impl Write,
        editor: &Editor,
        previous: Option<&mut Frame>,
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
        if let Some(text) = &scroll {
            rv_tui::draw_with_mode_scroll(out, previous.as_ref(), frame, text, output)?;
        } else {
            rv_tui::draw_with_terminal_output(out, previous.as_ref(), frame, output)?;
        }
        self.scrolled = scroll;
        Ok(())
    }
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
