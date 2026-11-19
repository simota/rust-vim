//! crosstermによる端末の境界とFrameの差分出力。
mod input;
pub use input::{DecodedInput, InputDecoder};
use std::io::{self, Write};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    execute, queue,
    style::{
        Attribute, Color, Print, ResetColor, SetAttribute, SetBackgroundColor, SetForegroundColor,
    },
    terminal::{
        self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, ScrollDown, ScrollUp,
    },
};
use rv_view::{Frame, Style};

pub use crossterm::event::{
    Event as TerminalEvent, KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers, poll,
    read,
};
pub use crossterm::terminal::size;

pub struct Terminal;

impl Terminal {
    pub fn enter() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        if let Err(error) = execute!(io::stdout(), EnterAlternateScreen, Hide) {
            terminal::disable_raw_mode()?;
            return Err(error);
        }
        Ok(Self)
    }

    pub fn restore(&self) -> io::Result<()> {
        let screen = execute!(
            io::stdout(),
            SetAttribute(Attribute::NoReverse),
            ResetColor,
            Show,
            LeaveAlternateScreen
        );
        let raw = terminal::disable_raw_mode();
        screen.and(raw)
    }

    /// 呼出側は、callback中に端末入力の別readerが動かないようにする。
    pub fn with_cooked_mode<T>(&self, work: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
        let mut resume = CookedResume {
            cooked: None,
            tty: None,
            pending: true,
        };
        self.restore()?;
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

struct CookedResume {
    cooked: Option<rustix::termios::Termios>,
    tty: Option<std::fs::File>,
    pending: bool,
}
impl CookedResume {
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
        execute!(io::stdout(), EnterAlternateScreen, Hide)
    }
}
impl Drop for CookedResume {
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
pub fn startup_read_prefix(out: &mut impl Write, name: &str) -> io::Result<()> {
    startup_read_prefix_bytes(out, name.as_bytes())
}
pub fn startup_read_prefix_bytes(out: &mut impl Write, name: &[u8]) -> io::Result<()> {
    out.write_all(b"\"")?;
    out.write_all(name)?;
    out.write_all(b"\" ")?;
    out.flush()
}
pub fn startup_read_report(out: &mut impl Write, report: &str, clear: bool) -> io::Result<()> {
    startup_read_report_bytes(out, report.as_bytes(), clear)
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
pub fn startup_confirmation_ack(
    out: &mut impl Write,
    report: Option<&str>,
    new_file: bool,
) -> io::Result<()> {
    startup_confirmation_ack_bytes(out, report.map(str::as_bytes), new_file)
}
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

/// Show an interrupted initial open before entering the alternate screen.
pub fn startup_read_interrupt(
    out: &mut impl Write,
    name: &str,
    source: &std::path::Path,
    line: usize,
) -> io::Result<()> {
    startup_read_interrupt_bytes(out, name.as_bytes(), source, line)
}
pub fn startup_read_interrupt_bytes(
    out: &mut impl Write,
    name: &[u8],
    source: &std::path::Path,
    line: usize,
) -> io::Result<()> {
    out.write_all(b"\"")?;
    out.write_all(name)?;
    out.write_all(b"\" [Permission Denied]")?;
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

pub fn draw(out: &mut impl Write, previous: Option<&Frame>, frame: &Frame) -> io::Result<()> {
    draw_with_clear_screen(out, previous, frame, None)
}

pub fn draw_with_clear_screen(
    out: &mut impl Write,
    previous: Option<&Frame>,
    frame: &Frame,
    clear_screen: Option<&[u8]>,
) -> io::Result<()> {
    let (cols, rows) = frame.dimensions();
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
            queue!(
                out,
                SetAttribute(Attribute::NoReverse),
                ResetColor,
                MoveTo(0, 0)
            )?;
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
    queue!(out, Hide)?;
    if previous.is_none() {
        queue!(out, SetAttribute(Attribute::NoReverse), ResetColor)?;
        if let Some(clear) = clear_screen {
            queue!(out, MoveTo(0, 0))?;
            out.write_all(clear)?;
        } else {
            queue!(out, Clear(ClearType::All))?;
        }
    }
    let custom_clear = previous.is_none() && clear_screen.is_some_and(|clear| !clear.is_empty());
    let mut reversed = false;
    let mut bold = false;
    let mut output_cursor = None;
    for row in 0..rows {
        let end = if custom_clear && row != rows.saturating_sub(1) {
            // A full redraw trusts the user-supplied clear capability to erase
            // the space after each line, as Vim does.
            (0..cols)
                .rev()
                .find(|&col| {
                    frame
                        .cell(col, row)
                        .is_some_and(|cell| cell.width != 0 && cell.text != " ")
                        || frame.display_style(col, row) != Some(Style::Normal)
                })
                .map_or(0, |last| last + 1)
        } else {
            cols
        };
        for col in 0..end {
            let cell = frame.cell(col, row).expect("frame dimensions");
            let style = frame.display_style(col, row).expect("frame dimensions");
            if cell.width == 0
                || previous.is_some_and(|old| {
                    old.cell(col, row) == Some(cell) && old.display_style(col, row) == Some(style)
                })
            {
                continue;
            }
            if bold && style != Style::WildMenu {
                queue!(out, SetAttribute(Attribute::NormalIntensity))?;
                bold = false;
            }
            if reversed && !matches!(style, Style::Visual | Style::WildMenu) {
                queue!(out, SetAttribute(Attribute::NoReverse))?;
                reversed = false;
            }
            if output_cursor != Some((col, row)) {
                queue!(out, MoveTo(col, row))?;
            }
            match style {
                Style::Normal => queue!(out, ResetColor)?,
                Style::EndOfBuffer => queue!(out, ResetColor, SetForegroundColor(Color::Blue))?,
                Style::Visual => {
                    queue!(out, ResetColor, SetAttribute(Attribute::Reverse))?;
                    reversed = true;
                }
                Style::WildMenu => {
                    queue!(
                        out,
                        ResetColor,
                        SetAttribute(Attribute::Bold),
                        SetAttribute(Attribute::Reverse)
                    )?;
                    bold = true;
                    reversed = true;
                }
                Style::Search => queue!(
                    out,
                    ResetColor,
                    SetForegroundColor(Color::Black),
                    SetBackgroundColor(Color::Yellow)
                )?,
                Style::IncSearch => queue!(
                    out,
                    ResetColor,
                    SetForegroundColor(Color::White),
                    SetBackgroundColor(Color::Red)
                )?,
            }
            if cell.native_codepoint.is_some() {
                out.write_all(&cell.terminal_bytes())?;
            } else {
                queue!(out, Print(&cell.text))?;
            }
            output_cursor = (!cell.terminal_cursor_is_uncertain())
                .then_some((col.saturating_add(cell.width), row));
        }
    }
    if bold {
        queue!(out, SetAttribute(Attribute::NormalIntensity))?;
    }
    queue!(out, SetAttribute(Attribute::NoReverse), ResetColor)?;
    if let Some((col, row)) = frame.cursor() {
        queue!(out, MoveTo(col, row))?;
        if frame.cursor_pending_wrap() {
            out.write_all(
                &frame
                    .cell(col, row)
                    .expect("pending-wrap cursor cell")
                    .terminal_bytes(),
            )?;
        }
        queue!(out, Show)?;
    }
    out.flush()
}
