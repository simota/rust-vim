use crate::Editor;
use rv_core::{Edit, Pos, Transaction};
use unicode_segmentation::UnicodeSegmentation;

impl Editor {
    pub(super) fn delete_char(&mut self) {
        let pos = self.windows[self.active_window].cursor;
        let line = self.buffer().line(pos.line).expect("cursor line");
        let content = line.strip_suffix('\n').unwrap_or(&line);
        let Some(deleted) = content
            .get(pos.byte..)
            .and_then(|text| text.graphemes(true).next())
        else {
            return;
        };
        let start = self.buffer().pos_to_byte(pos).expect("cursor boundary");
        let byte = if pos.byte + deleted.len() < content.len() {
            pos.byte
        } else {
            content[..pos.byte]
                .grapheme_indices(true)
                .next_back()
                .map_or(0, |(byte, _)| byte)
        };
        let after = Pos {
            line: pos.line,
            byte,
        };
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].apply(Transaction {
            mark_policy: rv_core::MarkPolicy::Text,
            edits: vec![Edit {
                range: start..start + deleted.len(),
                text: "".into(),
            }],
            cursor_before: pos,
            cursor_after: after,
        });
        self.set_cursor(after);
        let value = [deleted.to_owned(), "v".to_owned()];
        self.registers.insert("\"".to_owned(), value.clone());
        self.registers.insert("-".to_owned(), value);
    }
}
