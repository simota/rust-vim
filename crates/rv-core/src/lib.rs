//! テキストの所有と変更通知。ropeyの型はこのcrateの外に公開しない。
mod character;
mod composing;
pub use character::word_class;
pub use composing::is_composing;
mod keyword;
pub use keyword::{KeywordError, KeywordSet};
mod byte_text;
pub use byte_text::ByteText;
mod file;
mod global_lines;
mod line;
mod native_edit;
mod positions;
pub use native_edit::{NativePos, PreparedNativeEdit};
mod undo;
pub use file::{
    Encoding, EncodingPrefix, FileFormat, FileMeta, FileOptions, IoError, Loaded, RecoveryInfo,
    SavedMeta, WriteConversion, WriteOptions, WriteReport,
};
pub use line::{Graphemes, Line};
pub use undo::{HistoryChange, HistoryTarget, PreparedLineUndo, UndoBranch, UndoHeader};

use ropey::Rope;
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
    sync::Arc,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkPolicy {
    #[default]
    Text,
    /// Native byte編集の元の開始列。合法化で広げた範囲へmarkを丸めない。
    NativeText {
        start_column: usize,
    },
    Linewise {
        at: usize,
        deleted: usize,
        inserted: usize,
    },
    /// 外部filter。対応する出力行があるmarkは元の行・列を保持する。
    Filter {
        at: usize,
        deleted: usize,
        inserted: usize,
    },
    Move {
        first: usize,
        end: usize,
        destination: usize,
    },
    /// 移動先への複写とmark追従だけを完了し、元行の削除前で止まった移動。
    MoveInsert {
        first: usize,
        end: usize,
        destination: usize,
    },
    /// 行内置換。改行は元行の前へ挿入し、最後に元行を置換したundo範囲を保つ。
    Substitute,
    /// 複数行置換。挿入、元の先頭行の置換、後続行削除の順で履歴を残す。
    SubstituteSpan,
    /// 確認付き置換で元行を残したまま、その前へ完成したprefix行を挿入する。
    SubstituteInsert {
        at: usize,
        inserted: usize,
    },
    Join,
    Reload {
        empty: bool,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pos {
    pub line: usize,
    pub byte: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub range: Range<usize>,
    pub text: ByteText,
}

/// マークの追従とは独立した、undo用の行保存範囲。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UndoSave {
    #[default]
    Save,
    Continue,
    /// 再読込後を新しい履歴の起点にし、変更番号は引き継ぐ。
    Reset,
}

/// 各編集の範囲は、それ以前の編集を適用した後のバイト座標。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transaction {
    pub edits: Vec<Edit>,
    pub mark_policy: MarkPolicy,
    pub undo_save: UndoSave,
    pub cursor_before: Pos,
    pub cursor_after: Pos,
}

/// 未消費の行編集領域。first/endは現在の0始まり行座標で、削除境界では等しくなり得る。
/// line_deltaは行編集entryの追加/削除差で、空bufferの予約行とは分ける。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineChanges {
    pub first: usize,
    pub end: usize,
    pub line_delta: isize,
}
impl LineChanges {
    /// 後続編集の座標系へ既存の下端を移し、再計算する領域をまとめる。
    pub fn merge(&mut self, later: Self) {
        self.first = self.first.min(later.first);
        if later.first < self.end {
            self.end = self
                .end
                .saturating_add_signed(later.line_delta)
                .max(later.first);
        }
        self.end = self.end.max(later.end);
        self.line_delta += later.line_delta;
    }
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    raw: Arc<BTreeSet<usize>>,
    c1_controls: Arc<BTreeSet<usize>>,
    empty: bool,
    rope: Rope,
    version: u64,
}

impl Snapshot {
    pub fn next_line_start(&self, byte: usize) -> Option<usize> {
        if byte > self.len_bytes() {
            return None;
        }
        let next = self.rope.byte_to_line(byte) + 1;
        self.rope
            .get_line(next)
            .map(|_| self.rope.line_to_byte(next))
    }
    pub fn has_raw_bytes(&self) -> bool {
        !self.raw.is_empty()
    }
    /// 完全な原UTF8列の文字値と格納byte長。非スカラーも値を保つ。
    pub fn raw_utf8_at(&self, byte: usize) -> Option<(u32, usize)> {
        byte_text::raw_utf8_at(byte, |at| self.raw_byte_at(at))
    }
    pub fn raw_byte_at(&self, byte: usize) -> Option<u8> {
        self.raw
            .contains(&byte)
            .then(|| self.rope.char(self.rope.byte_to_char(byte)) as u8)
    }
    /// 原byteとして保持された非正規ASCIIと、その格納位置を対応させる。
    pub fn overlong_ascii_at(&self, byte: usize) -> Option<u8> {
        if !self.raw.contains(&byte) || !self.raw.contains(&(byte + 2)) {
            return None;
        }
        let character = self.rope.byte_to_char(byte);
        let first = self.rope.char(character) as u32;
        let second = self.rope.char(character + 1) as u32;
        (matches!(first, 0xc0 | 0xc1) && (0x80..=0xbf).contains(&second))
            .then_some((((first & 1) << 6) | (second & 63)) as u8)
    }
    /// 行範囲だけを保存するための不変ビュー。末尾LFはFileOptionsで管理する。
    pub fn select_lines(&self, lines: Range<usize>) -> Option<Self> {
        if lines.start >= lines.end || lines.end > self.line_count() {
            return None;
        }
        if lines.start == 0 && lines.end == self.line_count() {
            return Some(self.clone());
        }
        let start = self.rope.line_to_byte(lines.start);
        let end = if lines.end == self.line_count() {
            self.rope.len_bytes()
        } else {
            self.rope.line_to_byte(lines.end) - 1
        };
        Some(Self {
            rope: Rope::from(self.rope.byte_slice(start..end)),
            raw: Arc::new(
                self.raw
                    .range(start..end)
                    .map(|byte| byte - start)
                    .collect(),
            ),
            c1_controls: Arc::new(
                self.c1_controls
                    .range(start..end)
                    .map(|byte| byte - start)
                    .collect(),
            ),
            empty: false,
            version: self.version,
        })
    }
    /// ロープ型を公開せず、UTF-8境界を保つチャンクと先頭バイト位置を返す。
    pub fn chunk_at_byte(&self, byte: usize) -> Option<(&str, usize)> {
        if byte > self.len_bytes() {
            return None;
        }
        let (chunk, start, _, _) = self.rope.chunk_at_byte(byte);
        Some((chunk, start))
    }
    pub fn text_range(&self, range: Range<usize>) -> Option<ByteText> {
        let text = self.rope.get_byte_slice(range.clone())?;
        Some(ByteText {
            utf8: text.to_string(),
            raw: self
                .raw
                .range(range.clone())
                .map(|at| at - range.start)
                .collect(),
        })
    }
    pub fn byte_text(&self) -> ByteText {
        ByteText {
            utf8: self.text(),
            raw: (*self.raw).clone(),
        }
    }
    pub fn is_empty_buffer(&self) -> bool {
        self.empty
    }
    /// 内容の比較ではなく、同じ不変テキストを共有するかをO(1)で判定する。
    pub fn shares_text(&self, other: &Self) -> bool {
        self.rope.is_instance(&other.rope)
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
}

pub struct Buffer {
    global_lines: BTreeSet<usize>,
    line_views: std::sync::OnceLock<BTreeMap<usize, line::BoundaryLine>>,
    visual_linewise: bool,
    raw: Arc<BTreeSet<usize>>,
    c1_controls: Arc<BTreeSet<usize>>,
    empty: bool,
    undo: undo::UndoTree,
    last_change: Option<(Snapshot, Pos)>,
    line_changes: Option<LineChanges>,
    marks: BTreeMap<char, Pos>,
    rope: Rope,
    version: u64,
}

impl Default for Buffer {
    fn default() -> Self {
        Self::new(String::new())
    }
}

impl Buffer {
    /// 本文と原バイトを共有し、独立した履歴と版0を持つバッファを作る。
    pub fn from_snapshot(snapshot: Snapshot) -> Self {
        Self {
            rope: snapshot.rope,
            raw: snapshot.raw,
            c1_controls: snapshot.c1_controls,
            empty: snapshot.empty,
            ..Self::default()
        }
    }
    pub fn byte_text(&self, range: Range<usize>) -> ByteText {
        ByteText {
            utf8: self.rope.byte_slice(range.clone()).to_string(),
            raw: self
                .raw
                .range(range.clone())
                .map(|at| at - range.start)
                .collect(),
        }
    }
    pub fn native_byte_column(&self, pos: Pos) -> Option<usize> {
        native_column(&self.rope, &self.raw, pos)
    }
    pub fn is_empty_buffer(&self) -> bool {
        self.empty
    }
    /// 前回取り出した後の行編集領域を返す。本文・Snapshot・undo履歴は変えない。
    pub fn take_line_changes(&mut self) -> Option<LineChanges> {
        self.line_changes.take()
    }
    /// 直前の版とつながる場合だけ、書記素の結合も考慮した再計算位置を返す。
    pub fn changed_from(&self, before: &Snapshot) -> Option<Pos> {
        self.last_change
            .as_ref()
            .filter(|(snapshot, _)| {
                snapshot.version() == before.version() && snapshot.shares_text(before)
            })
            .map(|(_, from)| *from)
    }
    /// Window所有の前位置も、名前付きマークと同じ編集規則で追従させる。
    pub fn with_context_marks<T>(
        &mut self,
        marks: &mut [Option<Pos>; 2],
        edit: impl FnOnce(&mut Self) -> T,
    ) -> T {
        for (name, pos) in ['\'', '\0'].into_iter().zip(*marks) {
            if let Some(pos) = pos {
                self.marks.insert(name, pos);
            }
        }
        let result = edit(self);
        *marks = [self.marks.remove(&'\''), self.marks.remove(&'\0')];
        result
    }
    pub fn set_mark(&mut self, name: char, pos: Pos) {
        assert!(self.native_position(pos).is_some(), "mark outside buffer");
        self.marks.insert(name, pos);
    }
    pub fn set_visual_marks(&mut self, anchor: Pos, cursor: Pos, linewise: bool) {
        assert!(self.native_position(anchor).is_some() && self.native_position(cursor).is_some());
        self.visual_linewise = linewise;
        self.marks.insert('<', anchor);
        self.marks.insert('>', cursor);
    }
    pub fn set_change_mark(&mut self, pos: Pos) {
        self.marks.insert('.', pos);
    }
    pub fn clear_operation_marks(&mut self) {
        self.marks.remove(&'[');
        self.marks.remove(&']');
    }
    pub fn set_operation_marks(&mut self, start: Pos, end: impl Into<Option<Pos>>) {
        self.marks.insert('[', start);
        if let Some(end) = end.into() {
            self.marks.insert(']', end);
        } else {
            self.marks.remove(&']');
        }
    }
    pub fn set_native_operation_marks(&mut self, mut start: Pos, mut end: Pos) {
        start.byte = internal_column(&self.rope, &self.raw, start.line, start.byte);
        end.byte = internal_column(&self.rope, &self.raw, end.line, end.byte);
        self.set_operation_marks(start, end);
    }
    pub fn set_linewise_operation_marks(&mut self, first: usize, last: usize) {
        let byte = internal_column(&self.rope, &self.raw, last, i32::MAX as usize - 1);
        self.set_operation_marks(
            Pos {
                line: first,
                byte: 0,
            },
            Pos { line: last, byte },
        );
    }
    pub fn mark(&self, name: char) -> Option<Pos> {
        let mut pos = if matches!(name, '<' | '>') {
            let first = self.marks.get(&'<').copied();
            let last = self.marks.get(&'>').copied();
            match (first, last) {
                (Some(first), Some(last)) => {
                    let ordered = (first.line, first.byte) < (last.line, last.byte);
                    if (name == '<') == ordered {
                        first
                    } else {
                        last
                    }
                }
                (first, last) => first.or(last)?,
            }
        } else {
            self.marks.get(&name).copied()?
        };
        if self.visual_linewise && matches!(name, '<' | '>') {
            pos.byte = if name == '<' {
                0
            } else {
                internal_column(&self.rope, &self.raw, pos.line, i32::MAX as usize - 1)
            };
        }
        Some(pos)
    }
    pub fn new(text: String) -> Self {
        let empty = text.is_empty();
        Self::with_empty_buffer(text, empty)
    }
    /// 0バイトの空バッファと、内容が空の既存行を区別して初期化する。
    pub fn with_empty_buffer(text: impl Into<ByteText>, empty: bool) -> Self {
        let text = text.into();
        assert!(!empty || text.is_empty(), "empty buffer contains text");
        Self {
            global_lines: BTreeSet::new(),
            line_views: std::sync::OnceLock::new(),
            visual_linewise: false,
            c1_controls: Arc::new(text.c1_controls()),
            raw: Arc::new(text.raw),
            empty,
            undo: undo::UndoTree::default(),
            last_change: None,
            line_changes: None,
            marks: BTreeMap::new(),
            rope: Rope::from_str(&text.utf8),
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
            raw: Arc::clone(&self.raw),
            c1_controls: Arc::clone(&self.c1_controls),
            empty: self.empty,
            rope: self.rope.clone(),
            version: self.version,
        }
    }

    /// 不正なUTF-8境界や範囲は内部の呼び出し側のバグとしてpanicする。
    /// 検証途中で失敗してもバッファの内容とversionは変更しない。
    pub fn apply(&mut self, tx: Transaction) -> ChangeNotice {
        let undo_save = tx.undo_save;
        let marks = self.marks.clone();
        let before_empty = self.empty;
        let cursor_native = NativePos {
            line: tx.cursor_before.line,
            column: self
                .native_byte_column(tx.cursor_before)
                .expect("undo cursor"),
        };
        let (notice, lines) = self.apply_raw(tx);
        self.undo.record(
            &notice,
            marks,
            lines,
            (before_empty, self.empty, cursor_native),
            self.visual_linewise,
            undo_save,
        );
        notice
    }
    fn apply_raw(&mut self, tx: Transaction) -> (ChangeNotice, Vec<undo::LineChange>) {
        if let MarkPolicy::Reload { empty } = tx.mark_policy {
            assert_eq!(tx.edits.len(), 1, "reload needs one complete replacement");
            let edit = &tx.edits[0];
            assert_eq!(
                edit.range,
                0..self.len_bytes(),
                "reload must replace the whole buffer"
            );
            assert!(
                !empty || edit.text.is_empty(),
                "nonempty reload marked empty"
            );
        }
        let mut lines = Vec::new();
        let version_after = self
            .version
            .checked_add(1)
            .expect("buffer version overflow");
        let mut rope = self.rope.clone();
        let mut raw = (*self.raw).clone();
        let mut c1_controls = (*self.c1_controls).clone();
        let mut marks = self.marks.clone();
        for pos in marks.values_mut() {
            pos.byte = self.native_byte_column(*pos).expect("mark line");
        }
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
            let first = rope.byte_to_line(edit.range.start);
            let last = rope.byte_to_line(edit.range.end);
            let inserted = edit.text.as_str().bytes().filter(|&b| b == b'\n').count();
            if !matches!(
                tx.mark_policy,
                MarkPolicy::Linewise { .. }
                    | MarkPolicy::Filter { .. }
                    | MarkPolicy::Move { .. }
                    | MarkPolicy::MoveInsert { .. }
                    | MarkPolicy::Substitute
                    | MarkPolicy::SubstituteSpan
                    | MarkPolicy::SubstituteInsert { .. }
            ) {
                lines.push(undo::LineChange {
                    at: first,
                    before: last - first + 1,
                    after: inserted + 1,
                });
            }
            let start_column = if let MarkPolicy::NativeText { start_column } = tx.mark_policy {
                start_column
            } else {
                native_column(
                    &rope,
                    &raw,
                    Pos {
                        line: first,
                        byte: edit.range.start - rope.line_to_byte(first),
                    },
                )
                .unwrap()
            };
            let end_column = native_column(
                &rope,
                &raw,
                Pos {
                    line: last,
                    byte: edit.range.end - rope.line_to_byte(last),
                },
            )
            .unwrap();
            if tx.mark_policy == MarkPolicy::Join {
                assert_eq!(last, first + 1, "join must span adjacent lines");
                assert_eq!(inserted, 0, "join cannot insert a newline");
                assert_eq!(
                    edit.range.start + 1,
                    rope.line_to_byte(last),
                    "join must begin at the newline"
                );
            }
            marks.retain(|name, pos| {
                if *name == '"' && *pos == Pos::default() {
                    return true;
                }
                match tx.mark_policy {
                    MarkPolicy::SubstituteSpan => {
                        if pos.line > first && pos.line <= last {
                            if matches!(name, '<' | '>')
                                || name.is_ascii_uppercase()
                                || name.is_ascii_digit()
                            {
                                pos.line = first + inserted + 1;
                            } else {
                                return false;
                            }
                        } else if pos.line > last {
                            pos.line = pos.line - (last - first) + inserted;
                        }
                    }
                    MarkPolicy::Text | MarkPolicy::NativeText { .. } | MarkPolicy::Substitute => {
                        if first == last && last + 1 == rope.len_lines() && pos.line > last {
                            return true;
                        }
                        if pos.line > last {
                            pos.line = pos.line - (last - first) + inserted;
                        } else if pos.line > first && pos.line < last {
                            if (matches!(name, '<' | '>')
                                || name.is_ascii_uppercase()
                                || name.is_ascii_digit())
                            {
                                pos.line = first;
                                pos.byte += start_column;
                            } else {
                                return false;
                            }
                        } else if pos.line == last && last > first {
                            pos.line = first;
                            pos.byte += start_column;
                        }
                    }
                    MarkPolicy::Join => {
                        if pos.line == last {
                            pos.line = first;
                            pos.byte = start_column
                                + (pos.byte + edit.text.len() - edit.text.raw.len())
                                    .saturating_sub(end_column);
                        } else if pos.line > last {
                            pos.line -= 1;
                        }
                    }
                    MarkPolicy::Linewise { .. }
                    | MarkPolicy::Filter { .. }
                    | MarkPolicy::SubstituteInsert { .. }
                    | MarkPolicy::Move { .. }
                    | MarkPolicy::MoveInsert { .. }
                    | MarkPolicy::Reload { .. } => {}
                }
                true
            });
            let old = rope.slice(start..end).to_string();
            inverse.push(Edit {
                range: edit.range.start..edit.range.start + edit.text.len(),
                text: ByteText {
                    utf8: old,
                    raw: raw
                        .range(edit.range.clone())
                        .map(|at| at - edit.range.start)
                        .collect(),
                },
            });
            raw = raw
                .into_iter()
                .filter_map(|at| {
                    if at < edit.range.start {
                        Some(at)
                    } else if at >= edit.range.end {
                        Some(at - edit.range.len() + edit.text.len())
                    } else {
                        None
                    }
                })
                .collect();
            c1_controls = c1_controls
                .into_iter()
                .filter_map(|at| {
                    if at < edit.range.start {
                        Some(at)
                    } else if at >= edit.range.end {
                        Some(at - edit.range.len() + edit.text.len())
                    } else {
                        None
                    }
                })
                .collect();
            c1_controls.extend(
                edit.text
                    .c1_controls()
                    .into_iter()
                    .map(|at| at + edit.range.start),
            );
            raw.extend(edit.text.raw.iter().map(|at| at + edit.range.start));
            rope.remove(start..end);
            rope.insert(start, edit.text.as_str());
        }
        if matches!(
            tx.mark_policy,
            MarkPolicy::Substitute | MarkPolicy::SubstituteSpan
        ) {
            assert_eq!(tx.edits.len(), 1, "substitute needs one edit");
            let edit = &tx.edits[0];
            let first = self.byte_to_pos(edit.range.start).expect("substitute row");
            if tx.mark_policy == MarkPolicy::Substitute {
                assert_eq!(first.byte, 0, "substitute starts at the row boundary");
            }
            let last = self.byte_to_pos(edit.range.end).expect("substitute end");
            if tx.mark_policy == MarkPolicy::Substitute {
                assert_eq!(first.line, last.line, "line substitute cannot span rows");
            }
            assert_eq!(
                edit.range.end,
                self.pos_to_byte(Pos {
                    line: last.line,
                    byte: 0
                })
                .expect("last row")
                    + self
                        .line_content(last.line)
                        .expect("substitute row")
                        .len_bytes(),
                "substitute ends at the original row boundary"
            );
            let inserted = edit.text.as_str().bytes().filter(|c| *c == b'\n').count();
            if inserted != 0 {
                lines.push(undo::LineChange {
                    at: first.line,
                    before: 0,
                    after: inserted,
                });
            }
            lines.push(undo::LineChange {
                at: first.line + inserted,
                before: 1,
                after: 1,
            });
            if last.line > first.line {
                lines.push(undo::LineChange {
                    at: first.line + inserted + 1,
                    before: last.line - first.line,
                    after: 0,
                });
            }
        }
        if let MarkPolicy::SubstituteInsert { at, inserted } = tx.mark_policy {
            assert!(at < self.line_count(), "substitute prefix outside buffer");
            assert_eq!(
                rope.len_lines(),
                self.line_count() + inserted,
                "substitute prefix line count"
            );
            lines.push(undo::LineChange {
                at,
                before: 0,
                after: inserted,
            });
            for pos in marks.values_mut() {
                if pos.line > at {
                    pos.line += inserted;
                }
            }
        }
        if let MarkPolicy::Linewise {
            at,
            deleted,
            inserted,
        }
        | MarkPolicy::Filter {
            at,
            deleted,
            inserted,
        } = tx.mark_policy
        {
            let filter = matches!(tx.mark_policy, MarkPolicy::Filter { .. });
            assert!(
                at <= self.line_count() && deleted <= self.line_count() - at,
                "line change outside buffer"
            );
            assert_eq!(
                rope.len_lines(),
                (self.line_count() - deleted + inserted).max(1),
                "line metadata does not match edits"
            );
            let after = if self.line_count() == deleted && inserted == 0 {
                1
            } else {
                inserted
            };
            if filter {
                lines.push(undo::LineChange {
                    at: at + deleted,
                    before: 0,
                    after: inserted,
                });
                lines.push(undo::LineChange {
                    at,
                    before: deleted,
                    after: usize::from(self.line_count() == deleted && inserted == 0),
                });
            } else {
                lines.push(if deleted == 0 && inserted == 0 && !tx.edits.is_empty() {
                    undo::LineChange {
                        at: at.saturating_sub(1),
                        before: 1,
                        after: 1,
                    }
                } else {
                    undo::LineChange {
                        at,
                        before: deleted,
                        after,
                    }
                });
            }
            marks.retain(|name, pos| {
                if *name == '"' && *pos == Pos::default() {
                    return true;
                }
                if deleted == 0 && at >= self.line_count() {
                    return true;
                }
                if pos.line >= at && pos.line < at + deleted {
                    if filter && pos.line < at + inserted {
                        return true;
                    }
                    if (matches!(name, '<' | '>')
                        || name.is_ascii_uppercase()
                        || name.is_ascii_digit())
                    {
                        pos.line = at;
                        return true;
                    }
                    return false;
                }
                if pos.line >= at + deleted {
                    pos.line = pos.line - deleted + inserted;
                }
                true
            });
        }
        if let MarkPolicy::Move {
            first,
            end,
            destination,
        }
        | MarkPolicy::MoveInsert {
            first,
            end,
            destination,
        } = tx.mark_policy
        {
            let insert_only = matches!(tx.mark_policy, MarkPolicy::MoveInsert { .. });
            assert!(
                first < end && end <= self.line_count() && destination <= self.line_count(),
                "move outside buffer"
            );
            assert!(
                destination < first || destination > end,
                "move must change line positions"
            );
            assert_eq!(
                rope.len_lines(),
                self.line_count() + usize::from(insert_only) * (end - first),
                "move changes line count"
            );
            let count = end - first;
            let target = if destination < first {
                destination
            } else {
                destination - count
            };
            for (name, pos) in &mut marks {
                if *name == '"' && *pos == Pos::default() {
                    continue;
                }
                pos.line = if (first..end).contains(&pos.line) {
                    target + pos.line - first
                } else if destination < first && (destination..first).contains(&pos.line) {
                    pos.line + count
                } else if destination > end && (end..destination).contains(&pos.line) {
                    pos.line - count
                } else {
                    pos.line
                };
            }
            lines.push(undo::LineChange {
                at: destination,
                before: 0,
                after: count,
            });
            if !insert_only {
                lines.push(undo::LineChange {
                    at: first + if destination < first { count } else { 0 },
                    before: count,
                    after: 0,
                });
            }
        }
        for pos in marks.values_mut() {
            pos.byte = internal_column(&rope, &raw, pos.line, pos.byte);
        }
        self.adjust_global_lines(tx.mark_policy, &lines);
        inverse.reverse();
        let last_change = tx
            .edits
            .iter()
            .map(|edit| edit.range.start)
            .min()
            .and_then(|byte| self.byte_to_pos(byte))
            .map(|mut from| {
                from.byte = self
                    .line_content(from.line)
                    .expect("changed line")
                    .previous_boundary(from.byte)
                    .unwrap_or(0);
                (self.snapshot(), from)
            });
        let empty = if let MarkPolicy::Reload { empty } = tx.mark_policy {
            empty
        } else if matches!(tx.mark_policy, MarkPolicy::Linewise { at: 0, deleted, inserted: 0 } | MarkPolicy::Filter { at: 0, deleted, inserted: 0 } if deleted == self.line_count())
            && rope.len_bytes() == 0
        {
            true
        } else if tx.edits.is_empty() {
            self.empty
        } else {
            false
        };
        let notice = ChangeNotice {
            version_before: self.version,
            version_after,
            edits: tx.edits,
            inverse,
            cursor_before: tx.cursor_before,
            cursor_after: tx.cursor_after,
        };
        for change in &lines {
            let later = LineChanges {
                first: change.at,
                end: change.at + change.after,
                line_delta: change.after as isize - change.before as isize,
            };
            if let Some(region) = self.line_changes.as_mut() {
                region.merge(later);
            } else {
                self.line_changes = Some(later);
            }
        }
        self.last_change = last_change;
        self.marks = marks;
        self.empty = empty;
        self.rope = rope;
        self.raw = Arc::new(raw);
        self.c1_controls = Arc::new(c1_controls);
        self.line_views.take();
        self.version = version_after;
        (notice, lines)
    }
}

// Marks retain byte columns even when edits leave them inside a UTF-8 character or past EOL.
fn native_column(rope: &Rope, raw: &BTreeSet<usize>, pos: Pos) -> Option<usize> {
    if pos.line >= rope.len_lines() {
        return Some(pos.byte);
    }
    if raw.is_empty() {
        return Some(pos.byte);
    }
    let start = rope.line_to_byte(pos.line);
    let end = if pos.line + 1 < rope.len_lines() {
        rope.line_to_byte(pos.line + 1)
    } else {
        rope.len_bytes()
    };
    let limit = start.saturating_add(pos.byte).min(end);
    Some(pos.byte - raw.range(start..limit).count())
}
fn internal_column(rope: &Rope, raw: &BTreeSet<usize>, line: usize, column: usize) -> usize {
    if raw.is_empty() || line >= rope.len_lines() {
        return column;
    }
    let start = rope.line_to_byte(line);
    let end = if line + 1 < rope.len_lines() {
        rope.line_to_byte(line + 1)
    } else {
        rope.len_bytes()
    };
    let mut extra = 0;
    for &at in raw.range(start..end) {
        if at - start - extra >= column {
            break;
        }
        extra += 1;
    }
    column + extra
}
