use crate::{Editor, Key, Mode};
use rv_core::{Edit, Pos, Transaction};

impl Editor {
    fn previous_pos(&self, pos: Pos) -> Option<Pos> {
        let byte = self
            .buffer()
            .line_content(pos.line)?
            .previous_boundary(pos.byte)?;
        Some(Pos { byte, ..pos })
    }

    pub(super) fn enter_insert(&mut self, entry: char) {
        self.begin_insert_change(entry);
        self.generated_insert_run = false;
        self.insert_undo_saved = false;
        self.insert_count = 1;
        self.insert_open_line = matches!(entry, 'o' | 'O');
        let pos = self.windows[self.active_window].cursor;
        let content = self.buffer().line_content(pos.line).expect("cursor line");
        let byte = match entry {
            'a' => content.next_boundary(pos.byte).unwrap_or(pos.byte),
            'I' => content
                .char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or(content.len_bytes(), |(byte, _)| byte),
            'A' | 'o' => content.len_bytes(),
            'O' => 0,
            _ => pos.byte,
        };
        self.set_cursor(Pos {
            line: pos.line,
            byte,
        });
        self.mode = Mode::Insert;
        if matches!(entry, 'o' | 'O') {
            self.insert_key_with_policy(
                Key::Enter,
                rv_core::MarkPolicy::Linewise {
                    at: pos.line + usize::from(entry == 'o'),
                    deleted: 0,
                    inserted: 1,
                },
                Some(pos),
            );
            if entry == 'O' {
                self.set_cursor(Pos {
                    line: pos.line,
                    byte: 0,
                });
            }
        }
        self.insert_undo_saved = false;
        let pos = self.windows[self.active_window].cursor;
        self.insert_start = self.buffer().pos_to_byte(pos).expect("insert start");
        self.insert_recording = Some(Vec::new());
    }

    pub(super) fn insert_key(&mut self, key: Key) {
        let key = match key {
            Key::Control(c) => Key::Char(c),
            Key::Alt(c) => Key::Char(if c.is_ascii() {
                char::from(c as u8 | 0x80)
            } else {
                c
            }),
            key => key,
        };
        if key == Key::Escape {
            self.generated_insert_run = false;
            if let Some(record) = self.insert_recording.take() {
                self.save_insert_change(&record);
                self.last_insert = Some(record);
            }
            let unit = self.last_insert.as_deref().unwrap_or(&[]);
            if self.insert_count > 1 && (!unit.is_empty() || self.insert_open_line) {
                self.insert_count -= 1;
                let mut replay = Vec::new();
                if self.insert_open_line {
                    replay.push(Key::Enter);
                }
                replay.extend_from_slice(unit);
                replay.push(Key::Escape);
                self.prepend_script(replay);
                return;
            }
            self.insert_count = 1;
            let id = self.windows[self.active_window].buffer;
            let start = self
                .buffer()
                .byte_to_pos(self.insert_start)
                .expect("insert start");
            let end = self.windows[self.active_window].cursor;
            self.buffers[id].set_operation_marks(start, end);
            self.buffers[id].set_mark('^', end);
            self.insert_key_with_policy(key, rv_core::MarkPolicy::Text, None);
            self.finish_change();
        } else {
            let version = self.buffer().version();
            self.insert_key_with_policy(key, rv_core::MarkPolicy::Text, None);
            if self.buffer().version() != version
                && let Some(record) = self.insert_recording.as_mut()
            {
                record.push(key);
            }
        }
    }
    fn insert_key_with_policy(
        &mut self,
        key: Key,
        policy: rv_core::MarkPolicy,
        before: Option<Pos>,
    ) {
        let generated_literal = self
            .current_input
            .is_some_and(|input| input.source != crate::KeySource::Typed)
            && matches!(key, Key::Char(c) if !c.is_ascii_control());
        let mark_change = !generated_literal || !self.generated_insert_run;
        self.generated_insert_run = generated_literal;
        let pos = self.windows[self.active_window].cursor;
        let byte = self.buffer().pos_to_byte(pos).expect("cursor boundary");
        let (range, text) = match key {
            Key::Escape => {
                self.mode = Mode::Normal;
                if let Some(previous) = self.previous_pos(pos) {
                    self.set_cursor(previous);
                }
                return;
            }
            Key::Backspace | Key::Char('\x08') => {
                if byte <= self.insert_start || pos.byte == 0 {
                    return;
                }
                let start = if let Some(previous) = self.previous_pos(pos) {
                    self.buffer()
                        .pos_to_byte(previous)
                        .expect("previous boundary")
                } else {
                    return;
                };
                (start..byte, String::new())
            }
            Key::Enter => (byte..byte, "\n".to_owned()),
            Key::Char(c) if !c.is_ascii_control() || c == '\t' => (byte..byte, c.to_string()),
            Key::Char(_) | Key::Alt(_) | Key::Control(_) => return,
        };
        let start = self
            .buffer()
            .byte_to_pos(range.start)
            .expect("edit boundary");
        let end_byte = range.start + text.len();
        let after = if text.contains('\n') {
            Pos {
                line: start.line + 1,
                byte: 0,
            }
        } else {
            Pos {
                line: start.line,
                byte: start.byte + text.len(),
            }
        };
        let id = self.windows[self.active_window].buffer;
        let undo_save = if self.insert_undo_saved {
            rv_core::UndoSave::Continue
        } else {
            rv_core::UndoSave::Save
        };
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save,
                mark_policy: policy,
                edits: vec![Edit {
                    range,
                    text: text.into(),
                }],
                cursor_before: before.unwrap_or(pos),
                cursor_after: after,
            })
        });
        self.insert_undo_saved = true;
        if mark_change {
            self.buffers[id].set_change_mark(start);
        }
        let after = self
            .buffer()
            .byte_to_pos(end_byte)
            .expect("inserted boundary");
        self.set_cursor(after);
    }
}
