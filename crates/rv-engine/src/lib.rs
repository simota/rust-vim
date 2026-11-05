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
    command_line: Option<String>,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            cols: 80,
            rows: 24,
            command_line: None,
        }
    }
}

impl Editor {
    pub fn dimensions(&self) -> (u16, u16) {
        (self.cols, self.rows)
    }

    pub fn command_line(&self) -> Option<&str> {
        self.command_line.as_deref()
    }

    pub fn handle(&mut self, event: Event) -> Vec<Effect> {
        match event {
            Event::Key(key) => {
                if let Some(command) = self.command_line.as_mut() {
                    match key {
                        Key::Escape => self.command_line = None,
                        Key::Enter => {
                            let quit = command == "q";
                            self.command_line = None;
                            if quit {
                                return vec![Effect::Quit];
                            }
                        }
                        Key::Backspace => {
                            command.pop();
                        }
                        Key::Char(c) if !c.is_control() => command.push(c),
                        Key::Char(_) => {}
                    }
                } else if key == Key::Char(':') {
                    self.command_line = Some(String::new());
                }
                Vec::new()
            }
            Event::Resize { cols, rows } => {
                self.cols = cols;
                self.rows = rows;
                Vec::new()
            }
            Event::Timer(_) => Vec::new(),
        }
    }
}
