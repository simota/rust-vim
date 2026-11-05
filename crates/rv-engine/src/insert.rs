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

    pub(super) fn insert_key(&mut self, key: Key) {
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
                let start = if let Some(previous) = self.previous_pos(pos) {
                    self.buffer()
                        .pos_to_byte(previous)
                        .expect("previous boundary")
                } else if pos.line > 0 {
                    byte - 1
                } else {
                    return;
                };
                (start..byte, String::new())
            }
            Key::Enter => (byte..byte, "\n".to_owned()),
            Key::Char(c) if !c.is_control() => (byte..byte, c.to_string()),
            Key::Char(_) => return,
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
