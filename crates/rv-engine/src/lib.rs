//! I/Oを行わない同期編集エンジン。
use rv_core::{Buffer, Pos};
mod delete;
mod loading;
mod saving;
mod terminal_input;
pub use loading::BufferFile;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequestId(pub u64);
mod insert;
mod motion;
mod word;
pub use word::word_class;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Normal,
    Insert,
}
use slotmap::{SlotMap, new_key_type};

new_key_type! { pub struct BufferId; pub struct WindowId; }

pub struct Window {
    buffer: BufferId,
    cursor: Pos,
    topline: usize,
    top_screen_row: usize,
    desired_column: Option<motion::Column>,
}
impl Window {
    pub fn buffer_id(&self) -> BufferId {
        self.buffer
    }
    pub fn cursor(&self) -> Pos {
        self.cursor
    }
    pub fn top_screen_row(&self) -> usize {
        self.top_screen_row
    }
    pub fn topline(&self) -> usize {
        self.topline
    }
}
use std::{collections::BTreeMap, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimerId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Alt(char),
    Escape,
    Enter,
    Backspace,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    TerminalKey(Key),
    Key(Key),
    Resize {
        cols: u16,
        rows: u16,
    },
    Timer(TimerId),
    FileSaved {
        request: RequestId,
        result: Result<rv_core::SavedMeta, rv_core::IoError>,
    },
    FileLoaded {
        request: RequestId,
        result: Result<rv_core::Loaded, rv_core::IoError>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    RecoverFile {
        request: RequestId,
        path: std::path::PathBuf,
        recovery: rv_core::RecoveryInfo,
        version: u64,
    },
    SaveFile {
        request: RequestId,
        path: std::path::PathBuf,
        snapshot: rv_core::Snapshot,
        options: rv_core::WriteOptions,
    },
    LoadFile {
        request: RequestId,
        path: std::path::PathBuf,
    },
    SetTimer {
        id: TimerId,
        after: Duration,
    },
    Quit,
}

pub struct Editor {
    pending_escape: Option<TimerId>,
    next_timer: u64,
    ttimeoutlen: Option<Duration>,
    timeoutlen: Duration,
    pending_load: Option<loading::PendingLoad>,
    pending_save: Option<saving::PendingSave>,
    saved_versions: std::collections::HashMap<BufferId, u64>,
    load_keys: std::collections::VecDeque<Key>,
    files: std::collections::HashMap<BufferId, BufferFile>,
    next_request: u64,
    message: Option<String>,
    mode: Mode,
    insert_start: usize,
    pending_g: bool,
    buffers: SlotMap<BufferId, Buffer>,
    windows: SlotMap<WindowId, Window>,
    active_window: WindowId,
    registers: BTreeMap<String, [String; 2]>,
    cols: u16,
    rows: u16,
    command_line: Option<String>,
}

impl Default for Editor {
    fn default() -> Self {
        let mut buffers = SlotMap::with_key();
        let buffer = buffers.insert(Buffer::default());
        let mut windows = SlotMap::with_key();
        let active_window = windows.insert(Window {
            buffer,
            cursor: Pos::default(),
            topline: 0,
            top_screen_row: 0,
            desired_column: None,
        });
        Self {
            pending_escape: None,
            next_timer: 0,
            ttimeoutlen: None,
            timeoutlen: Duration::from_millis(1000),
            pending_load: None,
            pending_save: None,
            saved_versions: std::collections::HashMap::new(),
            load_keys: std::collections::VecDeque::new(),
            files: std::collections::HashMap::new(),
            next_request: 0,
            message: None,
            mode: Mode::Normal,
            insert_start: 0,
            pending_g: false,
            buffers,
            windows,
            active_window,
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
        let mut editor = Self::default();
        let buffer = editor.windows[editor.active_window].buffer;
        editor.buffers[buffer] = Buffer::new(text);
        editor
    }
    pub fn set_viewport(&mut self, topline: usize, top_screen_row: usize) {
        let topline = topline.min(self.buffer().line_count() - 1);
        let window = &mut self.windows[self.active_window];
        window.topline = topline;
        window.top_screen_row = top_screen_row;
    }
    pub fn set_mark(&mut self, name: char, pos: Pos) {
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_mark(name, pos);
    }
    pub fn mode(&self) -> Mode {
        self.mode
    }
    pub fn active_window_id(&self) -> WindowId {
        self.active_window
    }
    pub fn window(&self, id: WindowId) -> Option<&Window> {
        self.windows.get(id)
    }
    pub fn buffer_by_id(&self, id: BufferId) -> Option<&Buffer> {
        self.buffers.get(id)
    }
    pub fn buffer(&self) -> &Buffer {
        &self.buffers[self.windows[self.active_window].buffer]
    }
    pub fn cursor(&self) -> (usize, usize) {
        let pos = self.windows[self.active_window].cursor;
        (pos.line, pos.byte)
    }
    pub fn set_cursor(&mut self, pos: Pos) {
        let pos = self.buffer().floor_pos(pos);
        self.windows[self.active_window].cursor = pos;
        self.windows[self.active_window].desired_column = None;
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
            Event::TerminalKey(key) => self.terminal_key(key),
            Event::Key(key) => {
                if self.pending_load.is_some() {
                    self.load_keys.push_back(key);
                    return Vec::new();
                }
                self.message = None;
                if self.mode == Mode::Insert {
                    self.insert_key(key);
                    return Vec::new();
                }
                if let Some(command) = self.command_line.as_mut() {
                    match key {
                        Key::Escape => self.command_line = None,
                        Key::Enter => {
                            let command = self.command_line.take().expect("command line");
                            return self.file_command(&command);
                        }
                        Key::Backspace => {
                            command.pop();
                        }
                        Key::Char(c) if !c.is_control() => command.push(c),
                        Key::Char(_) | Key::Alt(_) => {}
                    }
                } else if self.pending_g {
                    self.normal_key(key);
                } else if let Key::Char(entry @ ('i' | 'a' | 'I' | 'A' | 'o' | 'O')) = key {
                    self.enter_insert(entry);
                } else if key == Key::Char(':') {
                    self.command_line = Some(String::new());
                } else {
                    self.normal_key(key);
                }
                Vec::new()
            }
            Event::Resize { cols, rows } => {
                self.cols = cols;
                self.rows = rows;
                Vec::new()
            }
            Event::Timer(id) => {
                if self.pending_escape == Some(id) {
                    self.pending_escape = None;
                    self.handle(Event::Key(Key::Escape))
                } else {
                    Vec::new()
                }
            }
            Event::FileLoaded { request, result } => self.finish_load(request, result),
            Event::FileSaved { request, result } => self.finish_save(request, result),
        }
    }
}
