//! I/Oを行わない同期編集エンジン。
use rv_core::{Buffer, Pos};
use std::{collections::BTreeMap, time::Duration};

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
    buffer: Buffer,
    cursor: Pos,
    registers: BTreeMap<String, [String; 2]>,
    cols: u16,
    rows: u16,
    command_line: Option<String>,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            buffer: Buffer::default(),
            cursor: Pos::default(),
            registers: "\"0123456789-abcdefghijklmnopqrstuvwxyz"
                .chars()
                .map(|c| (c.to_string(), [String::new(), String::new()]))
                .collect(),
            cols: 80,
            rows: 24,
            command_line: None,
        }
    }
}

impl Editor {
    pub fn with_text(text: String) -> Self {
        Self {
            buffer: Buffer::new(text),
            ..Self::default()
        }
    }
    pub fn buffer(&self) -> &Buffer {
        &self.buffer
    }
    pub fn cursor(&self) -> (usize, usize) {
        (self.cursor.line, self.cursor.byte)
    }
    pub fn set_cursor(&mut self, pos: Pos) {
        self.cursor = self.buffer.floor_pos(pos);
    }
    pub fn registers(&self) -> &BTreeMap<String, [String; 2]> {
        &self.registers
    }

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
