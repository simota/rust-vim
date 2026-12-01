use crate::{Editor, Key, OptionValue};
use rv_core::ByteText;
use std::collections::VecDeque;

struct Entry {
    text: ByteText,
    delimiter: char,
}
struct Browse {
    kind: usize,
    delimiter: char,
    index: usize,
    prefix: Option<ByteText>,
}
#[derive(Default)]
pub(super) struct History {
    entries: [VecDeque<Entry>; 2],
    capacity: usize,
    browse: Option<Browse>,
    tick: u64,
    last_search_tick: Option<u64>,
}
impl History {
    pub(super) fn typed(&mut self) {
        self.tick = self.tick.wrapping_add(1);
    }
    fn begin(&mut self, capacity: usize, delimiter: char) {
        if capacity != self.capacity {
            for entries in &mut self.entries {
                let remove = entries.len().saturating_sub(capacity);
                entries.drain(..remove);
            }
            self.capacity = capacity;
            if capacity == 0 {
                self.last_search_tick = None;
            }
        }
        let kind = usize::from(delimiter != ':');
        self.browse = Some(Browse {
            kind,
            delimiter,
            index: self.entries[kind].len(),
            prefix: None,
        });
    }
    pub(super) fn edit(&mut self, key: Key) {
        if !matches!(
            key,
            Key::Up | Key::Down | Key::Left | Key::Right | Key::Char('\x10' | '\x0e')
        ) && let Some(browse) = self.browse.as_mut()
        {
            browse.prefix = None;
        }
    }
    fn remember(&mut self, text: &ByteText, delimiter: char) {
        self.browse = None;
        if text.is_empty() || self.capacity == 0 {
            return;
        }
        let kind = usize::from(delimiter != ':');
        let entries = &mut self.entries[kind];
        if kind == 1 && self.last_search_tick == Some(self.tick) {
            entries.pop_back();
        }
        let existing = entries
            .iter()
            .position(|entry| entry.text == *text && entry.delimiter == delimiter);
        if let Some(index) = existing {
            entries.remove(index);
        }
        self.last_search_tick = if kind == 1 && existing.is_none() {
            Some(self.tick)
        } else if kind == 1 {
            None
        } else {
            self.last_search_tick
        };
        entries.push_back(Entry {
            text: text.clone(),
            delimiter,
        });
        if entries.len() > self.capacity {
            entries.pop_front();
        }
    }
    fn select(
        &mut self,
        text: &ByteText,
        cursor: usize,
        backwards: bool,
        filtered: bool,
    ) -> Option<ByteText> {
        if self.capacity == 0 {
            return None;
        }
        let browse = self.browse.as_mut()?;
        let entries = &self.entries[browse.kind];
        let prefix = browse.prefix.get_or_insert_with(|| text.slice(0..cursor));
        let found = if backwards {
            (0..browse.index)
                .rev()
                .find(|&i| !filtered || entries[i].text.to_bytes().starts_with(&prefix.to_bytes()))
        } else if browse.index == entries.len() {
            None
        } else {
            ((browse.index + 1)..entries.len())
                .find(|&i| !filtered || entries[i].text.to_bytes().starts_with(&prefix.to_bytes()))
                .or(Some(entries.len()))
        }?;
        browse.index = found;
        if found == entries.len() {
            return Some(prefix.clone());
        }
        let entry = &entries[found];
        if browse.kind == 0 || browse.delimiter == entry.delimiter {
            return Some(entry.text.clone());
        }
        let mut out = ByteText::from("");
        let mut previous = None;
        for (at, c) in entry.text.as_str().char_indices() {
            if c == entry.delimiter && previous != Some('\\') {
                out.push(browse.delimiter);
            } else {
                if c == browse.delimiter && previous != Some('\\') {
                    out.push('\\');
                }
                out.push_text(&entry.text.slice(at..at + c.len_utf8()));
            }
            previous = Some(c);
        }
        Some(out)
    }
}
impl Editor {
    /// Adds a search pattern to the history, as `*` and `#` do.
    pub(super) fn add_search_history(&mut self, pattern: &ByteText, delimiter: char) {
        let capacity = match self.option("history") {
            Some(OptionValue::Int(n)) => *n as usize,
            _ => 50,
        };
        self.command_history.begin(capacity, delimiter);
        self.command_history.remember(pattern, delimiter);
        self.command_history.browse = None;
    }
    pub(super) fn begin_command_history(&mut self) {
        self.command_line_rows = 1;
        self.completion_body_scroll = 0;
        self.wrapped_file_read_scroll = 0;
        let capacity = match self.option("history") {
            Some(OptionValue::Int(n)) => *n as usize,
            _ => 50,
        };
        let delimiter = self
            .command_line_prompt()
            .chars()
            .next()
            .expect("command prompt");
        self.command_history.begin(capacity, delimiter);
    }
    pub(super) fn remember_command_history(&mut self, typed: bool) {
        if let Some(command) = self.command_line.as_ref() {
            let delimiter = self
                .command_line_prompt()
                .chars()
                .next()
                .expect("command prompt");
            if self.command_line_typed || typed || delimiter != ':' {
                self.command_history.remember(command, delimiter);
            } else {
                self.command_history.browse = None;
            }
        }
    }
    pub(super) fn browse_command_history(&mut self, key: Key) {
        let Some(command) = self.command_line.as_ref() else {
            return;
        };
        let cursor = self.command_line_cursor.unwrap_or(command.len());
        if let Some(command) = self.command_history.select(
            command,
            cursor,
            matches!(key, Key::Up | Key::Char('\x10')),
            matches!(key, Key::Up | Key::Down),
        ) {
            self.command_line_cursor = Some(command.len());
            self.command_line = Some(command);
            self.redraw_command_line_echo();
            self.sync_command_line_cursor();
        } else if self.command_history.capacity > 0 {
            self.flush_generated_input();
        }
    }
}
