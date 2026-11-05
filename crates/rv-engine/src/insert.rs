use crate::{Editor, Key, Mode};
use rv_core::{Edit, Pos, Transaction};

impl Editor {
    fn previous_pos(&self, pos: Pos) -> Option<Pos> {
        if pos.byte == 0 {
            return None;
        }
        let index = self.buffer().pos_to_grapheme(pos)?;
        self.buffer()
            .grapheme_to_pos(pos.line, index.checked_sub(1)?)
    }

    pub(super) fn enter_insert(&mut self, entry: char) {
        let pos = self.windows[self.active_window].cursor;
        let line = self.buffer().line(pos.line).expect("cursor line");
        let content = line.strip_suffix('\n').unwrap_or(&line);
        let byte = match entry {
            'a' => {
                let index = self.buffer().pos_to_grapheme(pos).expect("grapheme cursor");
                self.buffer()
                    .grapheme_to_pos(pos.line, index + 1)
                    .map_or(pos.byte, |next| next.byte)
            }
            'I' => content
                .char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or(content.len(), |(byte, _)| byte),
            'A' | 'o' => content.len(),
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
            );
            if entry == 'O' {
                self.set_cursor(Pos {
                    line: pos.line,
                    byte: 0,
                });
            }
        }
        let pos = self.windows[self.active_window].cursor;
        self.insert_start = self.buffer().pos_to_byte(pos).expect("insert start");
    }

    pub(super) fn insert_key(&mut self, key: Key) {
        self.insert_key_with_policy(key, rv_core::MarkPolicy::Text);
    }
    fn insert_key_with_policy(&mut self, key: Key, policy: rv_core::MarkPolicy) {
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
            Key::Backspace => {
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
            Key::Char(c) if !c.is_control() || c == '\t' => (byte..byte, c.to_string()),
            Key::Char(_) | Key::Alt(_) => return,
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
        self.buffers[id].apply(Transaction {
            mark_policy: policy,
            edits: vec![Edit {
                range,
                text: text.into_boxed_str(),
            }],
            cursor_before: pos,
            cursor_after: after,
        });
        let after = self
            .buffer()
            .byte_to_pos(end_byte)
            .expect("inserted boundary");
        self.set_cursor(after);
    }
}
