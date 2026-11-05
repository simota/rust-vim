//! テキストの所有と変更通知。ropeyの型はこのcrateの外に公開しない。
mod positions;

use ropey::Rope;
use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pos {
    pub line: usize,
    pub byte: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub range: Range<usize>,
    pub text: Box<str>,
}

/// 各編集の範囲は、それ以前の編集を適用した後のバイト座標。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transaction {
    pub edits: Vec<Edit>,
    pub cursor_before: Pos,
    pub cursor_after: Pos,
}

#[derive(Clone, Debug)]
pub struct ChangeNotice {
    pub version_before: u64,
    pub version_after: u64,
    pub edits: Vec<Edit>,
    pub inverse: Vec<Edit>,
    pub cursor_before: Pos,
    pub cursor_after: Pos,
}

#[derive(Clone)]
pub struct Snapshot {
    rope: Rope,
    version: u64,
}

impl Snapshot {
    pub fn text(&self) -> String {
        self.rope.to_string()
    }
    pub fn version(&self) -> u64 {
        self.version
    }
    pub fn len_bytes(&self) -> usize {
        self.rope.len_bytes()
    }
    pub fn line_count(&self) -> usize {
        self.rope.len_lines()
    }
    pub fn line(&self, index: usize) -> Option<String> {
        self.rope.get_line(index).map(|line| line.to_string())
    }
}

#[derive(Default)]
pub struct Buffer {
    rope: Rope,
    version: u64,
}

impl Buffer {
    pub fn new(text: String) -> Self {
        Self {
            rope: Rope::from_str(&text),
            version: 0,
        }
    }
    pub fn text(&self) -> String {
        self.rope.to_string()
    }
    pub fn version(&self) -> u64 {
        self.version
    }
    pub fn len_bytes(&self) -> usize {
        self.rope.len_bytes()
    }
    pub fn line_count(&self) -> usize {
        self.rope.len_lines()
    }
    pub fn line(&self, index: usize) -> Option<String> {
        self.rope.get_line(index).map(|line| line.to_string())
    }
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            rope: self.rope.clone(),
            version: self.version,
        }
    }

    /// 不正なUTF-8境界や範囲は内部の呼び出し側のバグとしてpanicする。
    /// 検証途中で失敗してもバッファの内容とversionは変更しない。
    pub fn apply(&mut self, tx: Transaction) -> ChangeNotice {
        let version_after = self
            .version
            .checked_add(1)
            .expect("buffer version overflow");
        let mut rope = self.rope.clone();
        let mut inverse = Vec::with_capacity(tx.edits.len());
        for edit in &tx.edits {
            assert!(
                edit.range.start <= edit.range.end && edit.range.end <= rope.len_bytes(),
                "edit range out of bounds"
            );
            let start = rope.byte_to_char(edit.range.start);
            let end = rope.byte_to_char(edit.range.end);
            assert_eq!(
                rope.char_to_byte(start),
                edit.range.start,
                "start inside UTF-8 character"
            );
            assert_eq!(
                rope.char_to_byte(end),
                edit.range.end,
                "end inside UTF-8 character"
            );
            let old = rope.slice(start..end).to_string();
            inverse.push(Edit {
                range: edit.range.start..edit.range.start + edit.text.len(),
                text: old.into_boxed_str(),
            });
            rope.remove(start..end);
            rope.insert(start, &edit.text);
        }
        inverse.reverse();
        let notice = ChangeNotice {
            version_before: self.version,
            version_after,
            edits: tx.edits,
            inverse,
            cursor_before: tx.cursor_before,
            cursor_after: tx.cursor_after,
        };
        self.rope = rope;
        self.version = version_after;
        notice
    }
}
