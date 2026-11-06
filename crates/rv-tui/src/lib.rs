//! crosstermによる端末の境界とFrameの差分出力。
use std::io::{self, Write};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    execute, queue,
    style::{
        Attribute, Color, Print, ResetColor, SetAttribute, SetBackgroundColor, SetForegroundColor,
    },
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use rv_view::{Frame, Style};

pub use crossterm::event::{Event as TerminalEvent, KeyCode, KeyEventKind, KeyModifiers, read};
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
}

impl Drop for Terminal {
    fn drop(&mut self) {
        if let Err(error) = self.restore() {
            eprintln!("端末の復元に失敗しました: {error}");
        }
    }
}

pub fn draw(out: &mut impl Write, previous: Option<&Frame>, frame: &Frame) -> io::Result<()> {
    let (cols, rows) = frame.dimensions();
    let previous = previous.filter(|old| old.dimensions() == frame.dimensions());
    queue!(out, Hide)?;
    if previous.is_none() {
        queue!(
            out,
            SetAttribute(Attribute::NoReverse),
            ResetColor,
            Clear(ClearType::All)
        )?;
    }
    let mut reversed = false;
    for row in 0..rows {
        for col in 0..cols {
            let cell = frame.cell(col, row).expect("frame dimensions");
            let style = frame.display_style(col, row).expect("frame dimensions");
            if cell.width == 0
                || previous.is_some_and(|old| {
                    old.cell(col, row) == Some(cell) && old.display_style(col, row) == Some(style)
                })
            {
                continue;
            }
            if reversed && style != Style::Visual {
                queue!(out, SetAttribute(Attribute::NoReverse))?;
                reversed = false;
            }
            queue!(out, MoveTo(col, row))?;
            match style {
                Style::Normal => queue!(out, ResetColor)?,
                Style::EndOfBuffer => queue!(out, ResetColor, SetForegroundColor(Color::Blue))?,
                Style::Visual => {
                    queue!(out, ResetColor, SetAttribute(Attribute::Reverse))?;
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
            queue!(out, Print(&cell.text))?;
        }
    }
    queue!(out, SetAttribute(Attribute::NoReverse), ResetColor)?;
    if let Some((col, row)) = frame.cursor() {
        queue!(out, MoveTo(col, row), Show)?;
    }
    out.flush()
}
