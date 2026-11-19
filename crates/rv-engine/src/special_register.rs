use crate::{BufferId, Editor, Key, KeySource, QueuedKey, Register, RegisterKind};
use std::path::PathBuf;
impl Editor {
    pub fn buffer_number(&self, id: BufferId) -> Option<u32> {
        self.buffer_numbers.get(&id).copied()
    }
    pub fn buffer_id_by_number(&self, number: u32) -> Option<BufferId> {
        self.buffer_numbers
            .iter()
            .find(|(_, value)| **value == number)
            .map(|(&id, _)| id)
    }
    pub fn buffer_name_by_number(&self, number: u32) -> Option<&std::path::Path> {
        let id = self.buffer_id_by_number(number)?;
        self.buffer_names
            .get(&id)
            .map(PathBuf::as_path)
            .or_else(|| self.startup_buffer_name(id))
    }
    pub fn ex_filename_buffer(&self, name: char) -> Option<BufferId> {
        let window = &self.windows[self.active_window];
        Some(match name {
            '%' => window.buffer,
            '#' => window.alternate?,
            _ => return None,
        })
    }
    pub fn ex_filename(&self, name: char) -> Option<&std::path::Path> {
        let id = self.ex_filename_buffer(name)?;
        self.buffer_number(id)
            .and_then(|number| self.buffer_name_by_number(number))
    }
    pub fn set_search_pattern(&mut self, pattern: String) {
        self.set_search_pattern_text(pattern.into());
    }
    pub fn set_search_pattern_text(&mut self, pattern: rv_core::ByteText) {
        self.store_search_pattern(pattern, true);
    }
    pub(crate) fn set_command_search_pattern(&mut self, pattern: rv_core::ByteText) {
        self.store_search_pattern(pattern, self.magic());
    }
    pub fn magic(&self) -> bool {
        matches!(self.option("magic"), Some(crate::OptionValue::Bool(true)))
    }
    pub(super) fn store_search_pattern(&mut self, pattern: rv_core::ByteText, magic: bool) {
        self.search_pattern_magic = magic;
        self.search_pattern = (!pattern.is_empty()).then_some(pattern);
        self.remember_search_slot();
    }
    pub(super) fn remember_search_slot(&mut self) {
        self.search_slot_pattern = self.search_pattern.clone();
        self.search_slot_magic = self.search_pattern_magic;
    }
    pub(super) fn new_buffer(&mut self, text: String) -> BufferId {
        let id = self.buffers.insert(rv_core::Buffer::new(text));
        self.next_buffer_number = self
            .next_buffer_number
            .checked_add(1)
            .expect("buffer number overflow");
        self.buffer_numbers.insert(id, self.next_buffer_number);
        self.buffer_options
            .insert(id, self.options.scope_values(crate::OptionScope::Buffer));
        self.record_saved_file_options(id);
        id
    }
    pub(super) fn find_named_buffer(&self, path: &std::path::Path) -> Option<BufferId> {
        self.buffer_names
            .iter()
            .chain(self.buffer_full_names.iter())
            .find(|(_, name)| same_buffer_path(name, path))
            .map(|(&id, _)| id)
            .or_else(|| {
                self.buffer_aliases
                    .iter()
                    .find(|(name, _)| same_buffer_path(name, path))
                    .map(|(_, &id)| id)
            })
            .or_else(|| {
                self.buffer_numbers
                    .keys()
                    .find(|&&id| {
                        self.startup_buffer_name(id)
                            .is_some_and(|name| same_buffer_path(name, path))
                    })
                    .copied()
            })
    }
    pub(super) fn name_buffer(&mut self, path: PathBuf) -> BufferId {
        if let Some(id) = self.find_named_buffer(&path) {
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
            '%' | '#' => {
                use std::os::unix::ffi::OsStrExt;
                crate::ByteText::from_bytes(self.ex_filename(name)?.as_os_str().as_bytes())
            }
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

fn insert_register_text(keys: &[Key]) -> rv_core::ByteText {
    let mut bytes = Vec::new();
    for (index, key) in keys.iter().enumerate() {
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
            Key::Native(value) if index > 0 && keys[index - 1] == Key::Char('\x16') => {
                match value.value() {
                    0 => bytes.push(b'\n'),
                    digit @ 48..=57 => bytes.extend_from_slice(format!("{digit:03}").as_bytes()),
                    _ => append_insert_bytes(&mut bytes, *value),
                }
            }
            Key::Native(value) => {
                append_insert_bytes(&mut bytes, *value);
            }
            Key::Backspace => bytes.extend_from_slice(&[0x80, b'k', b'b']),
            _ => {}
        }
    }
    rv_core::ByteText::from_bytes(&bytes)
}

fn append_insert_bytes(bytes: &mut Vec<u8>, value: rv_core::NativeCodepoint) {
    for byte in rv_core::ByteText::from(value).to_bytes() {
        if byte == 0x80 {
            bytes.extend_from_slice(&[0x80, 0xfe, b'X']);
        } else {
            bytes.push(byte);
        }
    }
}

fn same_buffer_path(left: &std::path::Path, right: &std::path::Path) -> bool {
    let significant =
        |component: &std::path::Component<'_>| *component != std::path::Component::CurDir;
    left.components()
        .filter(significant)
        .eq(right.components().filter(significant))
}
