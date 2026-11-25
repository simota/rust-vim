use crate::{BufferId, Editor, Key, KeySource, QueuedKey, Register, RegisterKind};
use std::path::PathBuf;
impl Editor {
    pub fn status_line_file_name(&self) -> std::ffi::OsString {
        self.format_status_file_name(self.ex_filename('%'))
    }

    pub fn window_status(
        &self,
        window: crate::WindowId,
    ) -> Option<(std::ffi::OsString, bool, bool)> {
        let buffer = self.windows.get(window)?.buffer;
        let name = self
            .buffer_number(buffer)
            .and_then(|number| self.buffer_name_by_number(number));
        let readonly = self.buffer_options.get(&buffer)?.get("readonly")
            == Some(&crate::OptionValue::Bool(true));
        Some((
            self.format_status_file_name(name),
            self.buffer_is_modified(buffer),
            readonly,
        ))
    }

    fn format_status_file_name(&self, path: Option<&std::path::Path>) -> std::ffi::OsString {
        let Some(path) = path else {
            return "[No Name]".into();
        };
        if let Some(rest) = self
            .home_directory
            .as_ref()
            .and_then(|home| path.strip_prefix(home).ok())
        {
            return std::path::Path::new("~").join(rest).into_os_string();
        }
        path.as_os_str().to_owned()
    }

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
    pub fn set_startup_arguments(&mut self, arguments: Vec<std::path::PathBuf>) {
        self.startup_arguments = arguments;
    }

    pub fn startup_arguments(&self) -> &[std::path::PathBuf] {
        &self.startup_arguments
    }

    pub fn set_oldfiles(&mut self, names: Vec<PathBuf>) {
        self.oldfiles = names;
    }

    pub fn oldfile(&self, index: i32) -> Option<&std::path::Path> {
        let offset = i64::from(index) - 1;
        let position = if offset < 0 {
            self.oldfiles
                .len()
                .checked_sub(offset.unsigned_abs() as usize)?
        } else {
            offset as usize
        };
        self.oldfiles.get(position).map(PathBuf::as_path)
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
    /// File paths are resolved against the directory provided by the host.
    pub fn set_working_directory(&mut self, directory: PathBuf) {
        self.working_directory = Some(directory);
    }

    pub(super) fn find_named_buffer(&self, path: &std::path::Path) -> Option<BufferId> {
        self.find_named_buffer_by(path, false).or_else(|| {
            self.fileignorecase()
                .then(|| self.find_named_buffer_by(path, true))
                .flatten()
        })
    }
    fn find_named_buffer_by(&self, path: &std::path::Path, ignore_case: bool) -> Option<BufferId> {
        let same_path = |name: &std::path::Path| {
            if same_buffer_path(name, path, ignore_case) {
                return true;
            }
            let Some(directory) = self.working_directory.as_deref() else {
                return false;
            };
            match (name.is_absolute(), path.is_absolute()) {
                (true, false) => same_buffer_path(name, &directory.join(path), ignore_case),
                (false, true) => same_buffer_path(&directory.join(name), path, ignore_case),
                _ => false,
            }
        };
        self.buffer_names
            .iter()
            .chain(self.buffer_full_names.iter())
            .find(|(_, name)| same_path(name))
            .map(|(&id, _)| id)
            .or_else(|| {
                self.buffer_aliases
                    .iter()
                    .find(|(name, _)| same_path(name))
                    .map(|(_, &id)| id)
            })
            .or_else(|| {
                self.buffer_numbers
                    .keys()
                    .find(|&&id| self.startup_buffer_name(id).is_some_and(same_path))
                    .copied()
            })
    }
    pub fn is_known_buffer_path(&self, path: &std::path::Path, current_only: bool) -> bool {
        self.find_named_buffer_by(path, false)
            .is_some_and(|id| !current_only || id == self.windows[self.active_window].buffer)
    }

    pub fn file_alias_candidates(&self, current_only: bool) -> Vec<PathBuf> {
        if !self.fileignorecase() && self.working_directory.is_none() {
            return Vec::new();
        }
        if current_only {
            return self
                .file_state()
                .map(|file| file.path.clone())
                .or_else(|| self.ex_filename('%').map(std::path::Path::to_path_buf))
                .into_iter()
                .collect();
        }
        let mut candidates: Vec<_> = self
            .buffer_numbers
            .iter()
            .filter_map(|(&id, &number)| {
                self.buffer_names
                    .get(&id)
                    .map(PathBuf::as_path)
                    .or_else(|| self.startup_buffer_name(id))
                    .map(|name| (number, name))
            })
            .collect();
        candidates.sort_unstable_by_key(|&(number, _)| std::cmp::Reverse(number));
        candidates
            .into_iter()
            .map(|(_, name)| name.to_path_buf())
            .collect()
    }

    pub(super) fn name_buffer(&mut self, path: PathBuf) -> BufferId {
        if let Some(id) = self.find_named_buffer(&path) {
            return id;
        }
        let id = self.new_buffer(String::new());
        self.buffer_names.insert(id, path);
        id
    }

    pub(super) fn adopt_file_name(&mut self, buffer: BufferId, path: PathBuf) -> bool {
        if let Some(displaced) = self.find_named_buffer(&path)
            && displaced != buffer
        {
            if self
                .windows
                .values()
                .any(|window| window.buffer == displaced)
            {
                return false;
            }
            let number = self.buffer_numbers[&displaced];
            let previous = &self.buffers[displaced];
            self.file_marks.retain(|&name, mark| {
                if *mark != crate::marks::FileMark::InBuffer(displaced) {
                    return true;
                }
                let Some(pos) = previous.mark(name) else {
                    return false;
                };
                *mark = crate::marks::FileMark::RemovedBuffer {
                    number,
                    position: rv_core::NativePos {
                        line: pos.line,
                        column: previous
                            .native_byte_column(pos)
                            .expect("file mark byte column"),
                    },
                };
                true
            });
            self.buffers.remove(displaced);
            self.buffer_names.remove(&displaced);
            self.buffer_full_names.remove(&displaced);
            self.buffer_aliases.retain(|_, id| *id != displaced);
            self.buffer_numbers.remove(&displaced);
            self.buffer_options.remove(&displaced);
            self.saved_versions.remove(&displaced);
            self.saved_file_options.remove(&displaced);
            self.files.remove(&displaced);
            self.unloaded_file_options.remove(&displaced);
            self.no_eol_lines.remove(&displaced);
            self.readonly_warned.remove(&displaced);
            self.local_mappings.remove(&displaced);
            for window in self.windows.values_mut() {
                window.options.remove(&displaced);
                if window.alternate == Some(displaced) {
                    window.alternate = None;
                }
            }
        }
        self.buffer_names.insert(buffer, path);
        true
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
        let Some(replay) = self.last_insert_replay(count) else {
            self.flush_generated_input();
            self.message = Some("直前の挿入がありません".into());
            return;
        };
        self.enter_insert(if before { 'i' } else { 'a' });
        self.prepend_keys(replay);
    }

    pub(super) fn last_insert_replay(&self, count: u32) -> Option<Vec<QueuedKey>> {
        let keys = self.last_insert.as_ref()?;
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
        Some(replay)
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

/// Compares path spellings using Vim's case-insensitive buffer-name rules.
pub fn filename_matches_ignore_case(left: &std::path::Path, right: &std::path::Path) -> bool {
    same_buffer_path(left, right, true)
}

fn same_buffer_path(left: &std::path::Path, right: &std::path::Path, ignore_case: bool) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let significant =
        |component: &std::path::Component<'_>| *component != std::path::Component::CurDir;
    let left = left.components().filter(significant);
    let right = right.components().filter(significant);
    if !ignore_case {
        return left.eq(right);
    }
    let left: PathBuf = left.collect();
    let right: PathBuf = right.collect();
    filename_bytes_eq_ignore_case(left.as_os_str().as_bytes(), right.as_os_str().as_bytes())
}

pub fn filename_bytes_eq_ignore_case(left: &[u8], right: &[u8]) -> bool {
    if left == right {
        return true;
    }
    if let (Ok(left), Ok(right)) = (std::str::from_utf8(left), std::str::from_utf8(right)) {
        return left
            .chars()
            .map(rv_regex::case_fold_char)
            .eq(right.chars().map(rv_regex::case_fold_char));
    }
    let left = rv_core::ByteText::from_bytes(left);
    let right = rv_core::ByteText::from_bytes(right);
    let mut at_left = 0;
    let mut at_right = 0;
    loop {
        let a = read_filename_character(&left, at_left);
        let b = read_filename_character(&right, at_right);
        match (a, b) {
            (Some((0, _)), b) => return b.is_some_and(|(value, _)| value == 0),
            (_, Some((0, _))) => return false,
            (Some((a, len_a)), Some((b, len_b))) if a == b => {
                at_left += len_a;
                at_right += len_b;
            }
            (Some(_), Some(_)) => return false,
            // Vim continues bytewise from the first malformed sequence.
            _ => {
                return left.slice(at_left..left.len()).to_bytes()
                    == right.slice(at_right..right.len()).to_bytes();
            }
        }
    }
}

fn read_filename_character(text: &rv_core::ByteText, at: usize) -> Option<(u32, usize)> {
    let Some(character) = text.as_str()[at..].chars().next() else {
        return Some((0, 0));
    };
    let (value, len) = if text.raw_byte_at(at).is_some() {
        text.raw_utf8_at(at)?
    } else {
        (character as u32, character.len_utf8())
    };
    let folded = char::from_u32(value).map_or(value, |c| rv_regex::case_fold_char(c) as u32);
    Some((folded, len))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};

    #[test]
    fn filename_case_folding_stops_at_invalid_utf8() {
        for (left, right, expected) in [
            (
                b"Alpha\xff.txt".as_slice(),
                b"alpha\xff.txt".as_slice(),
                true,
            ),
            (b"Alpha\xff.TXT", b"alpha\xff.txt", false),
            ("Ä".as_bytes(), "ä".as_bytes(), true),
            (b"\xc3\x84\xff.txt", b"\xc3\xa4\xff.txt", true),
            (b"Alpha\xff.txt", "alphaÿ.txt".as_bytes(), false),
            (b"A\xc1\x81.txt", b"aa.txt", true),
            (b"X\xff/FILE", b"x\xff/file", false),
        ] {
            assert_eq!(
                filename_matches_ignore_case(
                    Path::new(OsStr::from_bytes(left)),
                    Path::new(OsStr::from_bytes(right)),
                ),
                expected,
                "{left:?} vs {right:?}"
            );
        }
    }
}
