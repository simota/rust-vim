//! Insert mode keyword completion, `Ctrl-N` and `Ctrl-P` (Vim's
//! `ins_complete()` with the default 'complete' sources: the current buffer,
//! then the other loaded buffers). Matches are keywords that start with the
//! keyword before the cursor; cycling past the last match returns to the
//! original text. `Ctrl-E` restores the original text, `Ctrl-Y` accepts, and
//! any other key accepts and is then processed.
use crate::{Editor, Key};
use rv_core::{ByteText, Pos, Transaction};

pub(crate) struct InsertCompletion {
    start: Pos,
    original: String,
    matches: Vec<String>,
    /// `None` shows the original text.
    selected: Option<usize>,
    /// Keys recorded for `.` for the shown match.
    recorded: usize,
}

/// How the mode line describes Insert completion, after its title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertCompletionState {
    /// `match N of M`, 1-based.
    Match(usize, usize),
    /// The only candidate is shown.
    OnlyMatch,
    /// The selection wrapped back to the typed text.
    BackAtOriginal,
    /// Nothing matched the typed text.
    NotFound,
}

/// What the view needs to draw the completion menu.
pub struct InsertCompletionMenu<'a> {
    pub items: &'a [String],
    pub selected: Option<usize>,
    /// Buffer position of the start of the completed word.
    pub start: Pos,
}

fn is_keyword(c: char) -> bool {
    crate::word_class(c) >= 2
}

/// Keywords in `text` that start with `base` and are longer than it, with their byte offsets.
fn line_words<'a>(
    text: &'a str,
    base: &'a str,
    ignore_case: bool,
) -> impl Iterator<Item = (usize, &'a str)> + 'a {
    let mut previous: Option<char> = None;
    let mut words = Vec::new();
    let mut start = None;
    for (at, c) in text.char_indices() {
        let keyword = is_keyword(c);
        let boundary =
            previous.is_none_or(|p| !is_keyword(p) || crate::word_class(p) != crate::word_class(c));
        if keyword && (start.is_none() || boundary) {
            if let Some(begin) = start {
                words.push((begin, &text[begin..at]));
            }
            start = Some(at);
        } else if !keyword && let Some(begin) = start.take() {
            words.push((begin, &text[begin..at]));
        }
        previous = Some(c);
    }
    if let Some(begin) = start {
        words.push((begin, &text[begin..]));
    }
    let base_chars = base.chars().count();
    words.into_iter().filter(move |(_, word)| {
        let chars = word.chars().count();
        if base.is_empty() {
            return chars >= 2;
        }
        chars > base_chars && {
            let prefix: String = word.chars().take(base_chars).collect();
            if ignore_case {
                prefix.to_lowercase() == base.to_lowercase()
            } else {
                prefix == base
            }
        }
    })
}

impl Editor {
    /// The submode title and state Vim shows with 'showmode' while completing,
    /// such as `-- Keyword completion (^N^P)` and `match 2 of 5`.
    pub fn insert_completion_status(&self) -> Option<(&'static str, InsertCompletionState)> {
        if self.mode != crate::Mode::Insert {
            return None;
        }
        if let Some(menu) = self.lsp_completion_menu() {
            let state = match menu.selected {
                Some(index) => InsertCompletionState::Match(index + 1, menu.items.len()),
                None => InsertCompletionState::BackAtOriginal,
            };
            return Some(("-- Omni completion (^O^N^P)", state));
        }
        const TITLE: &str = "-- Keyword completion (^N^P)";
        if self.insert_completion_missed {
            return Some((TITLE, InsertCompletionState::NotFound));
        }
        let completion = self.insert_completion.as_ref()?;
        let state = match (completion.selected, completion.matches.len()) {
            (None, _) => InsertCompletionState::BackAtOriginal,
            (Some(_), 1) => InsertCompletionState::OnlyMatch,
            (Some(index), count) => InsertCompletionState::Match(index + 1, count),
        };
        Some((TITLE, state))
    }

    pub fn insert_completion_menu(&self) -> Option<InsertCompletionMenu<'_>> {
        if let Some(menu) = self.lsp_completion_menu() {
            return Some(menu);
        }
        let completion = self.insert_completion.as_ref()?;
        (completion.matches.len() > 1 && self.mode == crate::Mode::Insert).then(|| {
            InsertCompletionMenu {
                items: &completion.matches,
                selected: completion.selected,
                start: completion.start,
            }
        })
    }

    fn collect_completions(&self, start: Pos, base: &str, backward: bool) -> Vec<String> {
        let ignore_case = self.bool_option("ignorecase");
        let buffer = self.buffer();
        let count = buffer.line_count();
        let mut found: Vec<String> = Vec::new();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut add = |word: &str, found: &mut Vec<String>| {
            if word != base && seen.insert(word.to_owned()) {
                found.push(word.to_owned());
            }
        };
        let line_text = |editor: &Editor, buffer: &rv_core::Buffer, line: usize| {
            let _ = editor;
            let mut text = buffer.line(line).unwrap_or_default();
            if text.ends_with('\n') {
                text.pop();
            }
            text
        };
        // The current buffer from the cursor, wrapping around.
        let current = line_text(self, buffer, start.line);
        let words: Vec<_> = line_words(&current, base, ignore_case).collect();
        if backward {
            for (at, word) in words.iter().rev().filter(|(at, _)| *at < start.byte) {
                let _ = at;
                add(word, &mut found);
            }
            for offset in 1..count {
                let line = (start.line + count - offset) % count;
                let text = line_text(self, buffer, line);
                let words: Vec<_> = line_words(&text, base, ignore_case).collect();
                for (_, word) in words.iter().rev() {
                    add(word, &mut found);
                }
            }
            for (_, word) in words.iter().rev().filter(|(at, _)| *at > start.byte) {
                add(word, &mut found);
            }
        } else {
            for (_, word) in words.iter().filter(|(at, _)| *at > start.byte) {
                add(word, &mut found);
            }
            for offset in 1..count {
                let line = (start.line + offset) % count;
                let text = line_text(self, buffer, line);
                for (_, word) in line_words(&text, base, ignore_case) {
                    add(word, &mut found);
                }
            }
            for (_, word) in words.iter().filter(|(at, _)| *at < start.byte) {
                add(word, &mut found);
            }
        }
        // Then the other loaded buffers, from their first line.
        let active = self.windows[self.active_window].buffer;
        for (id, other) in self.buffers.iter() {
            if id == active {
                continue;
            }
            for line in 0..other.line_count() {
                let text = line_text(self, other, line);
                for (_, word) in line_words(&text, base, ignore_case) {
                    add(word, &mut found);
                }
            }
        }
        found
    }

    /// `Ctrl-N` (`backward` false) and `Ctrl-P` in Insert mode.
    pub(super) fn insert_complete(&mut self, backward: bool) {
        if self.insert_completion.is_none() {
            let pos = self.windows[self.active_window].cursor;
            let text = self.line_string(pos.line);
            let mut start = pos.byte.min(text.len());
            while let Some(c) = text[..start].chars().next_back() {
                if !is_keyword(c) {
                    break;
                }
                start -= c.len_utf8();
            }
            let original = text[start..pos.byte.min(text.len())].to_owned();
            let start = Pos {
                line: pos.line,
                byte: start,
            };
            let mut matches = self.collect_completions(start, &original, backward);
            if backward {
                // The menu lists matches in buffer order; Ctrl-P starts at the nearest.
                matches.reverse();
            }
            if matches.is_empty() {
                if self.show_mode() {
                    // Vim reports the miss next to the completion mode, which stays visible.
                    self.insert_completion_missed = true;
                    self.message = None;
                } else {
                    self.report_text_cursor_message("E486: Pattern not found".into());
                }
                self.flush_generated_input();
                return;
            }
            self.insert_completion = Some(InsertCompletion {
                start,
                original,
                matches,
                selected: None,
                recorded: 0,
            });
        }
        let completion = self.insert_completion.as_mut().expect("completion");
        let forward = !backward;
        let count = completion.matches.len();
        completion.selected = match (completion.selected, forward) {
            (None, true) => Some(0),
            (None, false) => Some(count - 1),
            (Some(index), true) => (index + 1 < count).then_some(index + 1),
            (Some(index), false) => index.checked_sub(1),
        };
        self.show_completion();
    }

    /// Replaces the completed word with the selected match or the original text.
    fn show_completion(&mut self) {
        let Some(completion) = self.insert_completion.as_ref() else {
            return;
        };
        let text = completion
            .selected
            .map_or(completion.original.clone(), |index| {
                completion.matches[index].clone()
            });
        let original = completion.original.clone();
        let start = completion.start;
        let recorded = completion.recorded;
        let pos = self.windows[self.active_window].cursor;
        let (Some(begin), Some(end)) = (
            self.buffer().native_position(start),
            self.buffer().native_position(pos),
        ) else {
            return;
        };
        let new: ByteText = text.clone().into();
        let after = rv_core::NativePos {
            line: begin.line,
            column: begin.column + new.native_offset(new.len()),
        };
        if let Some(prepared) = self.buffer().prepare_native_edit(begin..end, new, after) {
            let undo_save = if self.insert_undo_saved {
                rv_core::UndoSave::Continue
            } else {
                rv_core::UndoSave::Save
            };
            self.with_context_marks(|buffer| {
                buffer.apply(Transaction {
                    undo_save,
                    mark_policy: prepared.mark_policy,
                    edits: vec![prepared.edit],
                    cursor_before: pos,
                    cursor_after: prepared.cursor_after,
                })
            });
            self.insert_undo_saved = true;
            self.set_cursor(prepared.cursor_after);
        }
        // `.` repeats the inserted text, not the completion keys.
        let mut keys: Vec<Key> = Vec::new();
        if let Some(suffix) = text.strip_prefix(&original) {
            keys.extend(suffix.chars().map(Key::Char));
        } else {
            keys.extend(std::iter::repeat_n(
                Key::Backspace,
                original.chars().count(),
            ));
            keys.extend(text.chars().map(Key::Char));
        }
        if let Some(record) = self.insert_recording.as_mut() {
            let keep = record.len().saturating_sub(recorded);
            record.truncate(keep);
            record.extend(keys.iter().copied());
        }
        if let Some(completion) = self.insert_completion.as_mut() {
            completion.recorded = keys.len();
        }
    }

    /// A key while completing: returns true when the key was consumed.
    pub(super) fn completion_key(&mut self, key: Key) -> bool {
        if self.insert_completion.is_none() {
            return false;
        }
        match key {
            Key::Char('\x0e') | Key::Control('n') => {
                self.insert_complete(false);
                true
            }
            Key::Char('\x10') | Key::Control('p') => {
                self.insert_complete(true);
                true
            }
            Key::Char('\x19') | Key::Control('y') if self.insert_completion_menu().is_none() => {
                // Without a menu Ctrl-Y copies the character above (ins_copychar).
                self.insert_completion = None;
                false
            }
            Key::Char('\x05') | Key::Control('e') => {
                if let Some(completion) = self.insert_completion.as_mut() {
                    completion.selected = None;
                }
                self.show_completion();
                self.insert_completion = None;
                true
            }
            Key::Char('\x19') | Key::Control('y') => {
                self.insert_completion = None;
                true
            }
            _ => {
                self.insert_completion = None;
                false
            }
        }
    }
}
