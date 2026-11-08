use crate::{Buffer, ByteText, Edit, MarkPolicy, Pos, internal_column, native_column};
use ropey::Rope;
use std::{collections::BTreeSet, ops::Range};

/// 行と、その行の原byte列（0始まり）。Posのstorage byteとは区別する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePos {
    pub line: usize,
    pub column: usize,
}

/// Native範囲を、Buffer::applyが受け付けるUTF8境界へ変換した結果。
#[derive(Clone, Debug)]
pub struct PreparedNativeEdit {
    pub edit: Edit,
    pub mark_policy: MarkPolicy,
    /// 合法化後のstorage位置。Nativeの報告に従いscalar途中も表せる。
    pub cursor_after: Pos,
}

fn storage_position(rope: &Rope, raw: &BTreeSet<usize>, pos: NativePos) -> Option<Pos> {
    let line = rope.get_line(pos.line)?;
    let length = line.len_bytes()
        - usize::from(line.get_char(line.len_chars().saturating_sub(1)) == Some('\n'));
    let limit = native_column(
        rope,
        raw,
        Pos {
            line: pos.line,
            byte: length,
        },
    )?;
    if pos.column > limit {
        return None;
    }
    Some(Pos {
        line: pos.line,
        byte: internal_column(rope, raw, pos.line, pos.column),
    })
}

impl Buffer {
    /// 操作markは行末の外にも列を保持するため、cursor用の範囲検査を行わない。
    pub fn native_mark_position(&self, pos: NativePos) -> Pos {
        Pos {
            line: pos.line,
            byte: internal_column(&self.rope, &self.raw, pos.line, pos.column),
        }
    }

    pub fn native_position(&self, pos: Pos) -> Option<NativePos> {
        let native = NativePos {
            line: pos.line,
            column: self.native_byte_column(pos)?,
        };
        (self.native_storage_position(native)? == pos).then_some(native)
    }

    /// Nativeの原byte列をstorage位置へ写す。結果はscalarの途中にもなり得る。
    pub fn native_storage_position(&self, pos: NativePos) -> Option<Pos> {
        storage_position(&self.rope, &self.raw, pos)
    }

    fn native_storage_offset(&self, pos: NativePos) -> Option<usize> {
        let pos = self.native_storage_position(pos)?;
        Some(self.rope.line_to_byte(pos.line) + pos.byte)
    }

    /// 両端のscalar断片だけを原byteへ戻し、完全な部分の由来を保つ。
    pub fn native_byte_text(&self, range: Range<NativePos>) -> Option<ByteText> {
        let first = self.native_storage_offset(range.start)?;
        let last = self.native_storage_offset(range.end)?;
        (first <= last).then(|| self.native_storage_text(first..last))
    }

    fn native_storage_text(&self, range: Range<usize>) -> ByteText {
        if range.is_empty() {
            return ByteText::from("");
        }
        let first_char = self.rope.byte_to_char(range.start);
        let last_char = self.rope.byte_to_char(range.end);
        let first = self.rope.char_to_byte(first_char);
        let last = self.rope.char_to_byte(last_char);
        if first_char == last_char {
            let end = self.rope.char_to_byte(first_char + 1);
            let scalar = self.rope.byte_slice(first..end).to_string();
            return ByteText::from_bytes(
                &scalar.as_bytes()[range.start - first..range.end - first],
            );
        }
        let mut text = ByteText::from("");
        let middle = if first < range.start {
            let end = self.rope.char_to_byte(first_char + 1);
            let scalar = self.rope.byte_slice(first..end).to_string();
            text.push_text(&ByteText::from_bytes(
                &scalar.as_bytes()[range.start - first..],
            ));
            end
        } else {
            first
        };
        text.push_text(&self.byte_text(middle..last));
        if last < range.end {
            let end = self.rope.char_to_byte(last_char + 1);
            let scalar = self.rope.byte_slice(last..end).to_string();
            text.push_text(&ByteText::from_bytes(
                &scalar.as_bytes()[..range.end - last],
            ));
        }
        text
    }

    /// Nativeの範囲外の断片を残し、本文を変更せずに安全なEditを準備する。
    pub fn prepare_native_edit(
        &self,
        range: Range<NativePos>,
        text: ByteText,
        cursor_after: NativePos,
    ) -> Option<PreparedNativeEdit> {
        let first = self.native_storage_offset(range.start)?;
        let last = self.native_storage_offset(range.end)?;
        if first > last {
            return None;
        }
        let begin_char = self.rope.byte_to_char(first);
        let end_char = self.rope.byte_to_char(last);
        let begin = self.rope.char_to_byte(begin_char);
        let end = if self.rope.char_to_byte(end_char) == last {
            last
        } else {
            self.rope.char_to_byte(end_char + 1)
        };
        let mut replacement = self.native_storage_text(begin..first);
        replacement.push_text(&text);
        replacement.push_text(&self.native_storage_text(last..end));
        let edit = Edit {
            range: begin..end,
            text: replacement,
        };
        let mut preview = self.rope.clone();
        preview.remove(begin_char..self.rope.byte_to_char(end));
        preview.insert(begin_char, edit.text.as_str());
        let raw = self
            .raw
            .iter()
            .filter_map(|&at| {
                if at < begin {
                    Some(at)
                } else if at >= end {
                    Some(at - (end - begin) + edit.text.len())
                } else {
                    None
                }
            })
            .chain(edit.text.raw.iter().map(|at| begin + at))
            .collect();
        let cursor_after = storage_position(&preview, &raw, cursor_after)?;
        Some(PreparedNativeEdit {
            edit,
            mark_policy: MarkPolicy::NativeText {
                start_column: range.start.column,
            },
            cursor_after,
        })
    }
}
