//! I/Oを行わない同期編集エンジン。
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimerId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Escape,
    Enter,
    Backspace,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Key(Key),
    Resize { cols: u16, rows: u16 },
    Timer(TimerId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    SetTimer { id: TimerId, after: Duration },
    Quit,
}

pub struct Editor {
    cols: u16,
    rows: u16,
}

impl Default for Editor {
    fn default() -> Self {
        Self { cols: 80, rows: 24 }
    }
}

impl Editor {
    pub fn dimensions(&self) -> (u16, u16) {
        (self.cols, self.rows)
    }

    pub fn handle(&mut self, event: Event) -> Vec<Effect> {
        match event {
            Event::Key(Key::Char('q')) => vec![Effect::Quit],
            Event::Resize { cols, rows } => {
                self.cols = cols;
                self.rows = rows;
                Vec::new()
            }
            Event::Key(_) | Event::Timer(_) => Vec::new(),
        }
    }
}
