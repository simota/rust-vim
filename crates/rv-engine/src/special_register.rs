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
        if self.is_quickfix_buffer(buffer) {
            return Some(("[Quickfix List]".into(), false, false));
        }
        Some((
            self.format_status_file_name(name),
            self.buffer_is_modified(buffer),
            readonly,
        ))
    }

    pub(super) fn format_status_file_name(
        &self,
        path: Option<&std::path::Path>,
    ) -> std::ffi::OsString {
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

    pub fn highest_buffer_number(&self) -> u32 {
        self.next_buffer_number
    }

    pub fn match_buffer_name(
        &self,
        name: &rv_core::ByteText,
    ) -> Result<BufferId, rv_core::ByteText> {
        use rv_core::{Buffer, ByteText};
        use rv_regex::{CompileOptions, FilePatternError, Regex};

        let (pattern, _) = rv_regex::convert_file_pattern(&name.to_bytes(), &mut || Ok(()))
            .map_err(|error| match error {
                FilePatternError::Invalid(message) => ByteText::from(message),
                FilePatternError::Io(error) => ByteText::from(error.0),
            })?;
        let pattern = pattern.to_bytes();
        let start = pattern.first() == Some(&b'^');
        let end = pattern.len() > 1 && pattern.last() == Some(&b'$');
        let body = &pattern[usize::from(start)..pattern.len() - usize::from(end)];
        let names: Vec<_> = self
            .named_buffer_paths()
            .map(|(id, path)| {
                let name = ByteText::from_bytes(path.as_os_str().as_encoded_bytes());
                (id, Buffer::with_empty_buffer(name, false).snapshot())
            })
            .collect();
        let options = CompileOptions {
            ignore_case: self.fileignorecase(),
            magic: self.magic(),
            ..CompileOptions::default()
        };
        let mut ambiguous = false;
        // Try substring, prefix, suffix and whole-name matches in that order.
        for (prefix, suffix) in [(false, false), (true, false), (false, true), (true, true)] {
            if (prefix && !start) || (suffix && !end) {
                continue;
            }
            let mut expression = Vec::with_capacity(body.len() + 2);
            if prefix {
                expression.push(b'^');
            }
            expression.extend_from_slice(body);
            if suffix {
                expression.push(b'$');
            }
            let regex =
                Regex::compile_string_text(&ByteText::from_bytes(&expression), options.clone())
                    .map_err(|error| {
                        ByteText::from(error.native_message().unwrap_or("E54: Invalid pattern"))
                    })?;
            let mut found = None;
            for (id, path) in &names {
                if found == Some(*id) {
                    continue;
                }
                let matched = regex
                    .find(path, 0, None)
                    .map_err(|error| ByteText::from(error.to_string()))?;
                if matched.is_none() {
                    continue;
                }
                if found.is_some() {
                    ambiguous = true;
                    found = None;
                    break;
                }
                found = Some(*id);
            }
            if let Some(id) = found {
                return Ok(id);
            }
        }
        let mut diagnostic = ByteText::from(if ambiguous {
            "E93: More than one match for "
        } else {
            "E94: No matching buffer for "
        });
        diagnostic.push_text(name);
        Err(diagnostic)
    }

    /// Supply the host's current time for buffer recency, in seconds.
    pub fn set_buffer_clock_seconds(&mut self, seconds: u64) {
        self.buffer_clock_seconds = seconds;
    }

    pub(super) fn note_buffer_used(&mut self, buffer: BufferId) {
        self.unlisted_buffers.remove(&buffer);
        self.buffer_last_used
            .insert(buffer, self.buffer_clock_seconds);
    }

    pub(super) fn sort_buffers_by_last_use(
        &self,
        candidates: &mut [(BufferId, rv_core::ByteText)],
    ) {
        candidates.sort_by_key(|(id, _)| {
            std::cmp::Reverse(self.buffer_last_used.get(id).copied().unwrap_or(0))
        });
        if candidates
            .first()
            .is_some_and(|(id, _)| Some(*id) == self.ex_filename_buffer('%'))
        {
            candidates.rotate_left(1);
        }
    }

    pub fn complete_buffer_names(
        &self,
        pattern: &rv_core::ByteText,
    ) -> Vec<(BufferId, rv_core::ByteText)> {
        use rv_core::{Buffer, ByteText};
        use rv_regex::{CompileOptions, Regex};

        let bytes = pattern.to_bytes();
        let mut body = Vec::with_capacity(bytes.len());
        let mut bytes = bytes.into_iter();
        while let Some(mut byte) = bytes.next() {
            if byte == b'\\' {
                let Some(escaped) = bytes.next() else { break };
                byte = escaped;
            }
            match byte {
                b'*' => body.extend_from_slice(b".*"),
                b'?' => body.push(b'.'),
                b'.' | b'~' => body.extend_from_slice(&[b'\\', byte]),
                _ => body.push(byte),
            }
        }
        let options = CompileOptions {
            ignore_case: self.fileignorecase()
                || self.global_option("wildignorecase") == Some(&crate::OptionValue::Bool(true)),
            ..CompileOptions::default()
        };
        let paths: Vec<_> = self
            .named_buffer_paths()
            .map(|(id, path)| {
                let name = ByteText::from_bytes(path.as_os_str().as_encoded_bytes());
                let snapshot = Buffer::with_empty_buffer(name.clone(), false).snapshot();
                (id, path, name, snapshot)
            })
            .collect();
        for prefix in [br"\(^\|[/]\)".as_slice(), &[]] {
            let expression = ByteText::from_bytes(&[prefix, &body].concat());
            let Ok(regex) = Regex::compile_string_text(&expression, options.clone()) else {
                return Vec::new();
            };
            let mut matches = Vec::new();
            let mut found = std::collections::HashSet::new();
            for (id, path, name, snapshot) in &paths {
                if !found.contains(id) && matches!(regex.find(snapshot, 0, None), Ok(Some(_))) {
                    found.insert(*id);
                    let name = self
                        .home_directory
                        .as_ref()
                        .and_then(|home| path.strip_prefix(home).ok())
                        .map(|relative| std::path::Path::new("~").join(relative))
                        .map_or_else(
                            || name.clone(),
                            |path| ByteText::from_bytes(path.as_os_str().as_encoded_bytes()),
                        );
                    matches.push((*id, name));
                }
            }
            if !matches.is_empty() {
                matches.sort_by_key(|(id, _)| self.buffer_number(*id));
                return matches;
            }
        }
        Vec::new()
    }

    fn named_buffer_paths(&self) -> impl Iterator<Item = (BufferId, PathBuf)> + '_ {
        self.buffer_numbers.keys().flat_map(move |&id| {
            self.buffer_names
                .get(&id)
                .map(PathBuf::as_path)
                .or_else(|| self.startup_buffer_name(id))
                .into_iter()
                .flat_map(move |name| {
                    let full = self.buffer_full_names.get(&id).cloned().or_else(|| {
                        self.working_directory
                            .as_ref()
                            .map(|directory| directory.join(name))
                    });
                    let home = self
                        .home_directory
                        .as_ref()
                        .and_then(|home| full.as_deref().unwrap_or(name).strip_prefix(home).ok())
                        .map(|path| std::path::Path::new("~").join(path));
                    std::iter::once((id, name.to_path_buf()))
                        .chain(full.into_iter().map(move |path| (id, path)))
                        .chain(home.into_iter().map(move |path| (id, path)))
                })
        })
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
        self.argument_list.clone_from(&arguments);
        self.startup_arguments = arguments;
        for window in self.windows.values_mut() {
            window.argument_index = 0;
        }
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
        self.resume_search_highlights();
        self.search_pattern_magic = magic;
        self.search_no_smartcase = false;
        self.search_pattern = (!pattern.is_empty()).then_some(pattern);
        self.remember_search_slot();
    }
    pub(super) fn remember_search_slot(&mut self) {
        self.search_slot_pattern = self.search_pattern.clone();
        self.search_slot_magic = self.search_pattern_magic;
    }
    pub(super) fn new_buffer(&mut self, text: String) -> BufferId {
        let id = self.buffers.insert(rv_core::Buffer::new(text));
        self.buffers[id].set_journal_recording(self.journal_enabled);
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

    /// Add a file to the listed buffers without loading it or changing windows.
    pub fn add_file_buffer(&mut self, path: PathBuf, line: Option<usize>, alternate: bool) {
        let id = self.name_buffer(path);
        self.relist_buffer(id);
        let pane = &mut self.windows[self.active_window];
        if pane.buffer != id && alternate {
            pane.alternate = Some(id);
        }
        if !self.files.contains_key(&id)
            && let Some(line) = line
        {
            self.initial_buffer_lines.insert(id, line);
        }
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
            self.quickfix.replace_buffer(displaced, buffer);
            self.buffers.remove(displaced);
            self.buffer_names.remove(&displaced);
            self.initial_buffer_lines.remove(&displaced);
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
    pub(super) fn put_last_insert(&mut self, before: bool, count: u32, advance: bool) {
        let Some(mut replay) = self.last_insert_replay(count) else {
            self.flush_generated_input();
            self.message = Some("直前の挿入がありません".into());
            return;
        };
        let cursor = self.windows[self.active_window].cursor;
        if advance
            && self
                .buffer()
                .line_content(cursor.line)
                .unwrap()
                .native_character(cursor.byte)
                .is_some_and(|(character, _)| character != 0)
        {
            replay.push(QueuedKey {
                key: Key::Char('l'),
                source: KeySource::Script,
                remap: false,
            });
        }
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

pub(super) fn folded_filename_key(bytes: &[u8]) -> (Vec<u32>, Vec<u8>) {
    let text = rv_core::ByteText::from_bytes(bytes);
    let mut folded = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let Some((value, len)) = read_filename_character(&text, at) else {
            break;
        };
        folded.push(value);
        at += len;
    }
    (folded, text.slice(at..text.len()).to_bytes())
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
