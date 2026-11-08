use crate::{Buffer, Pos};

impl Buffer {
    pub fn byte_to_char(&self, byte: usize) -> Option<usize> {
        let index = self.rope.try_byte_to_char(byte).ok()?;
        (self.rope.char_to_byte(index) == byte).then_some(index)
    }

    pub fn char_to_byte(&self, index: usize) -> Option<usize> {
        self.rope.try_char_to_byte(index).ok()
    }

    pub fn byte_to_pos(&self, byte: usize) -> Option<Pos> {
        self.byte_to_char(byte)?;
        let line = self.rope.byte_to_line(byte);
        Some(Pos {
            line,
            byte: byte - self.rope.line_to_byte(line),
        })
    }

    pub fn pos_to_byte(&self, pos: Pos) -> Option<usize> {
        let text = self.line_content(pos.line)?;
        if pos.byte > text.len_bytes() || !text.is_char_boundary(pos.byte) {
            return None;
        }
        Some(self.rope.line_to_byte(pos.line) + pos.byte)
    }

    pub fn grapheme_to_pos(&self, line: usize, index: usize) -> Option<Pos> {
        let text = self.line_content(line)?;
        let byte = text
            .graphemes()
            .map(|(byte, _)| byte)
            .chain(std::iter::once(text.len_bytes()))
            .nth(index)?;
        Some(Pos { line, byte })
    }

    pub fn pos_to_grapheme(&self, pos: Pos) -> Option<usize> {
        let text = self.line_content(pos.line)?;
        text.graphemes()
            .map(|(byte, _)| byte)
            .chain(std::iter::once(text.len_bytes()))
            .position(|byte| byte == pos.byte)
    }

    /// 行末の挿入位置を含む、直前の書記素境界へ丸める。
    pub fn floor_pos(&self, pos: Pos) -> Pos {
        let line = pos.line.min(self.line_count() - 1);
        let byte = self
            .line_content(line)
            .expect("clamped line")
            .floor_boundary(pos.byte);
        Pos { line, byte }
    }

    /// 不正な原byteに接するNative cursorは、UTF8途中の位置も保持する。
    pub fn editing_floor_pos(&self, pos: Pos) -> Pos {
        let line = pos.line.min(self.line_count() - 1);
        let byte = self
            .line_content(line)
            .unwrap()
            .editing_floor_boundary(pos.byte);
        Pos { line, byte }
    }
}
