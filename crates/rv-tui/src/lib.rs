//! crosstermによる端末の境界とFrameの差分出力。
mod input;
mod narrow_completion;
mod startup_question;
mod terminal_parameters;
pub use input::{DecodedInput, InputDecoder};
pub use narrow_completion::{
    WildmenuBefore, draw_narrow_completion, draw_narrow_wildmenu, restore_narrow_status_line,
};
pub use startup_question::{
    CookedQuestion, CookedQuestionErase, CookedQuestionPrefix, draw_buffered_startup_question,
};
use std::io::{self, Write};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{
        DisableBracketedPaste, DisableFocusChange, EnableBracketedPaste, EnableFocusChange,
        KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
    },
    execute, queue,
    style::{
        Attribute, Color, Colored, Print, ResetColor, SetAttribute, SetBackgroundColor,
        SetForegroundColor,
    },
    terminal::{
        self, BeginSynchronizedUpdate, Clear, ClearType, EndSynchronizedUpdate,
        EnterAlternateScreen, LeaveAlternateScreen, ScrollDown, ScrollUp,
    },
};
use rv_view::{Cell, Frame, Style};

pub use crossterm::event::{
    Event as TerminalEvent, KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers, poll,
    read,
};
const MIN_COLUMNS: u16 = 12;

/// The editor's logical screen size, with Vim's minimum column count.
pub fn size() -> io::Result<(u16, u16)> {
    terminal::size().map(|(cols, rows)| (cols.max(MIN_COLUMNS), rows))
}

/// The physical width when it is narrower than a minimum-width logical frame.
pub fn narrow_physical_columns(logical: u16) -> Option<u16> {
    if logical != MIN_COLUMNS {
        return None;
    }
    terminal::size()
        .ok()
        .map(|(cols, _)| cols)
        .filter(|&cols| cols < MIN_COLUMNS)
}

pub struct Terminal {
    keyboard_pushed: std::cell::Cell<bool>,
}

#[derive(Clone, Copy, Default)]
pub struct CookedScreen<'a> {
    pub leave: Option<&'a [u8]>,
    pub enter: Option<&'a [u8]>,
}

impl Terminal {
    pub fn enter() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let terminal = Self {
            keyboard_pushed: std::cell::Cell::new(false),
        };
        let mut out = io::stdout().lock();
        queue!(
            out,
            EnterAlternateScreen,
            EnableBracketedPaste,
            EnableFocusChange
        )?;
        terminal.push_keyboard(&mut out)?;
        execute!(out, Hide)?;
        Ok(terminal)
    }

    fn push_keyboard(&self, out: &mut impl Write) -> io::Result<()> {
        if !self.keyboard_pushed.get() {
            queue!(
                out,
                PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
            )?;
            self.keyboard_pushed.set(true);
        }
        Ok(())
    }

    fn pop_keyboard(&self, out: &mut impl Write) -> io::Result<()> {
        if self.keyboard_pushed.get() {
            queue!(out, PopKeyboardEnhancementFlags)?;
            self.keyboard_pushed.set(false);
        }
        Ok(())
    }

    pub fn restore(&self) -> io::Result<()> {
        self.leave_screen(None)
    }

    fn leave_screen(&self, code: Option<&[u8]>) -> io::Result<()> {
        let screen = (|| {
            let mut out = io::stdout().lock();
            self.pop_keyboard(&mut out)?;
            queue!(
                out,
                DisableBracketedPaste,
                DisableFocusChange,
                SetAttribute(Attribute::NoReverse),
                ResetColor,
                Show
            )?;
            if let Some(code) = code {
                out.write_all(code)?;
            } else {
                queue!(out, LeaveAlternateScreen)?;
            }
            out.flush()
        })();
        let raw = terminal::disable_raw_mode();
        screen.and(raw)
    }

    /// 呼出側は、callback中に端末入力の別readerが動かないようにする。
    pub fn with_cooked_mode<T>(&self, work: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
        self.with_cooked_screen(CookedScreen::default(), work)
    }

    pub fn with_cooked_screen<T>(
        &self,
        screen: CookedScreen<'_>,
        work: impl FnOnce() -> io::Result<T>,
    ) -> io::Result<T> {
        self.with_cooked_terminal(Some(screen), work)
    }

    pub fn with_cooked_input<T>(&self, work: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
        self.with_cooked_terminal(None, work)
    }

    fn with_cooked_terminal<T>(
        &self,
        screen: Option<CookedScreen<'_>>,
        work: impl FnOnce() -> io::Result<T>,
    ) -> io::Result<T> {
        let mut resume = CookedResume {
            terminal: self,
            cooked: None,
            tty: None,
            pending: true,
            screen,
        };
        if let Some(screen) = screen {
            self.leave_screen(screen.leave)?;
        } else {
            terminal::disable_raw_mode()?;
            let mut out = io::stdout().lock();
            self.pop_keyboard(&mut out)?;
            execute!(out, DisableBracketedPaste, DisableFocusChange, Show)?;
        }
        resume.cooked = Some(match rustix::termios::tcgetattr(io::stdin()) {
            Ok(attributes) => attributes,
            Err(stdin_error) => {
                let tty = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open("/dev/tty")
                    .map_err(|error| {
                        io::Error::other(format!(
                            "端末属性を取得できません: stdin: {stdin_error}; /dev/tty: {error}"
                        ))
                    })?;
                let attributes = rustix::termios::tcgetattr(&tty)?;
                resume.tty = Some(tty);
                attributes
            }
        });
        let result = work();
        let restored = resume.restore();
        match (result, restored) {
            (Ok(value), Ok(())) => Ok(value),
            (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
            (Err(work), Err(restore)) => Err(io::Error::other(format!(
                "{work}; 端末の再開にも失敗しました: {restore}"
            ))),
        }
    }
}

struct CookedResume<'a> {
    terminal: &'a Terminal,
    cooked: Option<rustix::termios::Termios>,
    tty: Option<std::fs::File>,
    pending: bool,
    screen: Option<CookedScreen<'a>>,
}
impl CookedResume<'_> {
    fn restore(&mut self) -> io::Result<()> {
        self.pending = false;
        if let Some(cooked) = &self.cooked {
            if let Some(tty) = &self.tty {
                rustix::termios::tcsetattr(tty, rustix::termios::OptionalActions::Now, cooked)?;
            } else {
                rustix::termios::tcsetattr(
                    io::stdin(),
                    rustix::termios::OptionalActions::Now,
                    cooked,
                )?;
            }
        }
        terminal::enable_raw_mode()?;
        let mut out = io::stdout().lock();
        if let Some(screen) = self.screen {
            if let Some(code) = screen.enter {
                out.write_all(code)?;
            } else {
                queue!(out, EnterAlternateScreen)?;
            }
            self.terminal.push_keyboard(&mut out)?;
            execute!(out, EnableBracketedPaste, EnableFocusChange, Hide)?;
        } else {
            self.terminal.push_keyboard(&mut out)?;
            execute!(out, EnableBracketedPaste, EnableFocusChange)?;
        }
        Ok(())
    }
}
impl Drop for CookedResume<'_> {
    fn drop(&mut self) {
        if self.pending
            && let Err(error) = self.restore()
        {
            eprintln!("端末の再開に失敗しました: {error}");
        }
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        if let Err(error) = self.restore() {
            eprintln!("端末の復元に失敗しました: {error}");
        }
    }
}

/// Use raw input without entering or clearing the alternate screen.
pub fn with_raw_input<T>(work: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
    if terminal::is_raw_mode_enabled()? {
        return work();
    }
    terminal::enable_raw_mode()?;
    let mut guard = RawModeRestore { pending: true };
    let result = work();
    let restored = guard.restore();
    match (result, restored) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
        (Err(work), Err(restore)) => Err(io::Error::other(format!(
            "{work}; 端末入力の復元にも失敗しました: {restore}"
        ))),
    }
}
struct RawModeRestore {
    pending: bool,
}
impl RawModeRestore {
    fn restore(&mut self) -> io::Result<()> {
        self.pending = false;
        terminal::disable_raw_mode()
    }
}
impl Drop for RawModeRestore {
    fn drop(&mut self) {
        if self.pending
            && let Err(error) = self.restore()
        {
            eprintln!("端末入力の復元に失敗しました: {error}");
        }
    }
}

/// The opening filename is printed before the deferred terminal codes are flushed.
pub fn startup_read_prefix_bytes(out: &mut impl Write, name: &[u8]) -> io::Result<()> {
    out.write_all(b"\"")?;
    out.write_all(name)?;
    out.write_all(b"\" ")?;
    out.flush()
}
pub fn startup_edit_read_prefix(out: &mut impl Write, prefix: &[u8], rows: u16) -> io::Result<()> {
    queue!(
        out,
        Hide,
        Clear(ClearType::FromCursorDown),
        MoveTo(0, rows.saturating_sub(1)),
        Clear(ClearType::FromCursorDown)
    )?;
    out.write_all(prefix)?;
    queue!(out, Clear(ClearType::FromCursorDown))?;
    out.flush()
}

pub fn startup_initial_edit_read_prefix(
    out: &mut impl Write,
    prefix: &[u8],
    hide: Option<&[u8]>,
    erase: &[u8],
) -> io::Result<()> {
    out.write_all(prefix)?;
    out.write_all(hide.unwrap_or(b"\x1b[?25l"))?;
    out.write_all(erase)?;
    out.flush()
}

pub fn clear_initial_edit_read_prefix(out: &mut impl Write, erase: &[u8]) -> io::Result<()> {
    out.write_all(b"\r")?;
    out.write_all(erase)?;
    out.flush()
}
pub fn startup_read_report_bytes(
    out: &mut impl Write,
    report: &[u8],
    clear: bool,
) -> io::Result<()> {
    queue!(out, Hide)?;
    out.write_all(report)?;
    if clear {
        queue!(
            out,
            Clear(ClearType::FromCursorDown),
            Print("\r"),
            Clear(ClearType::FromCursorDown)
        )?;
    }
    queue!(out, Print("\r\n"), Clear(ClearType::FromCursorDown))?;
    out.flush()
}

pub fn write_startup_output_line(out: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    out.write_all(bytes)?;
    queue!(out, Clear(ClearType::FromCursorDown), Print("\r\n"))
}

pub fn finish_startup_redraw(
    out: &mut impl Write,
    clear_from: Option<(u16, u16)>,
    cursor: (u16, u16),
) -> io::Result<()> {
    if let Some((col, row)) = clear_from {
        queue!(out, MoveTo(col, row))?;
    }
    queue!(
        out,
        Clear(ClearType::FromCursorDown),
        MoveTo(cursor.0, cursor.1),
        Show
    )?;
    out.flush()
}

/// Reposition after a cooked read observes a new terminal size.
pub fn position_startup_prompt(out: &mut impl Write, rows: u16) -> io::Result<()> {
    queue!(
        out,
        Hide,
        Clear(ClearType::FromCursorDown),
        MoveTo(0, rows.saturating_sub(1)),
        Clear(ClearType::FromCursorDown),
        Show
    )?;
    out.flush()
}

pub fn scroll_startup_body(
    out: &mut impl Write,
    amount: i32,
    height: u16,
    rows: u16,
) -> io::Result<()> {
    write!(out, "\x1b[1;{height}r\x1b[1;1H")?;
    let operation = if amount > 0 { 'M' } else { 'L' };
    write!(
        out,
        "\x1b[{}{operation}\x1b[1;{rows}r",
        amount.unsigned_abs()
    )
}

/// Finish an initial confirmation when the sourced command exits before termcap.
pub fn finish_startup_confirmation(out: &mut impl Write) -> io::Result<()> {
    queue!(
        out,
        Print("\r"),
        Clear(ClearType::FromCursorDown),
        ResetColor,
        Show
    )?;
    out.flush()
}

/// A cooked response without a newline leaves Native's hit-return pending.
pub fn startup_confirmation_ack_bytes(
    out: &mut impl Write,
    report: Option<&[u8]>,
    new_file: bool,
) -> io::Result<()> {
    queue!(out, Hide)?;
    if new_file && let Some(report) = report {
        out.write_all(report)?;
        queue!(out, Clear(ClearType::FromCursorDown))?;
    }
    queue!(out, Print("\r"), Clear(ClearType::FromCursorDown))?;
    if let Some(report) = report {
        if !new_file {
            out.write_all(report)?;
        }
        queue!(out, Print("\r\n"), Clear(ClearType::FromCursorDown))?;
    }
    queue!(out, Print("Press ENTER or type command to continue"), Show)?;
    out.flush()
}

/// Append an interrupted source diagnostic to the cooked startup screen.
pub fn startup_interrupt(
    out: &mut impl Write,
    source: &std::path::Path,
    line: usize,
) -> io::Result<()> {
    write!(out, "Error detected while processing {}:", source.display())?;
    queue!(
        out,
        Hide,
        Clear(ClearType::FromCursorDown),
        Print("\r"),
        Clear(ClearType::FromCursorDown),
        Print(format!(
            "\r\nline {line:4}:\r\nInterrupted\r\nInterrupted\r\nInterrupt: Press ENTER or type command to continue"
        )),
        Show
    )?;
    out.flush()
}

pub fn startup_silent_interrupt(
    out: &mut impl Write,
    source_header: &[u8],
    line: usize,
    errors_suppressed: bool,
) -> io::Result<()> {
    out.write_all(source_header)?;
    queue!(out, Hide, Clear(ClearType::FromCursorDown), Print("\r\n"))?;
    write_startup_output_line(out, format!("line {line:4}:").as_bytes())?;
    write_startup_output_line(out, b"Interrupted")?;
    if !errors_suppressed {
        write_startup_output_line(out, b"Interrupted")?;
    }
    queue!(
        out,
        Print("Interrupt: Press ENTER or type command to continue"),
        Show
    )?;
    out.flush()
}

/// Show an interrupted initial open before entering the alternate screen.
///
/// `read_started` tells whether the file had been opened and reading begun
/// when Ctrl-C arrived. As in Vim, an interrupt during reading reports
/// `Interrupted`, while one before the open completes reports the failed open
/// as `[Permission Denied]`.
pub fn startup_read_interrupt_at_stage(
    out: &mut impl Write,
    name: &[u8],
    source: &std::path::Path,
    line: usize,
    read_started: bool,
) -> io::Result<()> {
    out.write_all(b"\"")?;
    out.write_all(name)?;
    out.write_all(if read_started {
        b"\" Interrupted"
    } else {
        b"\" [Permission Denied]"
    })?;
    queue!(
        out,
        Hide,
        Clear(ClearType::FromCursorDown),
        Print(format!(
            "\r\nError detected while processing {}:",
            source.display()
        )),
        Clear(ClearType::FromCursorDown),
        Print(format!("\r\nline {line:4}:")),
        Clear(ClearType::FromCursorDown),
        Print("\r\nInterrupted"),
        Clear(ClearType::FromCursorDown),
        Print("\nInterrupt: Press ENTER or type command to continue"),
        Show
    )?;
    out.flush()
}

#[derive(Clone, Copy)]
pub struct StartupCursorQuery<'a> {
    pub request: &'a [u8],
    pub check_width: bool,
}

#[derive(Clone, Copy, Default)]
pub struct TerminalOutput<'a> {
    pub synchronized_output: bool,
    pub clear_screen: Option<&'a [u8]>,
    pub cursor_address: Option<&'a [u8]>,
    pub clear_to_end_of_line: Option<&'a [u8]>,
    pub hide_cursor: Option<&'a [u8]>,
    pub show_cursor: Option<&'a [u8]>,
    pub reset_attributes: Option<&'a [u8]>,
    pub bold_attributes: Option<&'a [u8]>,
    pub reverse_attributes: Option<&'a [u8]>,
    pub color_count: Option<i64>,
    pub syntax_colors: Option<&'a rv_view::SyntaxColors>,
    pub foreground_color: Option<&'a [u8]>,
    pub background_color: Option<&'a [u8]>,
    pub opening_file_report_name: Option<&'a [Cell]>,
    pub startup_cursor_query: Option<StartupCursorQuery<'a>>,
}

#[derive(Default, PartialEq, Eq)]
struct CellAttributes {
    foreground: Option<Color>,
    background: Option<Color>,
    bold: bool,
    italic: bool,
    reversed: bool,
    underlined: bool,
}

fn supports_palette(count: Option<i64>) -> bool {
    count.is_none_or(|n| n >= 256) && !Colored::ansi_color_disabled_memoized()
}

fn cell_attributes(
    style: Style,
    color_count: Option<i64>,
    syntax_colors: Option<&rv_view::SyntaxColors>,
) -> CellAttributes {
    static DEFAULT_SYNTAX_COLORS: std::sync::LazyLock<rv_view::SyntaxColors> =
        std::sync::LazyLock::new(Default::default);
    let pair = |fg, bg, bold| CellAttributes {
        foreground: Some(Color::AnsiValue(fg)),
        background: Some(Color::AnsiValue(bg)),
        bold,
        ..CellAttributes::default()
    };
    if let Some(colors) = syntax_colors
        && let Some(p) = colors.palette()
        && supports_palette(color_count)
    {
        use rv_view::DiagnosticSeverity;
        return match style {
            Style::Normal => pair(p.text, p.background, false),
            Style::TreeBody => pair(p.text, p.panel, false),
            Style::TreeMuted => pair(p.muted, p.panel, false),
            Style::TreeFolder => pair(p.function, p.panel, true),
            Style::TreeSelected => pair(p.background, p.accent, true),
            Style::TreeCurrent => pair(p.accent, p.panel, true),
            Style::TreeAdded => pair(p.string, p.panel, true),
            Style::TreeChanged => pair(p.constant, p.panel, true),
            Style::TreeRemoved => pair(p.warning, p.panel, true),
            Style::DiffFile | Style::TabLineSel | Style::StatusLine => {
                pair(p.background, p.accent, true)
            }
            Style::DiffHunk | Style::CursorLineNumber => pair(p.accent, p.panel, true),
            Style::DiffGutter
            | Style::LineNumber
            | Style::VertSplit
            | Style::TabLineFill
            | Style::StatusLineNC
            | Style::TabLine => pair(p.muted, p.panel, false),
            Style::DiffAdded => pair(p.string, p.added, false),
            Style::DiffRemoved => pair(p.warning, p.removed, false),
            Style::DiffAddedText => pair(p.background, p.string, true),
            Style::DiffRemovedText | Style::ErrorMessage => pair(p.background, p.warning, true),
            Style::EndOfBuffer => pair(p.muted, p.background, false),
            Style::Visual | Style::QuickFixLine => pair(p.text, p.selection, false),
            Style::CursorLine | Style::PopupMenu => pair(p.text, p.panel, false),
            Style::PopupMenuSelected | Style::WildMenu => pair(p.background, p.accent, true),
            Style::Search => pair(p.background, p.constant, false),
            Style::IncSearch => pair(p.background, p.keyword, true),
            Style::Title | Style::MessageTitle => pair(p.function, p.background, true),
            Style::ModeMessage | Style::MessagePrompt => pair(p.accent, p.background, true),
            Style::WarningMessage => pair(p.warning, p.background, true),
            Style::SpecialKey => pair(p.keyword, p.background, false),
            Style::Diagnostic(severity) => {
                let fg = match severity {
                    DiagnosticSeverity::Error => p.warning,
                    DiagnosticSeverity::Warning => p.constant,
                    DiagnosticSeverity::Information | DiagnosticSeverity::Hint => p.accent,
                };
                CellAttributes {
                    underlined: true,
                    ..pair(fg, p.background, false)
                }
            }
            Style::Syntax(kind) => {
                let syntax = colors.style(kind);
                CellAttributes {
                    italic: syntax.cterm.italic(),
                    underlined: syntax.cterm.underline(),
                    reversed: syntax.cterm.reverse(),
                    ..pair(
                        syntax.foreground.unwrap_or(p.text),
                        syntax.background.unwrap_or(p.background),
                        syntax.cterm.bold(),
                    )
                }
            }
        };
    }
    let mut attrs = CellAttributes::default();
    match style {
        Style::Normal | Style::TreeBody => {}
        Style::TreeSelected => attrs.reversed = true,
        Style::TreeMuted => {}
        Style::TreeFolder
        | Style::TreeCurrent
        | Style::TreeAdded
        | Style::TreeChanged
        | Style::TreeRemoved => {
            attrs.bold = true;
            if !matches!(color_count, Some(..=7)) {
                attrs.foreground = Some(match style {
                    Style::TreeFolder => Color::Blue,
                    Style::TreeCurrent => Color::Cyan,
                    Style::TreeAdded => Color::Green,
                    Style::TreeChanged => Color::Yellow,
                    _ => Color::Red,
                });
            }
        }
        Style::DiffFile => return pair(231, 24, true),
        Style::DiffHunk => return pair(117, 236, false),
        Style::DiffGutter => return pair(250, 235, false),
        Style::DiffAdded => return pair(157, 22, false),
        Style::DiffRemoved => return pair(224, 52, false),
        Style::DiffAddedText => return pair(16, 120, true),
        Style::DiffRemovedText => return pair(16, 210, true),
        Style::MessageTitle | Style::SpecialKey if matches!(color_count, Some(..=1)) => {
            attrs.bold = true;
        }
        Style::MessageTitle => attrs.foreground = Some(Color::DarkMagenta),
        Style::MessagePrompt => attrs.foreground = Some(Color::DarkGreen),
        Style::ModeMessage => attrs.bold = true,
        Style::SpecialKey => {
            attrs.foreground = Some(match color_count {
                // Vim uses its fallback color table for these color counts.
                Some(2..=7 | 9..=15 | 17..=87 | 89..=255) => Color::DarkRed,
                _ => Color::DarkBlue,
            });
        }
        Style::Visual => attrs.reversed = true,
        Style::CursorLine => attrs.underlined = true,
        Style::LineNumber | Style::CursorLineNumber => {
            let current = style == Style::CursorLineNumber;
            if matches!(color_count, Some(..=1)) {
                attrs.bold = current;
                attrs.underlined = !current;
            } else {
                attrs.underlined = current;
                attrs.foreground = Some(match color_count {
                    Some(2..=7) => Color::DarkCyan,
                    Some(8..=16) => Color::DarkYellow,
                    Some(88) => Color::AnsiValue(32),
                    Some(17..=87 | 89..=255) => Color::DarkCyan,
                    _ => Color::AnsiValue(130),
                });
            }
        }
        Style::Syntax(kind) => {
            let style = syntax_colors
                .filter(|c| c.palette().is_none() || color_count.is_none_or(|n| n >= 256))
                .unwrap_or(&DEFAULT_SYNTAX_COLORS)
                .style(kind);
            let monochrome = matches!(color_count, Some(..=1));
            let set = if monochrome { style.term } else { style.cterm };
            attrs.bold = set.bold();
            attrs.italic = set.italic();
            attrs.underlined = set.underline();
            attrs.reversed = set.reverse();
            if !monochrome {
                attrs.foreground = style.foreground.map(Color::AnsiValue);
                attrs.background = style.background.map(Color::AnsiValue);
            }
        }
        // Like Vim's SpellBad family: underlined everywhere, colored when the
        // terminal reports colors.
        Style::Diagnostic(severity) => {
            use rv_view::DiagnosticSeverity;
            attrs.underlined = true;
            if !matches!(color_count, Some(..=1)) {
                attrs.foreground = Some(match severity {
                    DiagnosticSeverity::Error => Color::Red,
                    DiagnosticSeverity::Warning => Color::DarkYellow,
                    DiagnosticSeverity::Information | DiagnosticSeverity::Hint => Color::DarkCyan,
                });
            }
        }
        Style::WildMenu | Style::StatusLine => {
            attrs.bold = true;
            attrs.reversed = true;
        }
        // Vim's default StatusLineNC, VertSplit and TabLineFill.
        Style::StatusLineNC | Style::VertSplit | Style::TabLineFill => attrs.reversed = true,
        Style::TabLineSel => attrs.bold = true,
        // Vim's default TabLine: underlined black on light grey.
        Style::TabLine => {
            attrs.underlined = true;
            if !matches!(color_count, Some(..=7)) {
                attrs.foreground = Some(Color::Black);
                attrs.background = Some(Color::Grey);
            }
        }
        // Vim's default Title (term=bold ctermfg=DarkMagenta).
        Style::Title if matches!(color_count, Some(..=1)) => attrs.bold = true,
        Style::Title => attrs.foreground = Some(Color::DarkMagenta),
        // Vim's default ErrorMsg (term=standout ctermbg=DarkRed ctermfg=White).
        Style::ErrorMessage if matches!(color_count, Some(..=1)) => attrs.reversed = true,
        Style::ErrorMessage => {
            attrs.foreground = Some(Color::White);
            attrs.background = Some(Color::DarkRed);
        }
        // Vim's default WarningMsg (term=standout ctermfg=DarkRed).
        Style::WarningMessage if matches!(color_count, Some(..=1)) => attrs.reversed = true,
        Style::WarningMessage => attrs.foreground = Some(Color::DarkRed),
        // Vim's default Pmenu and PmenuSel colors.
        Style::PopupMenu => match color_count {
            Some(..=7) => attrs.reversed = true,
            _ => {
                attrs.foreground = Some(Color::Black);
                attrs.background = Some(Color::Magenta);
            }
        },
        Style::PopupMenuSelected => match color_count {
            Some(..=7) => attrs.bold = true,
            _ => {
                attrs.foreground = Some(Color::Black);
                attrs.background = Some(Color::Grey);
            }
        },
        Style::EndOfBuffer => match color_count {
            Some(..=1) => attrs.bold = true,
            Some(2..=7 | 9..=15 | 17..=87 | 89..=255) => attrs.foreground = Some(Color::Red),
            Some(8) => {
                attrs.bold = true;
                attrs.foreground = Some(Color::DarkBlue);
            }
            _ => attrs.foreground = Some(Color::Blue),
        },
        // Vim links QuickFixLine to Search.
        Style::Search | Style::QuickFixLine => match color_count {
            Some(..=1) => attrs.reversed = true,
            Some(2..=7) => {
                attrs.foreground = Some(Color::Black);
                attrs.background = Some(Color::Cyan);
            }
            Some(8) => {
                attrs.foreground = Some(Color::Black);
                attrs.background = Some(Color::DarkYellow);
            }
            Some(9..=15) => attrs.background = Some(Color::Cyan),
            Some(_) => attrs.background = Some(Color::Yellow),
            None => {
                attrs.foreground = Some(Color::Black);
                attrs.background = Some(Color::Yellow);
            }
        },
        Style::IncSearch if color_count.is_some() => attrs.reversed = true,
        Style::IncSearch => {
            attrs.foreground = Some(Color::White);
            attrs.background = Some(Color::Red);
        }
    }
    attrs
}

fn reset_style(out: &mut impl Write, capability: Option<&[u8]>) -> io::Result<()> {
    match capability {
        Some(reset) => out.write_all(reset),
        None => queue!(out, ResetColor),
    }
}

fn finish_style(
    out: &mut impl Write,
    active: &CellAttributes,
    reset_attributes: Option<&[u8]>,
) -> io::Result<()> {
    if reset_attributes.is_none() {
        if active.bold {
            queue!(out, SetAttribute(Attribute::NormalIntensity))?;
        }
        queue!(out, SetAttribute(Attribute::NoReverse))?;
        if active.italic {
            queue!(out, SetAttribute(Attribute::NoItalic))?;
        }
        if active.underlined {
            queue!(out, SetAttribute(Attribute::NoUnderline))?;
        }
    }
    if reset_attributes.is_none() || *active != CellAttributes::default() {
        reset_style(out, reset_attributes)?;
    }
    Ok(())
}

fn write_cell_attributes(
    out: &mut impl Write,
    attrs: &CellAttributes,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    if let Some(foreground) = attrs.foreground {
        write_color(out, foreground, output.foreground_color, false)?;
    }
    if let Some(background) = attrs.background {
        write_color(out, background, output.background_color, true)?;
    }
    if attrs.bold {
        if let Some(bold) = output.bold_attributes {
            out.write_all(bold)?;
        } else {
            queue!(out, SetAttribute(Attribute::Bold))?;
        }
    }
    if attrs.italic {
        queue!(out, SetAttribute(Attribute::Italic))?;
    }
    if attrs.underlined {
        queue!(out, SetAttribute(Attribute::Underlined))?;
    }
    if attrs.reversed {
        if let Some(reverse) = output.reverse_attributes {
            out.write_all(reverse)?;
        } else {
            queue!(out, SetAttribute(Attribute::Reverse))?;
        }
    }
    Ok(())
}

pub fn write_special_key(
    out: &mut impl Write,
    text: &str,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    let attrs = cell_attributes(Style::SpecialKey, output.color_count, output.syntax_colors);
    write_cell_attributes(out, &attrs, output)?;
    out.write_all(text.as_bytes())?;
    finish_style(out, &attrs, output.reset_attributes)
}

pub fn move_cursor(
    out: &mut impl Write,
    col: u16,
    row: u16,
    address: Option<&[u8]>,
) -> io::Result<()> {
    if let Some(bytes) = address
        .filter(|value| !value.is_empty())
        .and_then(|value| terminal_parameters::cursor_address(value, col, row))
    {
        out.write_all(&bytes)
    } else {
        queue!(out, MoveTo(col, row))
    }
}

fn color_index(color: Color) -> Option<u8> {
    match color {
        Color::Black => Some(0),
        Color::DarkRed => Some(1),
        Color::DarkGreen => Some(2),
        Color::DarkYellow => Some(3),
        Color::DarkBlue => Some(4),
        Color::DarkMagenta => Some(5),
        Color::DarkCyan => Some(6),
        Color::Grey => Some(7),
        Color::DarkGrey => Some(8),
        Color::Red => Some(9),
        Color::Green => Some(10),
        Color::Yellow => Some(11),
        Color::Blue => Some(12),
        Color::Magenta => Some(13),
        Color::Cyan => Some(14),
        Color::White => Some(15),
        Color::AnsiValue(index) => Some(index),
        Color::Reset | Color::Rgb { .. } => None,
    }
}

fn write_color(
    out: &mut impl Write,
    color: Color,
    capability: Option<&[u8]>,
    background: bool,
) -> io::Result<()> {
    if let Some(format) = capability {
        if format.is_empty() || Colored::ansi_color_disabled_memoized() {
            return Ok(());
        }
        if let Some(bytes) =
            color_index(color).and_then(|index| terminal_parameters::color_sequence(format, index))
        {
            return out.write_all(&bytes);
        }
    }
    if background {
        queue!(out, SetBackgroundColor(color))
    } else {
        queue!(out, SetForegroundColor(color))
    }
}

pub fn draw(out: &mut impl Write, previous: Option<&Frame>, frame: &Frame) -> io::Result<()> {
    draw_with_terminal_output(out, previous, frame, TerminalOutput::default())
}

/// Announce Insert mode before the first body update.
pub fn announce_scrolling_mode(
    out: &mut impl Write,
    text: &str,
    dimensions: (u16, u16),
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    if let Some(hide) = output.hide_cursor {
        out.write_all(hide)?;
    } else {
        queue!(out, Hide)?;
    }
    draw_scrolling_mode(out, text, dimensions, false, output)?;
    restore_mode_scroll(out, dimensions.1, false, output)
}

fn draw_scrolling_mode<W: Write>(
    out: &mut W,
    text: &str,
    (cols, rows): (u16, u16),
    first_row_drawn: bool,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    let (line, tail) = text.as_bytes().split_at(usize::from(cols));
    let (last, prefix) = line.split_last().expect("nonempty command row");
    let bold = |out: &mut W| match output.bold_attributes {
        Some(bold) => out.write_all(bold),
        None => queue!(out, SetAttribute(Attribute::Bold)),
    };
    let reset = |out: &mut W| {
        finish_style(
            out,
            &CellAttributes {
                bold: true,
                ..CellAttributes::default()
            },
            output.reset_attributes,
        )
    };
    move_cursor(out, 0, rows - 1, output.cursor_address)?;
    if !first_row_drawn {
        bold(out)?;
        out.write_all(prefix)?;
        reset(out)?;
    }
    out.write_all(b"\r\n")?;
    if !first_row_drawn {
        // Vim scrolls before filling the last logical column of a message.
        move_cursor(out, cols - 1, rows - 2, output.cursor_address)?;
        bold(out)?;
        out.write_all(&[*last])?;
        reset(out)?;
    }
    if !tail.is_empty() {
        move_cursor(out, 0, rows - 1, output.cursor_address)?;
        bold(out)?;
        out.write_all(tail)?;
        reset(out)?;
    }
    Ok(())
}

/// Return a scrolled mode announcement to the footer before updating the body.
pub fn restore_mode_scroll(
    out: &mut impl Write,
    rows: u16,
    clear: bool,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    restore_mode_scroll_rows(out, rows, 1, clear, output)
}

/// Make room for the body after message scrolling.
pub fn restore_mode_scroll_rows(
    out: &mut impl Write,
    rows: u16,
    count: u16,
    clear: bool,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    if clear {
        move_cursor(out, 0, rows - 2, output.cursor_address)?;
        out.write_all(output.clear_to_end_of_line.unwrap_or(b"\x1b[K"))?;
    }
    move_cursor(out, 0, 0, output.cursor_address)?;
    if count == 1 {
        out.write_all(b"\x1b[L")
    } else {
        write!(out, "\x1b[{count}L")
    }
}

/// Remove the old command line and make room for the scrolled body.
pub fn restore_completion_listing(
    out: &mut impl Write,
    rows: u16,
    command_row: u16,
    scrolled: u16,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    if let Some(hide) = output.hide_cursor {
        out.write_all(hide)?;
    } else {
        queue!(out, Hide)?;
    }
    let erase = output.clear_to_end_of_line.unwrap_or(b"\x1b[K");
    move_cursor(out, 0, command_row, output.cursor_address)?;
    out.write_all(erase)?;
    restore_mode_scroll_rows(out, rows, scrolled, false, output)?;
    move_cursor(out, 0, rows - 1, output.cursor_address)?;
    out.write_all(erase)
}

/// Paint or clear the pager prompt on the last row of a scrolled mode message.
pub fn draw_mode_pager_prompt(
    out: &mut impl Write,
    (cols, rows): (u16, u16),
    prompt: Option<(&str, u16)>,
    cursor: Option<(u16, u16)>,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    let row = rows.saturating_sub(1);
    if let Some((prompt, start)) = prompt {
        let end = prompt.len().min(usize::from(cols));
        if usize::from(start) < end {
            move_cursor(out, start, row, output.cursor_address)?;
            write_color(out, Color::DarkGreen, output.foreground_color, false)?;
            out.write_all(&prompt.as_bytes()[usize::from(start)..end])?;
            reset_style(out, output.reset_attributes)?;
        }
    } else {
        move_cursor(out, 0, row, output.cursor_address)?;
        out.write_all(output.clear_to_end_of_line.unwrap_or(b"\x1b[K"))?;
        if let Some((col, row)) = cursor {
            move_cursor(out, col, row, output.cursor_address)?;
        }
    }
    out.flush()
}

/// Extend an already-visible prompt without moving away from pending autowrap.
pub fn extend_mode_pager_prompt(
    out: &mut impl Write,
    text: &str,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    write_color(out, Color::DarkGreen, output.foreground_color, false)?;
    out.write_all(text.as_bytes())?;
    reset_style(out, output.reset_attributes)?;
    out.flush()
}

/// Scroll replayed message lines above the prompt row.
pub fn scroll_mode_pager(
    out: &mut impl Write,
    rows: u16,
    count: u16,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    move_cursor(out, 0, rows - 1, output.cursor_address)?;
    out.write_all(output.clear_to_end_of_line.unwrap_or(b"\x1b[K"))?;
    for _ in 0..count {
        out.write_all(b"\r\n")?;
    }
    Ok(())
}

pub fn replay_scrolled_messages(
    out: &mut impl Write,
    cols: u16,
    rows: u16,
    lines: impl IntoIterator<Item = impl IntoIterator<Item = (u16, Vec<Cell>)>>,
    output: TerminalOutput<'_>,
) -> io::Result<Option<(u16, u16)>> {
    let footer = rows - 1;
    let mut cursor = None;
    for (index, chunks) in lines.into_iter().enumerate() {
        move_replay_cursor(out, cursor, (0, footer), cols, output)?;
        out.write_all(b"\r\n")?;
        cursor = Some(if index == 0 {
            move_cursor(out, 0, footer - 1, output.cursor_address)?;
            out.write_all(output.clear_to_end_of_line.unwrap_or(b"\x1b[K"))?;
            (0, footer - 1)
        } else {
            (0, footer)
        });
        write_positioned_message_row(out, footer - 1, chunks, cols, &mut cursor, output)?;
    }
    Ok(cursor)
}

pub fn replay_positioned_messages(
    out: &mut impl Write,
    cols: u16,
    lines: impl IntoIterator<Item = impl IntoIterator<Item = (u16, Vec<Cell>)>>,
    clear_screen: bool,
    output: TerminalOutput<'_>,
) -> io::Result<Option<(u16, u16)>> {
    if clear_screen {
        clear_replay_screen(out, output)?;
    }
    let mut cursor = None;
    for (row, chunks) in lines.into_iter().enumerate() {
        write_positioned_message_row(out, row as u16, chunks, cols, &mut cursor, output)?;
    }
    Ok(cursor)
}

fn write_positioned_message_row(
    out: &mut impl Write,
    row: u16,
    chunks: impl IntoIterator<Item = (u16, Vec<Cell>)>,
    cols: u16,
    cursor: &mut Option<(u16, u16)>,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    for (column, cells) in chunks {
        move_replay_cursor(out, *cursor, (column, row), cols, output)?;
        write_message_cells(out, &cells, output)?;
        *cursor = Some((
            column + cells.iter().map(|cell| cell.width).sum::<u16>(),
            row,
        ));
    }
    Ok(())
}

fn move_replay_cursor(
    out: &mut impl Write,
    previous: Option<(u16, u16)>,
    (column, row): (u16, u16),
    cols: u16,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    if let Some((old_column, old_row)) = previous {
        if (old_column, old_row) == (column, row) {
            return Ok(());
        }
        if column == 0 && old_column < cols {
            match row.checked_sub(old_row) {
                Some(0) => return out.write_all(b"\r"),
                Some(lines @ 1..=3) => {
                    for _ in 0..lines {
                        out.write_all(b"\r\n")?;
                    }
                    return Ok(());
                }
                _ => {}
            }
        }
    }
    move_cursor(out, column, row, output.cursor_address)
}

/// Write logical message rows, scrolling the physical terminal at its footer.
pub fn append_scrolled_messages(
    out: &mut impl Write,
    (cols, rows): (u16, u16),
    start: u16,
    mut previous: Option<(u16, u16)>,
    lines: impl IntoIterator<Item = Vec<Cell>>,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    if let Some(hide) = output.hide_cursor {
        out.write_all(hide)?;
    } else {
        queue!(out, Hide)?;
    }
    let footer = rows - 1;
    if previous.is_none() {
        for row in start..rows {
            move_cursor(out, 0, row, output.cursor_address)?;
            out.write_all(output.clear_to_end_of_line.unwrap_or(b"\x1b[K"))?;
        }
    }
    let mut row = start;
    let mut lines = lines.into_iter().peekable();
    while let Some(cells) = lines.next() {
        let mut before_scroll = cells.as_slice();
        let mut after_scroll = None;
        if row == footer
            && lines.peek().is_some()
            && cells.iter().map(|cell| cell.width).sum::<u16>() == cols
            && let Some((last, prefix)) = cells.split_last()
        {
            before_scroll = prefix;
            after_scroll = Some(last);
        }
        move_replay_cursor(out, previous.take(), (0, row), cols, output)?;
        write_message_cells(out, before_scroll, output)?;
        if lines.peek().is_some() {
            if row == footer {
                out.write_all(b"\r\n")?;
            } else {
                previous = Some((cells.iter().map(|cell| cell.width).sum::<u16>(), row));
                row += 1;
            }
        }
        if let Some(last) = after_scroll {
            move_cursor(out, cols - last.width, footer - 1, output.cursor_address)?;
            write_message_cells(out, std::slice::from_ref(last), output)?;
        }
    }
    if let Some(show) = output.show_cursor {
        out.write_all(show)?;
    } else {
        queue!(out, Show)?;
    }
    out.flush()
}

pub fn draw_opening_file_confirmation(
    out: &mut impl Write,
    dimensions: (u16, u16),
    lines: impl IntoIterator<Item = Vec<Cell>>,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    clear_replay_screen(out, output)?;
    if let Some(query) = output.startup_cursor_query.filter(|_| dimensions.1 >= 3) {
        write_startup_cursor_queries(out, query, output)?;
    }
    let cols = dimensions.0;
    let physical_edge = narrow_physical_columns(cols) == Some(cols - 1);
    let lines = lines.into_iter().map(|mut line| {
        // Printing a blank in the logical margin would erase the last
        // visible character when the terminal clamps the cursor column.
        if physical_edge
            && line
                .last()
                .is_some_and(|cell| cell.text == " " && cell.style == Style::Normal)
            && line.iter().map(|cell| cell.width).sum::<u16>() == cols
        {
            line.pop();
        }
        line
    });
    append_scrolled_messages(out, dimensions, dimensions.1 - 1, None, lines, output)
}

pub fn draw_body_after_opening_file_confirmation(
    out: &mut impl Write,
    frame: &Frame,
    scrolled: u16,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    if scrolled > 0 {
        move_cursor(out, 0, 0, output.cursor_address)?;
        write!(out, "\x1b[{scrolled}L")?;
    }
    draw_terminal_output(
        out,
        None,
        frame,
        output,
        None,
        BodyDraw::OpeningConfirmation,
        |_, _| false,
    )
}

/// Move from the displayed command to the first candidate of a listing.
pub fn begin_narrow_listing(
    out: &mut impl Write,
    (cols, rows): (u16, u16),
    (command, command_rows): (&str, u16),
    closes_menu: bool,
    output: TerminalOutput<'_>,
) -> io::Result<u16> {
    let first = rows - command_rows - u16::from(closes_menu);
    let footer = rows - 1;
    let start = (first + 1).min(footer);
    if closes_menu {
        let mut command_rows = command.as_bytes().chunks(usize::from(cols));
        for row in first..rows {
            move_cursor(out, 0, row, output.cursor_address)?;
            let text = command_rows.next().unwrap_or_default();
            out.write_all(text)?;
            if text.len() < usize::from(cols) {
                if !text.is_empty() {
                    move_cursor(out, text.len() as u16, row, output.cursor_address)?;
                }
                out.write_all(output.clear_to_end_of_line.unwrap_or(b"\x1b[K"))?;
            }
        }
        move_cursor(out, 0, start, output.cursor_address)?;
    } else if first == footer {
        out.write_all(b"\r\n")?;
    } else {
        let cursor = (
            (command.len() % usize::from(cols)) as u16,
            first + (command.len() / usize::from(cols)) as u16,
        );
        move_replay_cursor(out, Some(cursor), (0, start), cols, output)?;
    }
    Ok(start)
}

/// Replay message rows in their original screen positions.
pub fn replay_message_rows(
    out: &mut impl Write,
    start: u16,
    lines: impl IntoIterator<Item = Vec<Cell>>,
    clear_screen: bool,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    if clear_screen {
        clear_replay_screen(out, output)?;
    }
    for (offset, cells) in lines.into_iter().enumerate() {
        move_cursor(out, 0, start + offset as u16, output.cursor_address)?;
        out.write_all(output.clear_to_end_of_line.unwrap_or(b"\x1b[K"))?;
        write_message_cells(out, &cells, output)?;
    }
    out.flush()
}

fn clear_replay_screen(out: &mut impl Write, output: TerminalOutput<'_>) -> io::Result<()> {
    if let Some(clear) = output.clear_screen {
        move_cursor(out, 0, 0, output.cursor_address)?;
        out.write_all(clear)
    } else {
        queue!(out, Clear(ClearType::All))
    }
}

fn write_message_cells(
    out: &mut impl Write,
    cells: &[Cell],
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    let mut active = CellAttributes::default();
    for cell in cells {
        let attrs = cell_attributes(cell.style, output.color_count, output.syntax_colors);
        if attrs != active {
            finish_style(out, &active, output.reset_attributes)?;
            write_cell_attributes(out, &attrs, output)?;
            active = attrs;
        }
        out.write_all(&cell.terminal_bytes())?;
    }
    finish_style(out, &active, output.reset_attributes)
}

/// Insert a row without scrolling the status and command rows.
pub fn insert_body_row(
    out: &mut impl Write,
    region: std::ops::Range<u16>,
    rows: u16,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    write!(out, "\x1b[{};{}r", region.start + 1, region.end)?;
    move_cursor(out, 0, region.start, output.cursor_address)?;
    out.write_all(b"\x1b[L")?;
    write!(out, "\x1b[1;{rows}r")
}

pub fn draw_with_terminal_output(
    out: &mut impl Write,
    previous: Option<&Frame>,
    frame: &Frame,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    draw_terminal_output(
        out,
        previous,
        frame,
        output,
        None,
        BodyDraw::Diff,
        |_, _| false,
    )
}

/// Append a single-cell command line to a narrower physical terminal.
pub fn append_narrow_command_line(
    out: &mut impl Write,
    (cols, rows): (u16, u16),
    prefix_len: usize,
    mut suffix: &[u8],
    erase_footer: bool,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    if suffix.is_empty() {
        return Ok(());
    }
    let last = rows - 1;
    if let Some(hide) = output.hide_cursor {
        out.write_all(hide)?;
    } else {
        queue!(out, Hide)?;
    }
    if prefix_len == 0 {
        reset_style(out, output.reset_attributes)?;
        move_cursor(out, 0, last, output.cursor_address)?;
        if erase_footer {
            out.write_all(output.clear_to_end_of_line.unwrap_or(b"\x1b[K"))?;
        }
    }
    let mut room = usize::from(cols - 1) - prefix_len % usize::from(cols);
    while suffix.len() > room {
        out.write_all(&suffix[..room])?;
        // Scroll before writing the character at the logical right edge.
        out.write_all(b"\r\n")?;
        move_cursor(out, cols - 1, last - 1, output.cursor_address)?;
        out.write_all(&suffix[room..room + 1])?;
        move_cursor(out, 0, last, output.cursor_address)?;
        suffix = &suffix[room + 1..];
        room = usize::from(cols - 1);
    }
    out.write_all(suffix)?;
    if let Some(show) = output.show_cursor {
        out.write_all(show)?;
    } else {
        queue!(out, Show)?;
    }
    out.flush()
}

/// Overwrite the physical row left by the command echo with both file reports.
pub fn draw_narrow_edit_report(
    out: &mut impl Write,
    progress: &[Cell],
    report: &[Cell],
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    for cells in [progress, report] {
        out.write_all(b"\r")?;
        write_message_cells(out, cells, output)?;
    }
    out.flush()
}

/// Redraw changed body rows after the file report has physically scrolled the terminal.
pub fn redraw_body_after_edit_report(
    out: &mut impl Write,
    previous: &Frame,
    frame: &Frame,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    let (cols, rows) = frame.dimensions();
    let changed: Vec<_> = (0..rows.saturating_sub(1))
        .map(|row| (0..cols).any(|col| previous.cell(col, row) != frame.cell(col, row)))
        .collect();
    draw_terminal_output(
        out,
        Some(previous),
        frame,
        output,
        None,
        BodyDraw::Diff,
        |_, row| changed.get(usize::from(row)).copied().unwrap_or_default(),
    )
}

/// Clear the command that Vim redraws while restoring a temporary status line.
pub fn erase_narrow_command_after_status(
    out: &mut impl Write,
    frame: &Frame,
    command: &str,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    let (cols, rows) = frame.dimensions();
    let wraps = (command.len() / usize::from(cols)) as u16;
    append_narrow_command_line(out, (cols, rows), 0, command.as_bytes(), true, output)?;
    for row in rows - wraps - 1..rows {
        move_cursor(out, 0, row, output.cursor_address)?;
        out.write_all(output.clear_to_end_of_line.unwrap_or(b"\x1b[K"))?;
    }
    if wraps != 0 {
        restore_mode_scroll_rows(out, rows, wraps, false, output)?;
    }
    draw_terminal_output(
        out,
        Some(frame),
        frame,
        output,
        None,
        BodyDraw::Diff,
        |_, row| row < wraps,
    )
}

/// Draw the visible body and scroll a mode announcement off the last row.
pub fn draw_with_mode_scroll(
    out: &mut impl Write,
    previous: Option<&Frame>,
    frame: &Frame,
    text: &str,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    draw_terminal_output(
        out,
        previous,
        frame,
        output,
        Some(text),
        BodyDraw::Diff,
        |_, _| false,
    )
}

pub fn draw_startup_update(
    out: &mut impl Write,
    previous: &Frame,
    frame: &Frame,
    output: TerminalOutput<'_>,
    update: &rv_view::StartupRedraw,
) -> io::Result<()> {
    draw_terminal_output(
        out,
        Some(previous),
        frame,
        output,
        None,
        BodyDraw::Diff,
        |col, row| update.writes_cell(col, row),
    )
}

pub fn draw_body_after_number_gutter_change(
    out: &mut impl Write,
    previous: &Frame,
    frame: &Frame,
    was_numbered: bool,
    gutter: u16,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    out.write_all(b"\r")?;
    let body_draw = if was_numbered {
        BodyDraw::ChangedNumberWidth(gutter)
    } else {
        BodyDraw::NumberColumn
    };
    draw_terminal_output(
        out,
        Some(previous),
        frame,
        output,
        None,
        body_draw,
        |_, _| false,
    )
}

pub fn draw_after_scrolled_command(
    out: &mut impl Write,
    previous: &Frame,
    frame: &Frame,
    gutter: u16,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    draw_terminal_output(
        out,
        Some(previous),
        frame,
        output,
        None,
        BodyDraw::RestoredCommand(gutter),
        |_, _| false,
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BodyDraw {
    Diff,
    OpeningConfirmation,
    NumberColumn,
    ChangedNumberWidth(u16),
    RestoredCommand(u16),
}

fn write_startup_cursor_queries(
    out: &mut impl Write,
    query: StartupCursorQuery<'_>,
    output: TerminalOutput<'_>,
) -> io::Result<()> {
    if query.check_width {
        move_cursor(out, 0, 1, output.cursor_address)?;
        out.write_all("▽".as_bytes())?;
        out.write_all(query.request)?;
        move_cursor(out, 0, 1, output.cursor_address)?;
        out.write_all(b"  ")?;
    }
    move_cursor(out, 0, 2, output.cursor_address)?;
    out.write_all(b"\x1bPzz\x1b\\\x1b[0%m")?;
    out.write_all(query.request)?;
    move_cursor(out, 0, 2, output.cursor_address)?;
    out.write_all(b"           ")?;
    move_cursor(out, 0, 0, output.cursor_address)
}

fn draw_terminal_output(
    out: &mut impl Write,
    previous: Option<&Frame>,
    frame: &Frame,
    output: TerminalOutput<'_>,
    scrolling_mode: Option<&str>,
    body_draw: BodyDraw,
    force: impl Fn(u16, u16) -> bool,
) -> io::Result<()> {
    if output.synchronized_output {
        queue!(out, BeginSynchronizedUpdate)?;
    }
    let painted = paint_terminal_output(
        out,
        previous,
        frame,
        output,
        scrolling_mode,
        body_draw,
        force,
    );
    if output.synchronized_output {
        let end = queue!(out, EndSynchronizedUpdate);
        let flushed = out.flush();
        painted.and(end).and(flushed)
    } else {
        painted?;
        out.flush()
    }
}

fn paint_terminal_output(
    out: &mut impl Write,
    previous: Option<&Frame>,
    frame: &Frame,
    output: TerminalOutput<'_>,
    scrolling_mode: Option<&str>,
    body_draw: BodyDraw,
    force: impl Fn(u16, u16) -> bool,
) -> io::Result<()> {
    let TerminalOutput {
        clear_screen,
        cursor_address,
        clear_to_end_of_line,
        hide_cursor,
        show_cursor,
        reset_attributes,
        color_count,
        ..
    } = output;
    let (cols, rows) = frame.dimensions();
    let narrow = narrow_physical_columns(cols);
    let retain_opening_rows = body_draw == BodyDraw::OpeningConfirmation;
    let preserve_command_footer = matches!(
        body_draw,
        BodyDraw::NumberColumn | BodyDraw::ChangedNumberWidth(_)
    );
    let gutter_for_changed_run = match body_draw {
        BodyDraw::RestoredCommand(gutter) | BodyDraw::ChangedNumberWidth(gutter) => Some(gutter),
        _ => None,
    };
    let mut adjusted = previous
        .filter(|old| {
            (frame.preserve_on_resize() && old.dimensions() != frame.dimensions())
                || !frame.terminal_scrolls().is_empty()
        })
        .map(|old| {
            let mut clipped = Frame::new(cols, rows);
            clipped.set_preserve_on_resize(true);
            for y in 0..rows.min(old.dimensions().1) {
                for x in 0..cols.min(old.dimensions().0) {
                    clipped.set_cell(x, y, old.cell(x, y).unwrap().clone());
                }
            }
            clipped
        });
    if let Some(old) = adjusted.as_mut() {
        for &amount in frame.terminal_scrolls() {
            queue!(out, SetAttribute(Attribute::NoReverse))?;
            reset_style(out, reset_attributes)?;
            move_cursor(out, 0, 0, cursor_address)?;
            let count = amount.unsigned_abs().min(u32::from(rows)) as u16;
            if amount > 0 {
                queue!(out, ScrollUp(count))?;
            } else if amount < 0 {
                queue!(out, ScrollDown(count))?;
            }
            old.scroll_rows(amount);
        }
    }
    let previous = adjusted.as_ref().or(previous);
    let previous = previous.filter(|old| {
        old.dimensions() == frame.dimensions()
            && (!old.preserve_on_resize() || frame.preserve_on_resize())
    });
    if let Some(hide) = hide_cursor {
        out.write_all(hide)?;
    } else {
        queue!(out, Hide)?;
    }
    if previous.is_none() && !retain_opening_rows {
        queue!(out, SetAttribute(Attribute::NoReverse))?;
        reset_style(out, reset_attributes)?;
        if let Some(clear) = clear_screen {
            move_cursor(out, 0, 0, cursor_address)?;
            out.write_all(clear)?;
        } else {
            queue!(out, Clear(ClearType::All))?;
        }
    }
    let startup_cursor_query = output
        .startup_cursor_query
        .filter(|_| previous.is_none() && !retain_opening_rows && rows >= 3);
    if let Some(query) = startup_cursor_query {
        write_startup_cursor_queries(out, query, output)?;
    }
    let custom_clear = previous.is_none() && clear_screen.is_some_and(|clear| !clear.is_empty());
    let themed = output
        .syntax_colors
        .is_some_and(|colors| colors.palette().is_some())
        && supports_palette(color_count);
    let mut active = CellAttributes::default();
    let mut output_cursor = None;
    let extend_end_marker = color_count.is_some_and(|count| count > 1) || narrow.is_some();
    let display_style = |frame: &Frame, col, row| {
        let style = frame.display_style(col, row).expect("frame dimensions");
        if extend_end_marker
            && style == Style::Normal
            && frame.display_style(0, row) == Some(Style::EndOfBuffer)
        {
            Style::EndOfBuffer
        } else {
            style
        }
    };
    let footer_row = rows.saturating_sub(1);
    // A physical wrap from the status line can occupy the already-cleared
    // footer even when the footer is empty on the logical screen.
    let preserve_status_overflow = narrow.is_some()
        && previous.is_none()
        && clear_screen != Some(&[])
        && has_status_above_blank_footer(frame);
    // On a narrow terminal the startup report can scroll before Vim paints
    // the body. Preserve that order when painting the first frame.
    let opening_report = scrolling_mode.is_none()
        && !retain_opening_rows
        && narrow.is_some()
        && previous.is_none()
        && frame.cursor().is_some_and(|(_, row)| row < footer_row)
        && (0..cols).any(|col| {
            frame
                .cell(col, footer_row)
                .is_some_and(|cell| cell.text != " ")
        });
    if opening_report
        && let Some(name) = output.opening_file_report_name
        && let Some(physical) = narrow
        && name
            .iter()
            .map(|cell| usize::from(cell.width))
            .sum::<usize>()
            > usize::from(physical)
    {
        move_cursor(out, 0, footer_row, cursor_address)?;
        write_message_cells(out, name, output)?;
        out.write_all(b"\r")?;
    }
    let order = if opening_report {
        footer_row..rows
    } else {
        rows..rows
    };
    let mut previous_wrapped = false;
    for row in order.chain(0..if opening_report { footer_row } else { rows }) {
        let footer = row == rows.saturating_sub(1);
        if footer
            && (scrolling_mode.is_some() || preserve_status_overflow || preserve_command_footer)
        {
            continue;
        }
        let skip_cleared_body = (custom_clear || narrow.is_some() && previous.is_none()) && !footer;
        let probed_row =
            startup_cursor_query.is_some_and(|query| row == 2 || row == 1 && query.check_width);
        let erase = clear_to_end_of_line
            .or_else(|| (narrow.is_some() || probed_row).then_some(&b"\x1b[K"[..]))
            .filter(|erase| {
                !erase.is_empty()
                    && (previous.is_some()
                        || footer
                        || probed_row
                        || clear_screen == Some(&[])
                        || opening_report && previous_wrapped)
            });
        let end = if (!themed || narrow.is_some()) && (skip_cleared_body || erase.is_some()) {
            (0..cols)
                .rev()
                .find(|&col| {
                    let cell = frame.cell(col, row).expect("frame dimensions");
                    cell.width != 1
                        || cell.text != " "
                        || cell.native_codepoint.is_some()
                        || display_style(frame, col, row) != Style::Normal
                })
                .map_or(0, |last| last + 1)
        } else {
            cols
        };
        let entering_command_line = narrow.is_some()
            && footer
            && frame.cursor().is_some_and(|(_, row)| row == footer_row)
            && matches!(
                frame.cell(0, row).map(|cell| cell.text.as_str()),
                Some(":" | "/" | "?")
            )
            && previous.is_some_and(|old| old.cell(0, row) != frame.cell(0, row));
        let mut row_changed = false;
        for col in 0..end {
            let cell = frame.cell(col, row).expect("frame dimensions");
            let style = display_style(frame, col, row);
            let unchanged = previous.is_some_and(|old| {
                let old_cell = old.cell(col, row).expect("previous frame dimensions");
                let same = old_cell == cell;
                if narrow.is_some() && !same {
                    row_changed = true;
                }
                // A Visual change under the hardware cursor can invalidate a
                // wrapped row without changing the style painted at that cell.
                (same
                    || narrow.is_some()
                        && old_cell.text == cell.text
                        && old_cell.width == cell.width
                        && old_cell.native_codepoint == cell.native_codepoint)
                    && display_style(old, col, row) == style
            });
            let bridges_changed_cells = gutter_for_changed_run
                .is_some_and(|gutter| col + 1 != gutter)
                && !footer
                && output_cursor == Some((col, row))
                && cell.width == 1
                && cell.text.is_ascii()
                && cell.native_codepoint.is_none()
                && previous.is_some_and(|old| {
                    (col + 1..end.min(col.saturating_add(6)))
                        .any(|next| old.cell(next, row) != frame.cell(next, row))
                });
            if cell.width == 0
                || !force(col, row)
                    && !bridges_changed_cells
                    && !entering_command_line
                    && (col != 0 || !previous_wrapped)
                    && unchanged
            {
                continue;
            }
            let attrs = cell_attributes(style, color_count, output.syntax_colors);
            if reset_attributes.is_none() {
                if active.bold && !attrs.bold {
                    queue!(out, SetAttribute(Attribute::NormalIntensity))?;
                }
                if active.reversed && !attrs.reversed {
                    queue!(out, SetAttribute(Attribute::NoReverse))?;
                }
                if active.italic && !attrs.italic {
                    queue!(out, SetAttribute(Attribute::NoItalic))?;
                }
            }
            if output_cursor != Some((col, row)) {
                if narrow.is_some()
                    && (previous.is_none() || body_draw == BodyDraw::NumberColumn)
                    && !footer
                    && col == 0
                    && let Some((_, y)) = output_cursor
                        .filter(|&(x, y)| x < cols && (1..=3).contains(&row.saturating_sub(y)))
                {
                    // On the cleared screen, advance from the last complete
                    // logical cell even if the physical terminal wrapped it.
                    for _ in y..row {
                        out.write_all(b"\r\n")?;
                    }
                } else {
                    move_cursor(out, col, row, cursor_address)?;
                }
            }
            if (!themed && reset_attributes.is_none()) || active != attrs {
                if reset_attributes.is_none() || active != CellAttributes::default() {
                    reset_style(out, reset_attributes)?;
                }
                write_cell_attributes(out, &attrs, output)?;
                active = attrs;
            }
            row_changed = true;
            if cell.native_codepoint.is_some() {
                out.write_all(&cell.terminal_bytes())?;
            } else {
                queue!(out, Print(&cell.text))?;
            }
            output_cursor = (!cell.terminal_cursor_is_uncertain())
                .then_some((col.saturating_add(cell.width), row));
        }
        let was_wrapped = previous_wrapped;
        previous_wrapped = narrow.is_some() && row_changed && frame.wraps_after(row);
        if previous_wrapped
            && row < rows.saturating_sub(2)
            && frame.cell(0, row + 1).unwrap().width != 2
        {
            // Vim advances into the wrapped row by writing once past the
            // logical edge. Physical autowrap can expose that extra cell.
            let last = frame.cell(cols - 1, row).unwrap();
            if last.width == 1 {
                let bytes = last.terminal_bytes();
                if output_cursor != Some((cols, row)) {
                    move_cursor(out, cols - 1, row, cursor_address)?;
                    out.write_all(&bytes)?;
                }
                out.write_all(if bytes.len() == 1 { &bytes } else { b" " })?;
                output_cursor = None;
            }
        }
        // At the physical edge, the erase position in an opening report's
        // logical margin is clamped onto the last character of the report.
        let erases_report_edge = opening_report && footer && narrow == Some(end);
        let body_wraps_into_blank_footer = footer
            && end == 0
            && previous.is_none()
            && !retain_opening_rows
            && clear_screen != Some(&[])
            && narrow
                .zip(output_cursor)
                .is_some_and(|(width, (col, row))| row + 1 == footer_row && col > width);
        if let Some(erase) = erase
            && end < cols
            && !erases_report_edge
            && !body_wraps_into_blank_footer
            && (!entering_command_line || narrow.is_none_or(|cols| end < cols))
            && (opening_report && was_wrapped
                || previous.is_none_or(|old| {
                    (end..cols).any(|col| {
                        force(col, row)
                            || old.cell(col, row) != frame.cell(col, row)
                            || display_style(old, col, row) != Style::Normal
                    })
                }))
        {
            finish_style(out, &active, reset_attributes)?;
            active = CellAttributes::default();
            move_cursor(out, end, row, cursor_address)?;
            out.write_all(erase)?;
            output_cursor = None;
        }
    }
    finish_style(out, &active, reset_attributes)?;
    if let Some(text) = scrolling_mode {
        let first_row_drawn = previous.is_some_and(|old| {
            (0..cols).all(|col| old.cell(col, footer_row) == frame.cell(col, footer_row))
        });
        draw_scrolling_mode(out, text, (cols, rows), first_row_drawn, output)?;
        output_cursor = None;
    }
    if let Some((col, row)) = frame.cursor() {
        if frame.cursor_pending_wrap() {
            if output_cursor != Some((cols, row)) {
                let glyph = (0..=col)
                    .rev()
                    .find_map(|start| {
                        let cell = frame.cell(start, row).expect("pending-wrap cursor row");
                        (cell.width > 0).then_some((start, cell))
                    })
                    .expect("pending-wrap cursor glyph");
                move_cursor(out, glyph.0, row, cursor_address)?;
                out.write_all(&glyph.1.terminal_bytes())?;
            }
        } else if !(narrow.is_some() && output_cursor == Some((col, row))) {
            move_cursor(out, col, row, cursor_address)?;
        }
        if let Some(show) = show_cursor {
            out.write_all(show)?;
        } else {
            queue!(out, Show)?;
        }
    }
    Ok(())
}

/// A blank logical footer can hold the physical continuation of the status row.
pub fn has_status_above_blank_footer(frame: &Frame) -> bool {
    let (cols, rows) = frame.dimensions();
    let blank = Cell::default();
    rows >= 2
        && matches!(
            frame.display_style(0, rows - 2),
            Some(Style::StatusLine | Style::StatusLineNC)
        )
        && (0..cols).all(|col| frame.cell(col, rows - 1) == Some(&blank))
}

pub fn has_wrapped_body_above_blank_footer(frame: &Frame) -> bool {
    let (cols, rows) = frame.dimensions();
    let Some(physical) = narrow_physical_columns(cols) else {
        return false;
    };
    let blank = Cell::default();
    rows >= 2
        && (0..cols).all(|col| frame.cell(col, rows - 1) == Some(&blank))
        && (physical..cols).any(|col| frame.cell(col, rows - 2) != Some(&blank))
}
