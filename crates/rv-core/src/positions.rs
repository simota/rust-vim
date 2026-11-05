use crate::{Buffer, Pos};
use unicode_segmentation::UnicodeSegmentation;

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
        if pos.byte > text.len() || !text.is_char_boundary(pos.byte) {
            return None;
        }
        Some(self.rope.line_to_byte(pos.line) + pos.byte)
    }

    pub fn grapheme_to_pos(&self, line: usize, index: usize) -> Option<Pos> {
        let text = self.line_content(line)?;
        let byte = text
            .grapheme_indices(true)
            .map(|(byte, _)| byte)
            .chain(std::iter::once(text.len()))
            .nth(index)?;
        Some(Pos { line, byte })
    }

    pub fn pos_to_grapheme(&self, pos: Pos) -> Option<usize> {
        let text = self.line_content(pos.line)?;
        text.grapheme_indices(true)
            .map(|(byte, _)| byte)
            .chain(std::iter::once(text.len()))
            .position(|byte| byte == pos.byte)
    }

    /// 行とバイト位置を画面外も含む任意の値から、直前の書記素境界へ丸める。
    /// 行末はInsertで使う挿入位置を含む。Normalの行末制限はエンジンが行う。
    pub fn floor_pos(&self, pos: Pos) -> Pos {
        let line = pos.line.min(self.line_count() - 1);
        let text = self.line_content(line).expect("clamped line");
        let byte = text
            .grapheme_indices(true)
            .map(|(byte, _)| byte)
            .chain(std::iter::once(text.len()))
            .take_while(|&byte| byte <= pos.byte)
            .last()
            .unwrap_or(0);
        Pos { line, byte }
    }

    fn line_content(&self, line: usize) -> Option<String> {
        let mut text = self.line(line)?;
        if text.ends_with('\n') {
            text.pop();
        }
        Some(text)
    }
}
