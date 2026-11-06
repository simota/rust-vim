use crate::{BufferId, Editor, Key, KeySource, QueuedKey, Register, RegisterKind};
use std::path::PathBuf;
impl Editor {
    pub fn buffer_number(&self, id: BufferId) -> Option<u32> {
        self.buffer_numbers.get(&id).copied()
    }
    pub fn set_search_pattern(&mut self, pattern: String) {
        self.search_pattern = (!pattern.is_empty()).then_some(pattern);
    }
    pub(super) fn new_buffer(&mut self, text: String) -> BufferId {
        let id = self.buffers.insert(rv_core::Buffer::new(text));
        self.next_buffer_number = self
            .next_buffer_number
            .checked_add(1)
            .expect("buffer number overflow");
        self.buffer_numbers.insert(id, self.next_buffer_number);
        id
    }
    pub(super) fn name_buffer(&mut self, path: PathBuf) -> BufferId {
        if let Some((&id, _)) = self.buffer_names.iter().find(|(_, name)| **name == path) {
            return id;
        }
        let id = self.new_buffer(String::new());
        self.buffer_names.insert(id, path);
        id
    }
    pub(super) fn select_alternate(&mut self, name: &str) -> bool {
        let target = if name.as_bytes().first().is_some_and(u8::is_ascii_digit) {
            let number: String = name.chars().take_while(char::is_ascii_digit).collect();
            number.parse::<u32>().ok().and_then(|n| {
                self.buffer_numbers
                    .iter()
                    .find(|(_, number)| **number == n)
                    .map(|(&id, _)| id)
            })
        } else {
            self.buffer_names
                .iter()
                .find(|(_, path)| path.to_string_lossy() == name)
                .map(|(&id, _)| id)
        };
        if let Some(id) = target {
            self.windows[self.active_window].alternate = Some(id);
            true
        } else {
            false
        }
    }
    pub(super) fn special_register(&self, name: char) -> Option<Register> {
        let text = match name {
            '.' => insert_register_text(self.last_insert.as_ref()?),
            ':' => self.last_command.clone()?,
            '/' => self.search_pattern.clone()?,
            '%' => self
                .buffer_names
                .get(&self.windows[self.active_window].buffer)?
                .to_string_lossy()
                .into_owned(),
            '#' => self
                .buffer_names
                .get(&self.windows[self.active_window].alternate?)?
                .to_string_lossy()
                .into_owned(),
            _ => return None,
        };
        Some(Register {
            text,
            kind: RegisterKind::Charwise,
        })
    }
    pub(super) fn put_last_insert(&mut self, before: bool, count: u32) {
        let Some(keys) = self.last_insert.clone() else {
            self.flush_generated_input();
            self.message = Some("直前の挿入がありません".into());
            return;
        };
        self.enter_insert(if before { 'i' } else { 'a' });
        let mut replay = Vec::new();
        if !keys.is_empty() {
            for _ in 0..count {
                replay.extend(keys.iter().copied().map(|key| QueuedKey {
                    key,
                    source: KeySource::Script,
                    remap: false,
                }));
            }
        }
        replay.push(QueuedKey {
            key: Key::Escape,
            source: KeySource::Script,
            remap: false,
        });
        self.prepend_keys(replay);
    }
}

fn insert_register_text(keys: &[Key]) -> String {
    let mut bytes = Vec::new();
    for key in keys {
        match key {
            Key::Char(c) => {
                let mut utf8 = [0; 4];
                for &byte in c.encode_utf8(&mut utf8).as_bytes() {
                    if byte == 0x80 {
                        bytes.extend_from_slice(&[0x80, 0xfe, b'X']);
                    } else {
                        bytes.push(byte);
                    }
                }
            }
            Key::Enter => bytes.push(b'\n'),
            Key::Backspace => bytes.extend_from_slice(&[0x80, b'k', b'b']),
            _ => {}
        }
    }
    let mut text = String::new();
    let mut remaining = bytes.as_slice();
    while !remaining.is_empty() {
        match std::str::from_utf8(remaining) {
            Ok(valid) => {
                text.push_str(valid);
                break;
            }
            Err(error) => {
                let end = error.valid_up_to();
                text.push_str(std::str::from_utf8(&remaining[..end]).expect("valid UTF-8 prefix"));
                text.push(char::from(remaining[end]));
                remaining = &remaining[end + 1..];
            }
        }
    }
    text
}
