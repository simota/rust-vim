//! crosstermによる端末の境界とFrameの差分出力。
use std::io::{self, Write};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    execute, queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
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
        let screen = execute!(io::stdout(), ResetColor, Show, LeaveAlternateScreen);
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
        queue!(out, ResetColor, Clear(ClearType::All))?;
    }
    for row in 0..rows {
        for col in 0..cols {
            let cell = frame.cell(col, row).expect("frame dimensions");
            if cell.width == 0 || previous.and_then(|old| old.cell(col, row)) == Some(cell) {
                continue;
            }
            queue!(out, MoveTo(col, row))?;
            match cell.style {
                Style::Normal => queue!(out, ResetColor)?,
                Style::EndOfBuffer => queue!(out, SetForegroundColor(Color::Blue))?,
            }
            queue!(out, Print(&cell.text))?;
        }
    }
    queue!(out, ResetColor)?;
    if let Some((col, row)) = frame.cursor() {
        queue!(out, MoveTo(col, row), Show)?;
    }
    out.flush()
}
