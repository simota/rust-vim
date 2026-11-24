use rv_engine::{Editor, Key, Mode};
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
    pager: Option<ModePager>,
    command_body: Option<CommandBody>,
}

struct CommandBody {
    logical: Frame,
    first_draw: bool,
}

struct ModePager {
    lines_left: usize,
    waiting: bool,
    help: bool,
}

pub(super) enum PagerResponse {
    Wait,
    Continue,
    Quit { command_line: bool },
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
            self.pager = editor.message_paging_enabled().then(|| ModePager {
                // The initial announcement uses one line of the message page.
                lines_left: usize::from(rows.saturating_sub(2)),
                waiting: false,
                help: false,
            });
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
        idle: bool,
    ) -> io::Result<()> {
        let (cols, rows) = frame.dimensions();
        if let Some(pager) = self.pager.as_mut().filter(|pager| pager.waiting) {
            // A resize at More preserves the terminal's clipped screen and
            // extends the prompt with the help text on the new last row.
            let prefix = rv_engine::more_prompt(false).len() as u16;
            rv_tui::draw_mode_pager_prompt(
                out,
                (cols, rows),
                Some((rv_engine::more_prompt(true), prefix)),
                None,
                output,
            )?;
            pager.help = true;
            *previous = None;
            self.scrolled = None;
            return Ok(());
        }
        if let Some(body) = &mut self.command_body {
            if body.logical.dimensions() == (cols, rows) && previous.is_some() {
                if editor.command_line().is_some() {
                    let mut command = body.logical.clone();
                    command.scroll_region(0..rows, 1);
                    if body.first_draw {
                        *previous = Some(command.clone());
                        body.first_draw = false;
                    }
                    let first =
                        usize::from(rows).saturating_sub(editor.command_line_display_rows());
                    for row in first as u16..rows {
                        for col in 0..cols {
                            command.set_cell(col, row, frame.cell(col, row).unwrap().clone());
                        }
                    }
                    command.set_cursor(frame.cursor());
                    if frame.cursor_pending_wrap()
                        && let Some((_, row)) = frame.cursor()
                    {
                        command.set_pending_wrap_cursor(row);
                    }
                    rv_tui::draw_with_terminal_output(out, previous.as_ref(), &command, output)?;
                    *frame = command;
                    *previous = Some(frame.clone());
                    return Ok(());
                }
                rv_tui::restore_mode_scroll(out, rows, true, output)?;
                clear_row(&mut body.logical, 0);
                clear_row(&mut body.logical, rows - 1);
                *previous = Some(body.logical.clone());
            } else {
                *previous = None;
            }
            self.command_body = None;
            self.scrolled = None;
        }
        let updates_body = self.pager.is_some() && previous.as_ref() != Some(frame);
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
        if scroll.is_none() || editor.mode() != Mode::Insert || !editor.message_paging_enabled() {
            self.pager = None;
        } else if idle
            && updates_body
            && !editor.insert_escape_preview()
            && let Some(pager) = self.pager.as_mut()
        {
            // The body update and the ensuing command-row redraw both display
            // the mode on Vim's message page.
            pager.lines_left = pager.lines_left.saturating_sub(2);
            if pager.lines_left == 0 {
                pager.waiting = true;
                pager.help = false;
                rv_tui::draw_mode_pager_prompt(
                    out,
                    (cols, rows),
                    Some((rv_engine::more_prompt(false), 0)),
                    None,
                    output,
                )?;
            }
        }
        self.scrolled = scroll;
        *previous = Some(frame.clone());
        Ok(())
    }

    pub(super) fn waiting(&self) -> bool {
        self.pager.as_ref().is_some_and(|pager| pager.waiting)
    }

    pub(super) fn respond(
        &mut self,
        out: &mut impl Write,
        editor: &Editor,
        frame: &Frame,
        key: Key,
    ) -> io::Result<PagerResponse> {
        let pager = self.pager.as_mut().expect("active mode pager");
        let quit = matches!(key, Key::Escape | Key::Char('q' | ':' | '\x03'));
        let (_, rows) = frame.dimensions();
        let advance = rv_engine::more_advance(key, rows);
        if !quit && advance.is_none() {
            if rv_engine::more_back(key, rows, true).is_some() {
                if pager.help {
                    rv_tui::draw_mode_pager_prompt(
                        out,
                        frame.dimensions(),
                        None,
                        None,
                        super::terminal_output(editor),
                    )?;
                    rv_tui::draw_mode_pager_prompt(
                        out,
                        frame.dimensions(),
                        Some((rv_engine::more_prompt(false), 0)),
                        None,
                        super::terminal_output(editor),
                    )?;
                    pager.help = false;
                }
            } else if !pager.help {
                pager.help = true;
                rv_tui::draw_mode_pager_prompt(
                    out,
                    frame.dimensions(),
                    Some((rv_engine::more_prompt(true), 0)),
                    None,
                    super::terminal_output(editor),
                )?;
            }
            return Ok(PagerResponse::Wait);
        }
        rv_tui::draw_mode_pager_prompt(
            out,
            frame.dimensions(),
            None,
            frame.cursor(),
            super::terminal_output(editor),
        )?;
        if let Some(advance) = advance {
            pager.lines_left = advance;
            pager.waiting = false;
            Ok(PagerResponse::Continue)
        } else {
            self.pager = None;
            let command_line = key == Key::Char(':');
            if command_line && self.scrolled.is_some() {
                self.command_body = Some(CommandBody {
                    logical: frame.clone(),
                    first_draw: true,
                });
            }
            Ok(PagerResponse::Quit { command_line })
        }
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
