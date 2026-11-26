use rv_engine::{
    CompletionListContinuation, Editor, Effect, HistoryOutput, HistoryScreenChange, Key, Mode,
    RequestId,
};
use rv_tui::{TerminalOutput, WildmenuBefore};
use rv_view::{Cell, Frame, Style};
use std::{
    borrow::Cow,
    collections::BTreeMap,
    io::{self, Write},
    ops::Range,
    rc::Weak,
};

#[derive(Default)]
pub(super) struct ModeMessage {
    scrolled: Option<Cow<'static, str>>,
    opened_line: Option<OpenedLine>,
    pager: Option<ModePager>,
    command_body: Option<CommandBody>,
    displayed_output: Weak<()>,
    streamed_output: Option<StreamedOutput>,
    streamed_completion: Option<Weak<()>>,
    completion_page: Option<CompletionPage>,
    displayed_completion: Weak<()>,
    replayed_body: Option<Frame>,
    pending_restore: Option<(ModeScrollback, Frame)>,
    retained_body: Option<RetainedBody>,
    skip_redraw: bool,
    shell_command_error: bool,
    narrow_command: NarrowCommand,
    numbered_redraw: Option<NumberGutterCommand>,
    narrow_edit: Option<NarrowEdit>,
    opening_file_confirmation: Option<((u16, u16), u16)>,
    completion_generation: Option<u64>,
}

pub(super) struct NumberGutterCommand {
    text: String,
    old_width: u16,
}

struct NarrowEdit {
    request: NarrowEditRequest,
    shape: (u16, u16),
    command: String,
    painted: usize,
}

#[derive(Clone, Copy)]
enum NarrowEditRequest {
    Resolve(RequestId),
    Load(RequestId),
}

#[derive(Default)]
enum NarrowCommand {
    #[default]
    Closed,
    Painted {
        command: String,
        rows: u16,
        menu: Option<NarrowMenu>,
    },
    Other,
}

enum CommandBodyRestoration<'a> {
    Unchanged,
    Scrolled,
    TemporaryStatus(&'a str),
}

#[derive(Clone, Copy)]
enum NarrowMenu {
    Scrolled,
    Listed,
    TemporaryStatus,
    Status,
}

impl NarrowCommand {
    fn plain(editor: &Editor) -> Option<String> {
        let text = editor.command_line()?;
        let length = text.len() + 1;
        let (cols, rows) = editor.dimensions();
        if !text.bytes().all(|byte| matches!(byte, b' '..=b'~'))
            || rows < 2
            || length >= usize::from(cols) * usize::from(rows)
            || editor.command_line_cursor_column() != length
            || editor.command_line_echo().is_some()
            || editor.history_output().is_some()
            || editor.search_preview().is_some()
        {
            return None;
        }
        Some([editor.command_line_prompt(), text].concat())
    }

    fn can_append(&self, command: &str, cols: u16, reserved: u16) -> bool {
        let width = usize::from(cols);
        if usize::from(reserved) != command.len() / width + 1 {
            return false;
        }
        match self {
            Self::Closed => true,
            Self::Painted {
                command: previous,
                rows,
                menu: None,
                ..
            } => usize::from(*rows) == previous.len() / width + 1 && command.starts_with(previous),
            _ => false,
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::Painted { command, .. } => command.len(),
            _ => 0,
        }
    }

    fn rows(&self) -> u16 {
        match self {
            Self::Painted { rows, menu, .. } => *rows + u16::from(menu.is_some()),
            _ => 1,
        }
    }

    fn preserves_body(
        &self,
        reserved: u16,
        opens_status: bool,
        old: &Frame,
        frame: &Frame,
    ) -> bool {
        let (cols, rows) = frame.dimensions();
        if old.dimensions() != (cols, rows) || !frame.terminal_scrolls().is_empty() {
            return false;
        }
        let Some(scroll) = (reserved - u16::from(opens_status)).checked_sub(self.rows()) else {
            return false;
        };
        // One input batch can both edit the buffer and open the command line.
        // Only skip the body redraw if command-line scrolling accounts for it.
        (0..rows - reserved)
            .all(|row| (0..cols).all(|col| old.cell(col, row + scroll) == frame.cell(col, row)))
    }

    fn try_draw(
        &self,
        out: &mut impl Write,
        editor: &Editor,
        (old, frame): (Option<&Frame>, &Frame),
        output: TerminalOutput<'_>,
        (completion_changed, from_listing): (bool, bool),
    ) -> io::Result<Option<Self>> {
        if !from_listing && editor.command_completion_output().is_some() {
            return Ok(None);
        }
        let Some(command) = Self::plain(editor) else {
            return Ok(None);
        };
        let (cols, rows) = frame.dimensions();
        let reserved = editor.command_line_display_rows() as u16;
        let menu = editor.command_completion_menu().is_some();
        let previous_menu = match self {
            Self::Painted { menu, .. } => *menu,
            _ => None,
        };
        let painted_menu = previous_menu.is_some();
        let opens_status = menu
            && !painted_menu
            && !from_listing
            && reserved == 1
            && editor.completion_body_scroll() == 0;
        let next_menu = menu.then(|| {
            previous_menu.unwrap_or_else(|| {
                if from_listing {
                    NarrowMenu::Listed
                } else if !opens_status {
                    NarrowMenu::Scrolled
                } else if editor.completion_menu_uses_existing_status_line() {
                    NarrowMenu::Status
                } else {
                    NarrowMenu::TemporaryStatus
                }
            })
        });
        let Some(occupied) = reserved.checked_add(u16::from(menu)) else {
            return Ok(None);
        };
        let Some(old) = old.filter(|old| {
            occupied <= rows && self.preserves_body(occupied, opens_status, old, frame)
        }) else {
            return Ok(None);
        };
        let completion = editor
            .completion_input()
            .and_then(|(before, old_rows, opens_menu)| {
                let opens_listed_menu = menu && !painted_menu && from_listing && !opens_menu;
                let width = usize::from(cols);
                let placeholder_rows = ((before.len() + 3) / width + 1).max(usize::from(old_rows));
                let replay_rows = (placeholder_rows - usize::from(opens_listed_menu))
                    .max(command.len() / width + 1);
                (usize::from(reserved) == replay_rows).then_some((
                    before,
                    old_rows,
                    opens_menu,
                    opens_listed_menu,
                ))
            });
        if completion_changed
            && let Some((before, old_rows, opens_menu, opens_listed_menu)) = completion
        {
            if menu && !painted_menu && !(opens_menu || opens_listed_menu) {
                return Ok(None);
            }
            if opens_menu
                && !painted_menu
                && old_rows > 1
                && reserved.max(((command.len() + 3) / usize::from(cols) + 1) as u16) <= old_rows
            {
                return Ok(None);
            }
            if !matches!(self, Self::Painted { command, rows, .. } if command == before && *rows == old_rows)
            {
                if !self.can_append(before, cols, old_rows) {
                    return Ok(None);
                }
                let prefix_len = self.len();
                rv_tui::append_narrow_command_line(
                    out,
                    (cols, rows),
                    prefix_len,
                    &before.as_bytes()[prefix_len..],
                    !rv_tui::has_status_above_blank_footer(old),
                    output,
                )?;
            }
            if menu {
                let before_menu = if painted_menu {
                    WildmenuBefore::Menu(old)
                } else if opens_listed_menu {
                    WildmenuBefore::ListedStage
                } else if from_listing {
                    WildmenuBefore::Listing
                } else if matches!(next_menu, Some(NarrowMenu::Status)) {
                    WildmenuBefore::Status(old)
                } else {
                    WildmenuBefore::New
                };
                rv_tui::draw_narrow_wildmenu(
                    out,
                    frame,
                    before_menu,
                    (before, old_rows),
                    (&command, reserved),
                    output,
                )?;
            } else {
                rv_tui::draw_narrow_completion(
                    out,
                    (cols, rows),
                    (before, old_rows),
                    (&command, reserved),
                    output,
                )?;
            }
        } else if !menu && self.can_append(&command, cols, reserved) {
            let prefix_len = self.len();
            rv_tui::append_narrow_command_line(
                out,
                (cols, rows),
                prefix_len,
                &command.as_bytes()[prefix_len..],
                !(rv_tui::has_status_above_blank_footer(old)
                    || rv_tui::has_wrapped_body_above_blank_footer(old)),
                output,
            )?;
        } else {
            return Ok(None);
        }
        Ok(Some(Self::Painted {
            command,
            rows: reserved,
            menu: next_menu,
        }))
    }

    fn restore_command_body(
        &self,
        out: &mut impl Write,
        editor: &Editor,
        old: &mut Frame,
        frame: &Frame,
        output: TerminalOutput<'_>,
    ) -> io::Result<CommandBodyRestoration<'_>> {
        let (cols, rows) = frame.dimensions();
        let Self::Painted {
            command,
            rows: command_rows,
            menu,
        } = self
        else {
            return Ok(CommandBodyRestoration::Unchanged);
        };
        if *command_rows <= 1
            || old.dimensions() != (cols, rows)
            || !frame.terminal_scrolls().is_empty()
        {
            return Ok(CommandBodyRestoration::Unchanged);
        }
        let Some(menu) = menu else {
            if editor.presentation_number_gutter_width() == 0 {
                return Ok(CommandBodyRestoration::Unchanged);
            }
            let scroll = command_rows - 1;
            if scroll <= rows.saturating_sub(5) {
                rv_tui::restore_mode_scroll_rows(out, rows, scroll, false, output)?;
                old.scroll_region(0..rows, -i32::from(scroll));
                return Ok(CommandBodyRestoration::Scrolled);
            }
            return Ok(CommandBodyRestoration::Unchanged);
        };
        if matches!(menu, NarrowMenu::Scrolled) {
            if *command_rows <= rows.saturating_sub(5)
                && (*command_rows..rows - 1).all(|row| {
                    (0..cols).all(|col| old.cell(col, row - command_rows) == frame.cell(col, row))
                })
            {
                rv_tui::restore_completion_listing(
                    out,
                    rows,
                    rows - self.rows(),
                    *command_rows,
                    output,
                )?;
                old.scroll_region(0..rows, -i32::from(*command_rows));
                clear_row(old, rows - 1);
            }
            return Ok(CommandBodyRestoration::Unchanged);
        }
        if matches!(menu, NarrowMenu::Listed)
            || !(1..rows - self.rows())
                .all(|row| (0..cols).all(|col| old.cell(col, row - 1) == frame.cell(col, row)))
        {
            return Ok(CommandBodyRestoration::Unchanged);
        }
        // Vim restores the status line before repairing the scrolled body.
        // A temporary status line leaves no status cells to paint.
        if matches!(menu, NarrowMenu::Status) {
            if editor.status_line_rows() == 0 {
                return Ok(CommandBodyRestoration::Unchanged);
            }
            let mut status = frame.clone();
            rv_view::render_status_row(editor, &mut status);
            rv_tui::restore_narrow_status_line(out, &status, output)?;
            old.scroll_region(0..rows, -1);
            for row in rows - 2..rows {
                copy_row(old, row, frame, row);
            }
            return Ok(CommandBodyRestoration::Unchanged);
        }
        rv_tui::restore_mode_scroll(out, rows, false, output)?;
        old.scroll_region(0..rows, -1);
        Ok(CommandBodyRestoration::TemporaryStatus(command))
    }
}

struct CommandBody {
    screen: Frame,
    logical: Option<Frame>,
    first_draw: bool,
    wraps: usize,
    shell_screen: Option<ShellAckScreen>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ShellAckScreen {
    Alternate,
    Retained,
}

impl CommandBody {
    fn scroll_command(
        &mut self,
        out: &mut impl Write,
        (cols, rows): (u16, u16),
        wraps: usize,
        previous: Option<&mut Frame>,
        output: TerminalOutput<'_>,
    ) -> io::Result<()> {
        let retained = self.shell_screen == Some(ShellAckScreen::Retained);
        let scrolls_per_wrap = match rv_tui::narrow_physical_columns(cols) {
            Some(physical) => usize::from(cols - 1).div_ceil(usize::from(physical.max(1))),
            None if retained => 1,
            None => return Ok(()),
        };
        let missing = wraps.saturating_sub(self.wraps);
        let scrolls = missing
            .saturating_mul(scrolls_per_wrap)
            .min(usize::from(rows)) as u16;
        if scrolls != 0 {
            rv_tui::scroll_mode_pager(out, rows, scrolls, output)?;
            if retained && let Some(old) = previous {
                clear_row(old, rows - 1);
                old.scroll_region(0..rows, missing.min(usize::from(rows)) as i32);
            }
        }
        self.wraps = self.wraps.max(wraps);
        Ok(())
    }
}

struct StreamedOutput {
    identity: Weak<()>,
    seen: usize,
    prompt: &'static str,
}

struct CompletionPage {
    identity: Weak<()>,
    candidates: usize,
    prompt: &'static str,
    changes: usize,
}

impl CompletionPage {
    fn can_continue(changes: &[HistoryScreenChange]) -> bool {
        changes.iter().all(|change| {
            matches!(
                change,
                HistoryScreenChange::Resize { .. }
                    | HistoryScreenChange::Forward { .. }
                    | HistoryScreenChange::Prompt { .. }
            )
        })
    }
}

struct RetainedBody {
    reference: Frame,
    displayed: Frame,
    body: (rv_engine::WindowId, rv_engine::BufferId),
    viewport: (usize, usize),
}

struct ModePager {
    lines_left: usize,
    lines_displayed: usize,
    pending_redraw: bool,
    waiting: bool,
    help: bool,
    scrollback: Option<ModeScrollback>,
}

struct ModeScrollback {
    screen: Frame,
    behind: usize,
    scrolled: u16,
    resized: bool,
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
    pub(super) fn displaying_opening_file_confirmation(&self) -> bool {
        self.opening_file_confirmation.is_some()
    }
    pub(super) fn command_before_numbered_redraw(
        &self,
        editor: &Editor,
    ) -> Option<NumberGutterCommand> {
        if editor.status_line_rows() != 0
            || editor.ruler_enabled()
            || self.command_body.is_some()
            || self.scrolled.is_some()
            || self.skip_redraw
            || self.displaying_opening_file_confirmation()
            || editor.command_completion_output().is_some()
        {
            return None;
        }
        let command = NarrowCommand::plain(editor)?;
        let (cols, _) = editor.dimensions();
        (command.starts_with(':') && self.narrow_command.can_append(&command, cols, 1)).then_some(
            NumberGutterCommand {
                text: command,
                old_width: editor.presentation_number_gutter_width(),
            },
        )
    }

    pub(super) fn begin_numbered_redraw(
        &mut self,
        editor: &Editor,
        command: Option<NumberGutterCommand>,
    ) -> bool {
        let width = editor.presentation_number_gutter_width();
        self.numbered_redraw = command.filter(|command| {
            width != 0
                && width != command.old_width
                && editor.status_line_rows() == 0
                && !editor.ruler_enabled()
                && editor.mode() == Mode::Normal
                && editor.command_line().is_none()
                && editor.presentation_message().is_none()
                && editor.history_output().is_none()
        });
        self.numbered_redraw.is_some()
    }

    pub(super) fn narrow_edit_command(&self, editor: &Editor) -> Option<String> {
        let (cols, _) = editor.dimensions();
        rv_tui::narrow_physical_columns(cols)?;
        if self.command_body.is_some()
            || self.scrolled.is_some()
            || self.skip_redraw
            || editor.command_completion_output().is_some()
        {
            return None;
        }
        let command = NarrowCommand::plain(editor)?;
        (command.starts_with(':')
            && command.len() < usize::from(cols)
            && self.narrow_command.can_append(&command, cols, 1))
        .then_some(command)
    }

    fn narrow_edit_request(editor: &Editor, effects: &[Effect]) -> Option<NarrowEditRequest> {
        editor
            .pending_interactive_edit_report()
            .map(NarrowEditRequest::Load)
            .or_else(|| {
                effects.iter().find_map(|effect| match effect {
                    Effect::MatchFilename {
                        request,
                        same_file: true,
                        ..
                    } => Some(NarrowEditRequest::Resolve(*request)),
                    _ => None,
                })
            })
    }

    pub(super) fn begin_narrow_edit(
        &mut self,
        editor: &Editor,
        command: String,
        effects: &[Effect],
    ) {
        if let Some(request) = Self::narrow_edit_request(editor, effects) {
            self.narrow_edit = Some(NarrowEdit {
                request,
                shape: editor.dimensions(),
                command,
                painted: self.narrow_command.len(),
            });
        }
    }

    pub(super) fn resume_narrow_edit(
        &mut self,
        editor: &Editor,
        resolved: Option<RequestId>,
        effects: &[Effect],
    ) {
        let Some(edit) = &mut self.narrow_edit else {
            return;
        };
        let NarrowEditRequest::Resolve(request) = edit.request else {
            return;
        };
        if resolved == Some(request) {
            if let Some(next) = Self::narrow_edit_request(editor, effects) {
                edit.request = next;
            } else {
                self.narrow_edit = None;
            }
        } else if effects.contains(&Effect::CancelFilename { request }) {
            self.narrow_edit = None;
        }
    }

    pub(super) fn completes_narrow_edit(&self, event: &rv_engine::Event) -> bool {
        let Some(NarrowEdit {
            request: NarrowEditRequest::Load(load),
            ..
        }) = &self.narrow_edit
        else {
            return false;
        };
        matches!(
            event,
            rv_engine::Event::FileLoaded { request, .. }
                | rv_engine::Event::FileLoadedConfigured { request, .. }
                | rv_engine::Event::FileLoadedDiagnosed { request, .. }
                if request == load
        )
    }

    pub(super) fn begin_command_after_shell_ack(
        &mut self,
        editor: &mut Editor,
        screen: ShellAckScreen,
    ) {
        let (cols, rows) = editor.dimensions();
        // The retained screen contains child output. The frame tracks only
        // the command rows we paint until the editor redraws the body.
        self.command_body = Some(CommandBody {
            screen: Frame::new(cols, rows),
            logical: None,
            first_draw: true,
            wraps: 0,
            shell_screen: Some(screen),
        });
        editor.begin_command_after_shell_ack(screen == ShellAckScreen::Retained);
        if screen == ShellAckScreen::Retained {
            editor.keep_scrolled_screen_for_search();
        }
    }

    pub(super) fn shell_command_error(&self) -> bool {
        self.shell_command_error
    }

    pub(super) fn take_shell_command_error(&mut self) -> bool {
        std::mem::take(&mut self.shell_command_error)
    }

    pub(super) fn finish_command(&mut self, editor: &mut Editor, previous: &mut Option<Frame>) {
        if let Some(body) = &self.command_body
            && editor.command_line().is_none()
        {
            if let Some(shell_screen) = body.shell_screen {
                let retained = shell_screen == ShellAckScreen::Retained;
                self.shell_command_error = editor.finish_command_after_shell_ack(retained)
                    && editor.history_output().is_none()
                    && editor.presentation_message().is_some();
                if editor.history_output().is_none() {
                    self.command_body = None;
                    if retained {
                        *previous = None;
                    }
                } else if retained {
                    editor.track_history_screen_changes();
                }
                return;
            }
            editor.finish_command_on_scrolled_screen();
            if editor.history_output().is_some()
                && rv_tui::narrow_physical_columns(editor.dimensions().0).is_some()
            {
                editor.track_history_screen_changes();
            }
        }
    }

    pub(super) fn finish_completion_listing(
        &mut self,
        out: &mut impl Write,
        editor: &Editor,
        previous: &mut Option<Frame>,
        listing: &HistoryOutput,
        output: TerminalOutput<'_>,
    ) -> io::Result<()> {
        if !self
            .displayed_completion
            .ptr_eq(&listing.display_identity())
        {
            return Ok(());
        }
        self.displayed_completion = Weak::new();
        self.streamed_completion = None;
        let (cols, rows) = editor.dimensions();
        let scrolled = listing.minimum_scroll();
        let command_rows = scrolled.saturating_sub(listing.shown()) + 1;
        if scrolled == 0
            || scrolled > usize::from(rows.saturating_sub(5))
            || editor.command_line().is_some()
            || editor.history_output().is_some()
            || editor.presentation_message().is_some()
            || previous
                .as_ref()
                .is_none_or(|old| old.dimensions() != (cols, rows))
        {
            *previous = None;
        } else if let Some(old) = previous.as_mut() {
            rv_tui::restore_completion_listing(
                out,
                rows,
                rows - command_rows as u16,
                scrolled as u16,
                output,
            )?;
            old.scroll_region(0..rows, -(scrolled as i32));
            clear_row(old, rows - 1);
        }
        Ok(())
    }

    pub(super) fn displays_output(&self, editor: &Editor) -> bool {
        editor
            .history_output()
            .is_some_and(|output| self.displayed_output.ptr_eq(&output.display_identity()))
    }

    pub(super) fn continue_from_output(&mut self, editor: &mut Editor, previous: Option<&Frame>) {
        if editor.command_line().is_some()
            && editor.history_output().is_none()
            && let Some(previous) =
                previous.filter(|frame| frame.dimensions() == editor.dimensions())
        {
            let mut screen = previous.clone();
            screen.clear_terminal_scrolls();
            let (_, rows) = screen.dimensions();
            clear_row(&mut screen, rows.saturating_sub(1));
            self.command_body = Some(CommandBody {
                screen,
                logical: None,
                first_draw: false,
                wraps: 0,
                shell_screen: None,
            });
            editor.keep_scrolled_screen_for_search();
        }
    }

    pub(super) fn discard_output_background(&mut self) {
        self.displayed_output = Weak::new();
        self.narrow_edit = None;
    }

    pub(super) fn preserve_completion_page(&mut self, editor: &Editor) {
        if self.completion_page.is_some() || self.command_body.is_some() {
            return;
        }
        let Some(history) = editor
            .command_completion_output()
            .filter(|history| history.more() && history.completion_preview().is_none())
        else {
            return;
        };
        let (Some((heading, candidates)), Some(input)) = (
            history.latest_completion_listing(),
            NarrowCommand::plain(editor),
        ) else {
            return;
        };
        let width = usize::from(editor.dimensions().0);
        if heading == &input[..input.len().min(width)] && !candidates.is_empty() {
            let prompt = history.prompt();
            self.completion_page = Some(CompletionPage {
                identity: history.display_identity(),
                candidates: candidates.len(),
                prompt: &prompt[..prompt.len().min(width)],
                changes: history.screen_changes().len(),
            });
        }
    }

    pub(super) fn show_search_preview(
        &mut self,
        editor: &mut Editor,
        previous: &mut Option<Frame>,
    ) {
        if editor.search_preview_started()
            && let Some(body) = self.command_body.take()
        {
            if body.shell_screen.is_some() {
                editor.cancel_shell_ack_presentation();
            }
            if body.shell_screen == Some(ShellAckScreen::Retained) {
                *previous = None;
            }
            self.scrolled = None;
        }
    }

    pub(super) fn command_background(&self, editor: &Editor) -> Option<&Frame> {
        editor.history_output()?;
        self.command_body.as_ref().map(|body| &body.screen)
    }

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
                lines_displayed: 1,
                pending_redraw: false,
                waiting: false,
                help: false,
                scrollback: None,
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

    pub(super) fn tracks_completion_page(&self) -> bool {
        self.completion_page.is_some()
    }

    fn draw_narrow_completion_list(
        &mut self,
        out: &mut impl Write,
        editor: &Editor,
        previous: &mut Option<Frame>,
        frame: &Frame,
        output: TerminalOutput<'_>,
        (command, completion_changed): (&mut NarrowCommand, bool),
    ) -> io::Result<bool> {
        let (cols, rows) = frame.dimensions();
        let streamed = self.streamed_completion.take();
        let page = self.completion_page.take();
        let Some(history) = editor.command_completion_output() else {
            return Ok(false);
        };
        if self.command_body.is_some() || editor.history_output().is_some() {
            return Ok(false);
        }
        let old = previous.as_ref().filter(|old| {
            old.dimensions() == (cols, rows) && rv_tui::narrow_physical_columns(cols).is_some()
        });
        let was_paging = page.is_some();
        if history.more() || was_paging {
            if streamed.is_some() || !was_paging && old.is_none() {
                return Ok(false);
            }
            let drawn = self.draw_narrow_completion_page(
                out,
                editor,
                (old, history),
                output,
                (command, page),
            )?;
            if drawn {
                *previous = Some(frame.clone());
            } else if was_paging {
                // The logical frame cannot describe the physically wrapped page.
                *previous = None;
            }
            return Ok(drawn);
        }
        let Some(old) = old else {
            return Ok(false);
        };
        let identity = history.display_identity();
        let repeated = match streamed {
            Some(list) if list.ptr_eq(&identity) => {
                let pending = editor.filename_listing_pending();
                // A placeholder can wrap on the physical terminal even when the input is unchanged.
                if !pending
                    && (completion_changed || old != frame)
                    && let Some(painted) = command.try_draw(
                        out,
                        editor,
                        (Some(old), frame),
                        output,
                        (completion_changed, true),
                    )?
                {
                    self.streamed_completion = Some(list);
                    self.narrow_command = painted;
                    *previous = Some(frame.clone());
                    return Ok(true);
                }
                if pending || old == frame {
                    self.streamed_completion = Some(list);
                    self.narrow_command = std::mem::take(command);
                    return Ok(true);
                }
                return Ok(false);
            }
            Some(_) => true,
            None => false,
        };
        let Some((heading, candidates)) = history.latest_completion_listing() else {
            return Ok(false);
        };
        let Some(input) = NarrowCommand::plain(editor) else {
            return Ok(false);
        };
        let width = usize::from(cols);
        let command_rows = editor.command_line_display_rows() as u16;
        let continuation = if !repeated && completion_changed {
            history.completion_list_continuation()
        } else {
            CompletionListContinuation::None
        };
        let longest_before_listing = matches!(
            continuation,
            CompletionListContinuation::Longest {
                before_listing: true
            }
        );
        let completes_after_listing = continuation != CompletionListContinuation::None;
        let opens_menu = continuation == CompletionListContinuation::Match
            && editor.command_completion_menu().is_some();
        let (before, before_rows) = if completes_after_listing {
            let Some((before, before_rows, false)) = editor.completion_input() else {
                return Ok(false);
            };
            (before, before_rows)
        } else {
            (input.as_str(), command_rows)
        };
        let (listed_input, listed_rows) = if longest_before_listing {
            (input.as_str(), (input.len() / width + 1) as u16)
        } else {
            (before, before_rows)
        };
        let rows_after_longest = if longest_before_listing {
            let painted_rows = ((before.len() + 3).max(listed_input.len()) / width + 1)
                .max(usize::from(before_rows));
            if painted_rows > usize::from(rows) {
                return Ok(false);
            }
            Some(painted_rows as u16)
        } else {
            None
        };
        if completes_after_listing {
            let placeholder_rows =
                ((listed_input.len() + 3) / width + 1).max(usize::from(listed_rows));
            let replay_rows =
                (placeholder_rows - usize::from(opens_menu)).max(input.len() / width + 1);
            if replay_rows != usize::from(command_rows)
                || usize::from(rows) < replay_rows + usize::from(opens_menu)
            {
                return Ok(false);
            }
        }
        if candidates.is_empty() || heading != &listed_input[..listed_input.len().min(width)] {
            return Ok(false);
        }
        let start = if repeated {
            let NarrowCommand::Painted {
                command: painted,
                rows: painted_rows,
                menu,
            } = command
            else {
                return Ok(false);
            };
            if *painted != input || *painted_rows + u16::from(menu.is_some()) > rows {
                return Ok(false);
            }
            rv_tui::begin_narrow_listing(
                out,
                (cols, rows),
                (painted, *painted_rows),
                menu.is_some(),
                output,
            )?
        } else {
            if !command.can_append(before, cols, before_rows)
                || !u16::try_from(
                    history.shown() + usize::from(command_rows) + usize::from(opens_menu),
                )
                .is_ok_and(|reserved| {
                    reserved <= rows && command.preserves_body(reserved, false, old, frame)
                })
            {
                return Ok(false);
            }
            let prefix = command.len();
            if prefix < before.len() {
                rv_tui::append_narrow_command_line(
                    out,
                    (cols, rows),
                    prefix,
                    &before.as_bytes()[prefix..],
                    !rv_tui::has_status_above_blank_footer(old),
                    output,
                )?;
            }
            let mut painted_rows = listed_rows;
            if let Some(longest_rows) = rows_after_longest {
                painted_rows = longest_rows;
                rv_tui::draw_narrow_completion(
                    out,
                    (cols, rows),
                    (before, before_rows),
                    (listed_input, painted_rows),
                    output,
                )?;
            } else if let Some(preview) = history.completion_preview() {
                let preview_rows = (preview.len().max(listed_input.len() + 3) / width + 1)
                    .max(usize::from(listed_rows));
                let restored_rows = preview_rows.max((preview.len() + 3) / width + 1);
                if restored_rows <= history.shown() + usize::from(listed_rows)
                    && restored_rows <= usize::from(rows)
                {
                    rv_tui::draw_narrow_completion(
                        out,
                        (cols, rows),
                        (listed_input, listed_rows),
                        (preview, preview_rows as u16),
                        output,
                    )?;
                    rv_tui::draw_narrow_completion(
                        out,
                        (cols, rows),
                        (preview, preview_rows as u16),
                        (listed_input, restored_rows as u16),
                        output,
                    )?;
                    painted_rows = restored_rows as u16;
                }
            }
            rv_tui::begin_narrow_listing(
                out,
                (cols, rows),
                (listed_input, painted_rows),
                false,
                output,
            )?
        };
        // Write the latest candidates below the heading, then repeat the input.
        let ambiwidth = editor.ambiwidth();
        let last = if listed_rows == 1 { listed_input } else { "" };
        let lines = candidates
            .iter()
            .map(String::as_str)
            .chain(std::iter::once(last))
            .map(|line| rv_view::history_line_cells(line, cols, ambiwidth, &[]).collect());
        rv_tui::append_scrolled_messages(
            out,
            (cols, rows),
            start,
            Some((0, start)),
            lines,
            output,
        )?;
        if listed_rows > 1 {
            rv_tui::append_narrow_command_line(
                out,
                (cols, rows),
                0,
                listed_input.as_bytes(),
                false,
                output,
            )?;
        }
        if opens_menu {
            rv_tui::draw_narrow_wildmenu(
                out,
                frame,
                WildmenuBefore::ListedStage,
                (listed_input, listed_rows),
                (&input, command_rows),
                output,
            )?;
        } else if completes_after_listing {
            rv_tui::draw_narrow_completion(
                out,
                (cols, rows),
                (listed_input, listed_rows),
                (&input, command_rows),
                output,
            )?;
        }
        self.streamed_completion = Some(identity);
        self.narrow_command = NarrowCommand::Painted {
            command: input,
            rows: command_rows,
            menu: opens_menu.then_some(NarrowMenu::Listed),
        };
        *previous = Some(frame.clone());
        Ok(true)
    }

    fn draw_narrow_completion_page(
        &mut self,
        out: &mut impl Write,
        editor: &Editor,
        (old, history): (Option<&Frame>, &HistoryOutput),
        output: TerminalOutput<'_>,
        (command, page): (&NarrowCommand, Option<CompletionPage>),
    ) -> io::Result<bool> {
        let Some((heading, candidates)) = history.latest_completion_listing() else {
            return Ok(false);
        };
        let Some(input) = NarrowCommand::plain(editor) else {
            return Ok(false);
        };
        let (cols, rows) = editor.dimensions();
        let shape = (cols, rows);
        let command_rows = editor.command_line_display_rows() as u16;
        let identity = history.display_identity();
        let prompt = history.prompt();
        let prompt = &prompt[..prompt.len().min(usize::from(cols))];
        if candidates.is_empty() || history.completion_preview().is_some() {
            return Ok(false);
        }
        let changes = history.screen_changes();
        let (start, seen, cursor) = if let Some(page) = page {
            if !page.identity.ptr_eq(&identity) {
                return Ok(false);
            }
            let Some(changes_since_draw) = changes.get(page.changes..) else {
                return Ok(false);
            };
            if let [
                HistoryScreenChange::Backward {
                    lines,
                    highlights,
                    chunks,
                    insert,
                    moved,
                    ..
                },
            ] = changes_since_draw
            {
                if *moved {
                    if *insert {
                        rv_tui::restore_mode_scroll_rows(out, rows, 1, false, output)?;
                    }
                    let ambiwidth = editor.ambiwidth();
                    let count = if *insert { 1 } else { lines.len() };
                    let positioned = message_cells(lines, highlights, cols, ambiwidth)
                        .take(count)
                        .enumerate()
                        .map(|(index, cells)| {
                            chunks.get(&index).map_or_else(
                                || vec![(0, cells)],
                                |chunks| {
                                    chunks
                                        .iter()
                                        .map(|(column, text)| {
                                            let column = *column as u16;
                                            let cells = rv_view::history_line_cells(
                                                text,
                                                cols.saturating_sub(column),
                                                ambiwidth,
                                                &[],
                                            )
                                            .collect();
                                            (column, cells)
                                        })
                                        .collect()
                                },
                            )
                        });
                    rv_tui::replay_positioned_messages(out, cols, positioned, !insert, output)?;
                }
                rv_tui::draw_mode_pager_prompt(out, shape, Some((prompt, 0)), None, output)?;
                self.completion_page = Some(CompletionPage {
                    identity,
                    candidates: candidates.len(),
                    prompt,
                    changes: changes.len(),
                });
                return Ok(true);
            }
            if page.candidates > candidates.len()
                || !CompletionPage::can_continue(changes_since_draw)
            {
                return Ok(false);
            }
            if history.more()
                && page.candidates == candidates.len()
                && changes_since_draw
                    .iter()
                    .any(|change| matches!(change, HistoryScreenChange::Resize { .. }))
            {
                let prefix = page.prompt.len().min(prompt.len()) as u16;
                rv_tui::draw_mode_pager_prompt(out, shape, Some((prompt, prefix)), None, output)?;
                self.completion_page = Some(CompletionPage {
                    prompt,
                    changes: changes.len(),
                    ..page
                });
                return Ok(true);
            }
            if page.candidates == candidates.len()
                && let Some(suffix) = prompt.strip_prefix(page.prompt)
            {
                if !suffix.is_empty() {
                    rv_tui::extend_mode_pager_prompt(out, suffix, output)?;
                }
                self.completion_page = Some(CompletionPage {
                    prompt,
                    changes: changes.len(),
                    ..page
                });
                return Ok(true);
            }
            let replayed = match changes_since_draw {
                [HistoryScreenChange::Forward { replayed, .. }] => *replayed,
                _ => 0,
            };
            let seen = (page.candidates + replayed).min(candidates.len());
            let cursor = if replayed == 0 {
                rv_tui::draw_mode_pager_prompt(out, shape, None, None, output)?;
                Some((0, rows - 1))
            } else {
                let lines = candidates[page.candidates..seen].iter().map(|line| {
                    vec![(
                        0,
                        rv_view::history_line_cells(line, cols, editor.ambiwidth(), &[]).collect(),
                    )]
                });
                rv_tui::replay_scrolled_messages(out, cols, rows, lines, output)?
            };
            (rows - 1, seen, cursor)
        } else {
            let Some(old) = old else {
                return Ok(false);
            };
            if !history.more()
                || !changes.is_empty()
                || heading != &input[..input.len().min(usize::from(cols))]
                || !command.can_append(&input, cols, command_rows)
            {
                return Ok(false);
            }
            if command.len() < input.len() {
                rv_tui::append_narrow_command_line(
                    out,
                    shape,
                    command.len(),
                    &input.as_bytes()[command.len()..],
                    !rv_tui::has_status_above_blank_footer(old),
                    output,
                )?;
            }
            let start =
                rv_tui::begin_narrow_listing(out, shape, (&input, command_rows), false, output)?;
            (start, 0, Some((0, start)))
        };
        if seen < candidates.len() {
            let lines = candidates[seen..].iter().map(|line| {
                rv_view::history_line_cells(line, cols, editor.ambiwidth(), &[]).collect()
            });
            rv_tui::append_scrolled_messages(
                out,
                shape,
                start,
                cursor,
                lines.chain(std::iter::once(Vec::new())),
                output,
            )?;
        }
        if history.more() {
            rv_tui::draw_mode_pager_prompt(out, shape, Some((prompt, 0)), None, output)?;
            self.completion_page = Some(CompletionPage {
                identity,
                candidates: candidates.len(),
                prompt,
                changes: changes.len(),
            });
        } else {
            rv_tui::append_narrow_command_line(out, shape, 0, input.as_bytes(), false, output)?;
            self.streamed_completion = Some(identity);
            self.narrow_command = NarrowCommand::Painted {
                command: input,
                rows: command_rows,
                menu: None,
            };
        }
        Ok(true)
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
        let opening_report = editor
            .history_output()
            .filter(|history| history.opening_file_report());
        if let Some(history) = opening_report {
            self.displayed_output = history.display_identity();
        }
        if previous.is_none()
            && rv_tui::narrow_physical_columns(cols).is_some()
            && let Some(history) = opening_report
        {
            let prompt = history.wrapped_prompt(cols);
            let shown = history.shown();
            let scrolled = (shown + prompt.len())
                .saturating_sub(1)
                .min(usize::from(rows - 1));
            let lines = history.lines()[..shown].iter().chain(&prompt).map(|line| {
                rv_view::history_line_cells(line, cols, editor.ambiwidth(), &[]).collect()
            });
            rv_tui::draw_opening_file_confirmation(out, (cols, rows), lines, output)?;
            self.opening_file_confirmation = Some(((cols, rows), scrolled as u16));
            *previous = Some(frame.clone());
            return Ok(());
        }
        if editor.history_output().is_none()
            && editor.command_line().is_none()
            && let Some((shape, scrolled)) = self.opening_file_confirmation.take()
            && shape == (cols, rows)
            && previous.is_some()
        {
            rv_tui::draw_body_after_opening_file_confirmation(out, frame, scrolled, output)?;
            self.command_body = None;
            *previous = Some(frame.clone());
            return Ok(());
        }
        if let Some(mut edit) = self.narrow_edit.take()
            && edit.shape == (cols, rows)
            && rv_tui::narrow_physical_columns(cols).is_some()
            && let Some(old) = previous
                .as_mut()
                .filter(|old| old.dimensions() == edit.shape)
        {
            let (waiting, report) = match edit.request {
                NarrowEditRequest::Resolve(_) => (true, None),
                NarrowEditRequest::Load(request) => (
                    editor.pending_interactive_edit_report() == Some(request),
                    editor.edit_file_report_parts(request),
                ),
            };
            if waiting || report.is_some() {
                rv_tui::append_narrow_command_line(
                    out,
                    edit.shape,
                    edit.painted,
                    &edit.command.as_bytes()[edit.painted..],
                    !rv_tui::has_status_above_blank_footer(old),
                    output,
                )?;
            }
            if waiting {
                edit.painted = edit.command.len();
                self.narrow_edit = Some(edit);
                return Ok(());
            }
            if let Some((progress, report)) = report {
                let ambiwidth = editor.ambiwidth();
                let progress: Vec<_> =
                    rv_view::history_line_cells(progress, cols, ambiwidth, &[]).collect();
                let report: Vec<_> =
                    rv_view::history_line_cells(report, cols, ambiwidth, &[]).collect();
                rv_tui::draw_narrow_edit_report(out, &progress, &report, output)?;
                copy_row(old, rows - 1, frame, rows - 1);
                rv_tui::redraw_body_after_edit_report(out, old, frame, output)?;
                *previous = Some(frame.clone());
                self.narrow_command = NarrowCommand::Closed;
                return Ok(());
            }
        }
        let generation = editor.completion_generation();
        let previous_generation = std::mem::replace(&mut self.completion_generation, generation);
        let completion_changed = generation.is_some() && generation != previous_generation;
        let mut narrow_command = std::mem::replace(
            &mut self.narrow_command,
            if editor.command_line().is_some() {
                NarrowCommand::Other
            } else {
                NarrowCommand::Closed
            },
        );
        if let Some(command) = self.numbered_redraw.take()
            && let Some(old) = previous
                .as_ref()
                .filter(|old| old.dimensions() == (cols, rows))
            && frame.terminal_scrolls().is_empty()
        {
            let prefix = narrow_command.len();
            rv_tui::append_narrow_command_line(
                out,
                (cols, rows),
                prefix,
                &command.text.as_bytes()[prefix..],
                !rv_tui::has_wrapped_body_above_blank_footer(old),
                output,
            )?;
            rv_tui::draw_body_after_number_gutter_change(
                out,
                old,
                frame,
                command.old_width != 0,
                editor.presentation_number_gutter_width(),
                output,
            )?;
            *previous = Some(frame.clone());
            return Ok(());
        }
        if std::mem::take(&mut self.skip_redraw) {
            return Ok(());
        }
        self.displayed_completion = editor
            .command_completion_output()
            .filter(|listing| {
                listing.is_completion_listing()
                    && !listing.more()
                    && editor.command_line().is_some()
                    && editor.history_output().is_none()
            })
            .map(|listing| listing.display_identity())
            .unwrap_or_default();
        if self.draw_narrow_completion_list(
            out,
            editor,
            previous,
            frame,
            output,
            (&mut narrow_command, completion_changed),
        )? {
            return Ok(());
        }
        if let Some(streamed) = &mut self.streamed_output {
            if let Some(history) = editor.history_output()
                && streamed.identity.ptr_eq(&history.display_identity())
                && self.command_body.is_none()
                && rows >= 2
            {
                streamed.update(out, editor, history, (cols, rows), output)?;
                *previous = Some(frame.clone());
                return Ok(());
            }
            self.streamed_output = None;
            if self.command_body.is_none() {
                *previous = None;
            }
        }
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
            if let Some(history) = pager.scrollback.as_mut() {
                history.resize(cols, rows, pager.help);
            } else if let Some(old) = previous.as_ref() {
                let mut history = ModeScrollback::new(old, self.scrolled.is_some());
                history.resize(cols, rows, pager.help);
                pager.scrollback = Some(history);
            }
            pager.help = true;
            *previous = None;
            self.scrolled = None;
            return Ok(());
        }
        if let Some(replayed) = self.replayed_body.take()
            && let Some(old) = previous.as_mut()
        {
            *old = replayed;
        }
        if let Some((history, reference)) = self.pending_restore.take() {
            *previous = if reference.dimensions() == (cols, rows) && previous.is_some() {
                history
                    .restore(out, &reference, editor, output)?
                    .map(|(old, body)| {
                        self.retained_body = Some(body);
                        old
                    })
            } else {
                None
            };
        }
        if self
            .retained_body
            .as_mut()
            .is_some_and(|body| previous.is_none() || !body.apply(editor, frame))
        {
            self.retained_body = None;
        }
        if let Some(body) = &mut self.command_body {
            if let Some(history) = editor.history_output() {
                self.displayed_output = history.display_identity();
            }
            if body.screen.dimensions() == (cols, rows)
                && (previous.is_some() || body.first_draw && body.shell_screen.is_some())
            {
                if editor.command_line().is_some() {
                    let mut command = body.screen.clone();
                    if body.first_draw {
                        if body.shell_screen == Some(ShellAckScreen::Retained) {
                            rv_tui::scroll_mode_pager(out, rows, 0, output)?;
                        }
                        *previous = Some(command.clone());
                        body.first_draw = false;
                    }
                    let first =
                        usize::from(rows).saturating_sub(editor.command_line_display_rows());
                    body.scroll_command(
                        out,
                        (cols, rows),
                        editor.command_line_display_rows().saturating_sub(1),
                        previous.as_mut(),
                        output,
                    )?;
                    for row in first as u16..rows {
                        copy_row(&mut command, row, frame, row);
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
                // Ex output scrolls the page before the editor restores the body.
                if let Some(history) = editor.history_output() {
                    if rows >= 2
                        && (rv_tui::narrow_physical_columns(cols).is_some()
                            || body.shell_screen == Some(ShellAckScreen::Retained))
                        && !history.starts_on_blank_screen()
                        && !history.prompt().is_empty()
                    {
                        body.scroll_command(
                            out,
                            (cols, rows),
                            history.minimum_scroll(),
                            previous.as_mut(),
                            output,
                        )?;
                        let scrolled = append_history(out, editor, history, (cols, rows), output)?;
                        if let Some((_, opening_scroll)) = self.opening_file_confirmation.as_mut() {
                            *opening_scroll = opening_scroll.saturating_add(scrolled).min(rows - 1);
                        }
                        self.command_body = None;
                        self.scrolled = None;
                        self.streamed_output = Some(StreamedOutput {
                            identity: history.display_identity(),
                            seen: history.screen_changes().len(),
                            prompt: history.prompt(),
                        });
                        *previous = Some(frame.clone());
                        return Ok(());
                    }
                } else if body.wraps == 0
                    && let Some(mut logical) = body.logical.take()
                {
                    rv_tui::restore_mode_scroll(out, rows, true, output)?;
                    clear_row(&mut logical, 0);
                    clear_row(&mut logical, rows - 1);
                    *previous = Some(logical);
                } else {
                    *previous = None;
                }
            } else {
                *previous = None;
            }
            self.command_body = None;
            self.scrolled = None;
        }
        if self.shell_command_error
            && editor.history_output().is_none()
            && let Some(message) = editor.presentation_message()
        {
            let mut blank = Frame::new(cols, rows);
            let row = rows.saturating_sub(1);
            copy_row(&mut blank, row, frame, row);
            let col = editor
                .ambiwidth()
                .width(message)
                .min(usize::from(cols.saturating_sub(1)));
            blank.set_cursor(Some((col as u16, row)));
            *frame = blank;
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
        } else if rv_tui::narrow_physical_columns(cols).is_some()
            && self.scrolled.is_none()
            && let Some(painted) = narrow_command.try_draw(
                out,
                editor,
                (previous.as_ref(), frame),
                output,
                (completion_changed, false),
            )?
        {
            self.narrow_command = painted;
        } else {
            let restore_command = if rv_tui::narrow_physical_columns(cols).is_some()
                && editor.mode() == Mode::Normal
                && editor.command_line().is_none()
                && editor.presentation_message().is_none()
                && editor.history_output().is_none()
                && let Some(old) = previous.as_mut()
            {
                narrow_command.restore_command_body(out, editor, old, frame, output)?
            } else {
                CommandBodyRestoration::Unchanged
            };
            if matches!(restore_command, CommandBodyRestoration::Scrolled) {
                rv_tui::draw_after_scrolled_command(
                    out,
                    previous.as_ref().unwrap(),
                    frame,
                    editor.presentation_number_gutter_width(),
                    output,
                )?;
            } else {
                rv_tui::draw_with_terminal_output(out, previous.as_ref(), frame, output)?;
                if let CommandBodyRestoration::TemporaryStatus(command) = restore_command {
                    rv_tui::erase_narrow_command_after_status(out, frame, command, output)?;
                }
            }
            if editor.command_line().is_some() && previous.as_ref() == Some(frame) {
                // Waiting for a pending Escape can update the cursor without
                // replacing the command line or the temporary status line.
                self.narrow_command = narrow_command;
            }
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
            pager.lines_displayed = pager
                .lines_displayed
                .saturating_add(pager.lines_left.min(2));
            pager.pending_redraw = pager.lines_left == 1;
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
        let dimensions @ (_, rows) = frame.dimensions();
        let output = super::terminal_output(editor);
        let mut advance = rv_engine::more_advance(key, rows);
        if !quit && advance.is_none() {
            if let Some(back) = rv_engine::more_back(key, rows, true) {
                let page = usize::from(rows.saturating_sub(1));
                let behind = pager
                    .scrollback
                    .as_ref()
                    .map_or(0, |history| history.behind);
                let movement = if page > 0 {
                    back.min(pager.lines_displayed.saturating_sub(page + behind))
                } else {
                    0
                };
                if movement > 0 {
                    let history = pager
                        .scrollback
                        .get_or_insert_with(|| ModeScrollback::new(frame, self.scrolled.is_some()));
                    history.back(out, frame, movement, back == 1, output)?;
                }
                pager.show_prompt(out, dimensions, pager.help || movement > 0, output)?;
            } else if !pager.help {
                pager.help = true;
                rv_tui::draw_mode_pager_prompt(
                    out,
                    dimensions,
                    Some((rv_engine::more_prompt(true), 0)),
                    None,
                    output,
                )?;
            }
            return Ok(PagerResponse::Wait);
        }
        if let Some(count) = advance.as_mut()
            && let Some(history) = pager.scrollback.as_mut()
            && rows > 1
        {
            let replay = (*count).min(history.behind);
            history.forward(out, frame, replay, output)?;
            *count -= replay;
            if *count == 0 {
                pager.show_prompt(out, dimensions, true, output)?;
                return Ok(PagerResponse::Wait);
            }
        }
        rv_tui::draw_mode_pager_prompt(out, dimensions, None, frame.cursor(), output)?;
        if let Some(advance) = advance {
            if let Some(history) = pager
                .scrollback
                .take()
                .filter(|history| history.scrolled > 0)
            {
                if let Some(text) = scrolling_message(editor) {
                    if let Some((mut old, body)) = history.restore(out, frame, editor, output)? {
                        clear_row(&mut old, rows - 1);
                        rv_tui::draw_with_mode_scroll(
                            out,
                            Some(&old),
                            &body.displayed,
                            &text,
                            output,
                        )?;
                        self.replayed_body = Some(body.displayed.clone());
                        self.retained_body = Some(body);
                    } else {
                        rv_tui::draw_with_mode_scroll(out, None, frame, &text, output)?;
                    }
                    self.scrolled = Some(text);
                } else {
                    rv_tui::draw_with_terminal_output(out, None, frame, output)?;
                }
            }
            let pending = usize::from(std::mem::take(&mut pager.pending_redraw));
            pager.lines_displayed = pager.lines_displayed.saturating_add(pending);
            pager.lines_left = advance - pending;
            pager.waiting = pager.lines_left == 0;
            if pager.waiting {
                pager.show_prompt(out, dimensions, true, output)?;
                Ok(PagerResponse::Wait)
            } else {
                Ok(PagerResponse::Continue)
            }
        } else {
            let history = pager.scrollback.take();
            // During the body redraw, Insert consumes the deferred colon
            // while processing the interrupt. The main loop skips one redraw.
            let colon = key == Key::Char(':');
            self.skip_redraw = colon && pager.pending_redraw;
            let command_line = colon && !self.skip_redraw;
            self.pager = None;
            if let Some(history) =
                history.filter(|history| history.scrolled > 0 || history.behind > 0)
            {
                self.scrolled = None;
                if command_line {
                    let mut screen = history.screen;
                    clear_row(&mut screen, rows - 1);
                    self.command_body = Some(CommandBody {
                        screen,
                        logical: None,
                        first_draw: true,
                        wraps: 0,
                        shell_screen: None,
                    });
                } else {
                    self.pending_restore = Some((history, frame.clone()));
                }
            } else if command_line && self.scrolled.is_some() {
                let mut screen = frame.clone();
                screen.scroll_region(0..rows, 1);
                paint_replay_line(&mut screen, frame, rows - 2);
                self.command_body = Some(CommandBody {
                    screen,
                    logical: Some(frame.clone()),
                    first_draw: true,
                    wraps: 0,
                    shell_screen: None,
                });
            }
            Ok(PagerResponse::Quit { command_line })
        }
    }
}

impl StreamedOutput {
    fn update(
        &mut self,
        out: &mut impl Write,
        editor: &Editor,
        history: &HistoryOutput,
        dimensions: (u16, u16),
        output: TerminalOutput<'_>,
    ) -> io::Result<()> {
        let (cols, rows) = dimensions;
        let changes = history.screen_changes();
        let ambiwidth = editor.ambiwidth();
        for change in &changes[self.seen.min(changes.len())..] {
            match change {
                HistoryScreenChange::Forward {
                    lines,
                    highlights,
                    replayed,
                    positioned,
                    prompt,
                } => {
                    let mut cells = message_cells(lines, highlights, cols, ambiwidth);
                    let cursor = rv_tui::replay_scrolled_messages(
                        out,
                        cols,
                        rows,
                        positioned_cells(positioned, cols, ambiwidth)
                            .chain(cells.by_ref().take(*replayed).map(|cells| vec![(0, cells)])),
                        output,
                    )?;
                    rv_tui::append_scrolled_messages(
                        out,
                        dimensions,
                        rows - 1,
                        cursor,
                        cells.chain(prompt_cells(prompt, cols, ambiwidth)),
                        output,
                    )?;
                    self.prompt = prompt;
                }
                HistoryScreenChange::Backward {
                    lines,
                    highlights,
                    insert,
                    moved,
                    positioned,
                    ..
                } => {
                    let mut cursor = None;
                    if *moved {
                        if *insert {
                            rv_tui::restore_mode_scroll_rows(out, rows, 1, false, output)?;
                        }
                        if positioned.is_empty() {
                            let count =
                                if *insert { 1 } else { lines.len() }.min(usize::from(rows - 1));
                            rv_tui::replay_message_rows(
                                out,
                                0,
                                message_cells(&lines[..count], highlights, cols, ambiwidth),
                                !insert,
                                output,
                            )?;
                        } else {
                            cursor = rv_tui::replay_positioned_messages(
                                out,
                                cols,
                                positioned_cells(positioned, cols, ambiwidth)
                                    .take(usize::from(rows - 1)),
                                !insert,
                                output,
                            )?;
                        }
                    }
                    let prompt = rv_engine::more_prompt(false);
                    if !insert && cursor.is_some() {
                        rv_tui::append_scrolled_messages(
                            out,
                            dimensions,
                            rows - 1,
                            cursor,
                            prompt_cells(prompt, cols, ambiwidth),
                            output,
                        )?;
                        self.prompt = prompt;
                    } else {
                        self.replace_prompt(out, dimensions, prompt, output)?;
                    }
                }
                HistoryScreenChange::Replace {
                    rows_back,
                    lines,
                    highlights,
                } => {
                    let row = usize::from(rows).saturating_sub(1 + rows_back) as u16;
                    rv_tui::replay_message_rows(
                        out,
                        row,
                        message_cells(lines, highlights, cols, ambiwidth)
                            .take(usize::from(rows - 1 - row)),
                        false,
                        output,
                    )?;
                }
                HistoryScreenChange::Prompt { text, clear } => {
                    let width = usize::from(cols);
                    let clipped = &text[..text.len().min(width)];
                    let prior = &self.prompt[..self.prompt.len().min(width)];
                    if !clear && let Some(tail) = clipped.strip_prefix(prior) {
                        if !tail.is_empty() {
                            rv_tui::extend_mode_pager_prompt(out, tail, output)?;
                        }
                        self.prompt = text;
                    } else {
                        self.replace_prompt(out, dimensions, text, output)?;
                    }
                }
                HistoryScreenChange::Resize { more, .. } => {
                    if *more {
                        let prefix = rv_engine::more_prompt(false).len() as u16;
                        let help = rv_engine::more_prompt(true);
                        rv_tui::draw_mode_pager_prompt(
                            out,
                            dimensions,
                            Some((help, prefix)),
                            None,
                            output,
                        )?;
                        self.prompt = help;
                    }
                }
            }
        }
        self.seen = changes.len();
        Ok(())
    }

    fn replace_prompt(
        &mut self,
        out: &mut impl Write,
        dimensions: (u16, u16),
        prompt: &'static str,
        output: TerminalOutput<'_>,
    ) -> io::Result<()> {
        rv_tui::draw_mode_pager_prompt(out, dimensions, None, None, output)?;
        rv_tui::draw_mode_pager_prompt(out, dimensions, Some((prompt, 0)), None, output)?;
        self.prompt = prompt;
        Ok(())
    }
}

fn positioned_cells(
    rows: &[Vec<rv_engine::HistoryReplayChunk>],
    cols: u16,
    ambiwidth: rv_engine::Ambiwidth,
) -> impl Iterator<Item = Vec<(u16, Vec<Cell>)>> {
    rows.iter().map(move |row| {
        row.iter()
            .filter(|chunk| chunk.column < cols && !chunk.text.is_empty())
            .map(|chunk| {
                let cells = rv_view::history_line_cells(
                    &chunk.text,
                    cols.saturating_sub(chunk.column),
                    ambiwidth,
                    &chunk.highlights,
                )
                .collect();
                (chunk.column, cells)
            })
            .collect()
    })
}

fn message_cells<'a>(
    lines: &'a [String],
    highlights: &'a BTreeMap<usize, Vec<rv_engine::MessageHighlight>>,
    cols: u16,
    ambiwidth: rv_engine::Ambiwidth,
) -> impl Iterator<Item = Vec<Cell>> + 'a {
    lines.iter().enumerate().map(move |(index, line)| {
        rv_view::history_line_cells(
            line,
            cols,
            ambiwidth,
            highlights.get(&index).map_or(&[], Vec::as_slice),
        )
        .collect()
    })
}

fn prompt_cells(
    prompt: &str,
    cols: u16,
    ambiwidth: rv_engine::Ambiwidth,
) -> impl Iterator<Item = Vec<Cell>> + '_ {
    prompt
        .as_bytes()
        .chunks(usize::from(cols).max(1))
        .map(move |chunk| {
            let line = std::str::from_utf8(chunk).expect("ASCII message prompt");
            rv_view::history_line_cells(line, cols, ambiwidth, &[])
                .map(|mut cell| {
                    cell.style = Style::MessagePrompt;
                    cell
                })
                .collect()
        })
}

fn append_history(
    out: &mut impl Write,
    editor: &Editor,
    history: &HistoryOutput,
    dimensions: (u16, u16),
    output: TerminalOutput<'_>,
) -> io::Result<u16> {
    let cols = dimensions.0;
    let rows = dimensions.1;
    let start = usize::from(rows - 1).saturating_sub(history.minimum_scroll());
    let prompt_rows = history.prompt().len().div_ceil(usize::from(cols).max(1));
    let scrolled = (history.shown() + prompt_rows)
        .saturating_sub(usize::from(rows) - start)
        .min(usize::from(rows - 1));
    let ambiwidth = editor.ambiwidth();
    let lines = history.lines()[..history.shown()]
        .iter()
        .enumerate()
        .map(|(row, line)| {
            rv_view::history_line_cells(line, cols, ambiwidth, &history.highlights_on_line(row))
                .collect::<Vec<_>>()
        });
    rv_tui::append_scrolled_messages(
        out,
        dimensions,
        start as u16,
        None,
        lines.chain(prompt_cells(history.prompt(), cols, ambiwidth)),
        output,
    )?;
    Ok(scrolled as u16)
}

impl ModePager {
    fn show_prompt(
        &mut self,
        out: &mut impl Write,
        dimensions: (u16, u16),
        refresh: bool,
        output: TerminalOutput<'_>,
    ) -> io::Result<()> {
        if refresh {
            if self.help {
                rv_tui::draw_mode_pager_prompt(out, dimensions, None, None, output)?;
            }
            rv_tui::draw_mode_pager_prompt(
                out,
                dimensions,
                Some((rv_engine::more_prompt(false), 0)),
                None,
                output,
            )?;
            self.help = false;
        }
        Ok(())
    }
}

impl ModeScrollback {
    fn new(frame: &Frame, scrolled: bool) -> Self {
        let (_, rows) = frame.dimensions();
        let mut screen = frame.clone();
        screen.set_cursor(None);
        if scrolled {
            screen.scroll_region(0..rows, 1);
        }
        Self {
            screen,
            behind: 0,
            scrolled: 0,
            resized: false,
        }
    }

    fn resize(&mut self, cols: u16, rows: u16, help: bool) {
        self.resized = true;
        let (old_cols, old_rows) = self.screen.dimensions();
        if (cols, rows) != (old_cols, old_rows) {
            let mut clipped = Frame::new(cols, rows);
            for row in 0..rows.min(old_rows.saturating_sub(1)) {
                copy_row(&mut clipped, row, &self.screen, row);
            }
            if (1..rows).contains(&old_rows) {
                for (col, byte) in rv_engine::more_prompt(help)
                    .bytes()
                    .take(usize::from(cols.min(old_cols)))
                    .enumerate()
                {
                    clipped.set_cell(col as u16, old_rows - 1, Cell::new(char::from(byte), 1));
                }
            }
            self.screen = clipped;
        }
    }

    fn back(
        &mut self,
        out: &mut impl Write,
        logical: &Frame,
        movement: usize,
        single: bool,
        output: TerminalOutput<'_>,
    ) -> io::Result<()> {
        let (_, rows) = logical.dimensions();
        let page = rows.saturating_sub(1);
        let mut screen;
        let previous = if single {
            rv_tui::restore_mode_scroll_rows(out, rows, 1, false, output)?;
            self.screen.scroll_region(0..rows, -1);
            screen = self.screen.clone();
            paint_replay_line(&mut screen, logical, 0);
            Some(&self.screen)
        } else {
            self.scrolled = self.scrolled.saturating_add(page);
            screen = Frame::new(logical.dimensions().0, rows);
            for row in 0..page {
                paint_replay_line(&mut screen, logical, row);
            }
            None
        };
        clear_row(&mut screen, page);
        rv_tui::draw_with_terminal_output(out, previous, &screen, output)?;
        self.screen = screen;
        self.behind += movement;
        Ok(())
    }

    fn forward(
        &mut self,
        out: &mut impl Write,
        logical: &Frame,
        movement: usize,
        output: TerminalOutput<'_>,
    ) -> io::Result<()> {
        if movement == 0 {
            return Ok(());
        }
        let (_, rows) = logical.dimensions();
        let page = rows.saturating_sub(1);
        let shift = movement.min(usize::from(page)) as u16;
        rv_tui::scroll_mode_pager(out, rows, shift, output)?;
        clear_row(&mut self.screen, page);
        self.screen.scroll_region(0..rows, i32::from(shift));
        let mut screen = self.screen.clone();
        for row in page - shift..page {
            paint_replay_line(&mut screen, logical, row);
        }
        rv_tui::draw_with_terminal_output(out, Some(&self.screen), &screen, output)?;
        self.screen = screen;
        self.behind -= movement;
        self.scrolled = self
            .scrolled
            .saturating_add(u16::try_from(movement).unwrap_or(u16::MAX));
        Ok(())
    }

    fn restore(
        mut self,
        out: &mut impl Write,
        logical: &Frame,
        editor: &Editor,
        output: TerminalOutput<'_>,
    ) -> io::Result<Option<(Frame, RetainedBody)>> {
        let (_, rows) = logical.dimensions();
        let count = self.scrolled.saturating_add(1);
        if self.resized || count > rows.saturating_sub(5) {
            return Ok(None);
        }

        rv_tui::restore_mode_scroll_rows(out, rows, count, false, output)?;
        self.screen.scroll_region(0..rows, -i32::from(count));
        let mut first_kept = count;
        while logical.wraps_after(first_kept - 1) {
            first_kept += 1;
        }
        let mut displayed = logical.clone();
        for row in first_kept..rows - 1 {
            if logical.cell(0, row).unwrap().style != Style::EndOfBuffer {
                copy_row(&mut displayed, row, &self.screen, row);
            }
        }
        let body = RetainedBody {
            reference: logical.clone(),
            displayed,
            body: body_id(editor),
            viewport: editor.presentation_viewport(),
        };
        Ok(Some((self.screen, body)))
    }
}

impl RetainedBody {
    fn apply(&mut self, editor: &Editor, frame: &mut Frame) -> bool {
        let (cols, rows) = frame.dimensions();
        if (cols, rows) != self.reference.dimensions()
            || self.body != body_id(editor)
            || self.viewport != editor.presentation_viewport()
        {
            return false;
        }
        let mut retained = false;
        for row in 0..rows.saturating_sub(1) {
            if (0..cols).all(|col| self.reference.cell(col, row) == self.displayed.cell(col, row)) {
                continue;
            }
            if (0..cols).all(|col| self.reference.cell(col, row) == frame.cell(col, row)) {
                copy_row(frame, row, &self.displayed, row);
                retained = true;
            } else {
                copy_row(&mut self.displayed, row, &self.reference, row);
            }
        }
        retained
    }
}

fn paint_replay_line(screen: &mut Frame, logical: &Frame, row: u16) {
    let (cols, rows) = logical.dimensions();
    let end = (0..cols)
        .rfind(|&col| logical.cell(col, rows - 1).unwrap().text != " ")
        .map_or(0, |col| col + 1);
    for col in 0..end {
        let mut cell = logical.cell(col, rows - 1).unwrap().clone();
        cell.style = Style::ModeMessage;
        screen.set_cell(col, row, cell);
    }
}

fn copy_row(target: &mut Frame, row: u16, source: &Frame, source_row: u16) {
    for col in 0..target.dimensions().0.min(source.dimensions().0) {
        target.set_cell(col, row, source.cell(col, source_row).unwrap().clone());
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
