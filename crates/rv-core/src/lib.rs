//! テキストの所有と変更通知。ropeyの型はこのcrateの外に公開しない。
mod apply;
pub use apply::{LineDeletion, LineReplacement, LineTextRow, Unrecorded};
mod character;
mod composing;
pub use character::word_class;
pub use composing::is_composing;
mod keyword;
pub use keyword::{KeywordError, KeywordSet};
mod byte_text;
mod edit_coordinates;
mod lsp;
pub use byte_text::ByteText;
pub use edit_coordinates::EditCoordinates;
pub use lsp::{
    DiagnosticSeverity, LspCodeAction, LspCompletionItem, LspDiagnostic, LspDocument,
    LspDocumentEdits, LspEditFollowup, LspEncodedEdit, LspLocation, LspMessage, LspPoint,
    LspRequest, LspSymbol, LspSymbolQuery, LspTextEdit, LspWorkspaceEdit, decode_lsp_column,
    file_path_from_uri, file_uri,
};
mod file;
mod global_lines;
mod highlights;
pub use highlights::{HighlightKind, HighlightSpan, Highlights};
mod line;
mod line_deletions;
mod line_edits;
mod line_reader;
pub use line_edits::JournalNotices;
pub use line_reader::LineReader;
mod native_codepoint;
mod native_edit;
pub use native_codepoint::NativeCodepoint;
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
    /// 自動折り返しは空白の範囲を改行と継続行の接頭辞へ置き換える。
    InsertWrap,
    Linewise {
        at: usize,
        deleted: usize,
        inserted: usize,
    },
    /// 外部filter。マークを保持する設定では、対応する出力行の行・列を保つ。
    Filter {
        at: usize,
        deleted: usize,
        inserted: usize,
        keep_marks: bool,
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

/// A position in buffer storage: a 0-based line and a 0-based byte offset
/// from the start of that line in the stored UTF-8 text.
///
/// The offset counts storage bytes, not file bytes: a raw byte kept from an
/// undecodable input occupies 2 storage bytes. Convert with
/// [`Buffer::native_byte_column`] and [`NativePos`] for original-byte columns.
/// Marks may hold offsets inside a character or past the end of the line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pos {
    pub line: usize,
    pub byte: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ViewPosition {
    pub cursor: NativePos,
    pub topline: usize,
    pub topline_removed: bool,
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
    /// Core内部だけが生成する、履歴記録を伴わない物理変更。
    Unrecorded(Unrecorded),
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
    /// Merge `later` into an accumulated region, starting one if none exists.
    pub fn merge_into(region: &mut Option<Self>, later: Self) {
        match region {
            Some(region) => region.merge(later),
            None => *region = Some(later),
        }
    }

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

    /// Map the old lines `first..=last` to the new coordinates when none of
    /// them was edited. Returns `None` when the span touches the edited region.
    pub fn map_unchanged(&self, first: usize, last: usize) -> Option<(usize, usize)> {
        let old_end = self.end.checked_add_signed(-self.line_delta)?;
        if last < self.first {
            Some((first, last))
        } else if first >= old_end && old_end >= self.first {
            Some((
                first.checked_add_signed(self.line_delta)?,
                last.checked_add_signed(self.line_delta)?,
            ))
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeNotice {
    pub version_before: u64,
    pub version_after: u64,
    pub edits: Vec<Edit>,
    pub inverse: Vec<Edit>,
    pub cursor_before: Pos,
    pub cursor_after: Pos,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalNotice {
    /// The state before the first edit in this batch.
    pub baseline: Option<Snapshot>,
    pub notice: ChangeNotice,
    pub empty: bool,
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
    pub fn raw_offsets(&self) -> impl ExactSizeIterator<Item = usize> + '_ {
        self.raw.iter().copied()
    }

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
    /// Text in the storage byte `range`, or `None` when the range is out of
    /// bounds or splits a character.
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
    /// The whole text with its raw-byte positions.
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
    /// Line `index` (0-based) as decoded text, including its trailing LF when
    /// one follows. `None` past the last line.
    pub fn line(&self, index: usize) -> Option<String> {
        self.rope.get_line(index).map(|line| line.to_string())
    }

    /// UTF-8 byte range of a line's content without its terminating LF.
    pub fn line_byte_range(&self, index: usize) -> Option<Range<usize>> {
        let count = self.line_count();
        if index >= count {
            return None;
        }
        let start = self.rope.line_to_byte(index);
        let end = if index + 1 == count {
            self.len_bytes()
        } else {
            self.rope.line_to_byte(index + 1) - 1
        };
        Some(start..end)
    }
}

pub struct Buffer {
    global_lines: global_lines::GlobalLines,
    line_views: std::sync::OnceLock<BTreeMap<usize, line::BoundaryLine>>,
    visual_linewise: bool,
    raw: Arc<BTreeSet<usize>>,
    c1_controls: Arc<BTreeSet<usize>>,
    empty: bool,
    undo: undo::UndoTree,
    last_change: Option<(Snapshot, Pos)>,
    line_changes: Option<LineChanges>,
    structural_changes: Option<Vec<LineChanges>>,
    anchor: AnchorState,
    marks: BTreeMap<char, Pos>,
    jump_positions: Vec<NativePos>,
    view_positions: Vec<ViewPosition>,
    journal_notices: Option<JournalNotices>,
    rope: Rope,
    version: u64,
}

/// Line edits recorded for one consumer that carries positions across versions.
///
/// `instance` identifies the `Buffer` value that produced the edits. A replaced
/// buffer has a different instance even when its version number repeats, so a
/// consumer can tell continued history from unrelated text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnchorChanges {
    pub instance: u64,
    pub from: u64,
    pub to: u64,
    /// Edited region in `to` coordinates, `None` when no line was edited.
    pub lines: Option<LineChanges>,
    /// The text was released or replaced without line-level history.
    pub reset: bool,
}

#[derive(Clone, Copy, Debug)]
struct AnchorState {
    instance: u64,
    from: u64,
    lines: Option<LineChanges>,
    reset: bool,
}

impl AnchorState {
    fn new(version: u64) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        Self {
            instance: NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            from: version,
            lines: None,
            reset: false,
        }
    }

    fn record(&mut self, later: LineChanges) {
        LineChanges::merge_into(&mut self.lines, later);
    }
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
    /// Text in the storage byte `range`. Unlike [`Snapshot::byte_text`], which
    /// returns the whole text, this takes a range; it panics where
    /// [`Snapshot::text_range`] returns `None`.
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
    /// Native (original-byte) column of a storage position. Total: a line past
    /// the end or a column past EOL is converted as far as the text allows and
    /// otherwise returned unchanged.
    pub fn native_byte_column(&self, pos: Pos) -> usize {
        native_column(&self.rope, &self.raw, pos)
    }
    pub fn is_empty_buffer(&self) -> bool {
        self.empty
    }
    /// 前回取り出した後の行編集領域を返す。本文・Snapshot・undo履歴は変えない。
    pub fn take_line_changes(&mut self) -> Option<LineChanges> {
        self.line_changes.take()
    }
    /// Collect ordered line-count changes during an edit, independently of the
    /// merged region used by the screen cache.
    pub fn with_structural_changes<T>(
        &mut self,
        edit: impl FnOnce(&mut Self) -> T,
    ) -> (T, Vec<LineChanges>) {
        let previous = self.structural_changes.replace(Vec::new());
        let result = edit(self);
        let changes = std::mem::replace(&mut self.structural_changes, previous).unwrap_or_default();
        if let Some(outer) = &mut self.structural_changes {
            outer.extend_from_slice(&changes);
        }
        (result, changes)
    }

    /// Return line edits since the previous call without affecting `take_line_changes`.
    pub fn take_anchor_changes(&mut self) -> AnchorChanges {
        let changes = AnchorChanges {
            instance: self.anchor.instance,
            from: self.anchor.from,
            to: self.version,
            lines: self.anchor.lines.take(),
            reset: std::mem::take(&mut self.anchor.reset),
        };
        self.anchor.from = self.version;
        changes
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
    /// Enable capture of editing transactions for a document journal.
    pub fn set_journal_recording(&mut self, enabled: bool) {
        if enabled {
            self.journal_notices
                .get_or_insert_with(JournalNotices::default);
        } else {
            self.journal_notices = None;
        }
    }

    /// Drain edits in application order without disabling subsequent capture.
    pub fn take_journal_notices(&mut self) -> Vec<JournalNotice> {
        self.take_journal_batch().to_vec()
    }

    /// [`Buffer::take_journal_notices`], with a line batch's notices still
    /// to be built.
    pub fn take_journal_batch(&mut self) -> JournalNotices {
        self.journal_notices
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }

    /// Window所有の前位置も、名前付きマークと同じ編集規則で追従させる。
    pub fn with_tracked_positions<T>(
        &mut self,
        jumps: &mut Vec<NativePos>,
        views: &mut Vec<ViewPosition>,
        edit: impl FnOnce(&mut Self) -> T,
    ) -> T {
        std::mem::swap(&mut self.jump_positions, jumps);
        std::mem::swap(&mut self.view_positions, views);
        let result = edit(self);
        std::mem::swap(&mut self.view_positions, views);
        std::mem::swap(&mut self.jump_positions, jumps);
        result
    }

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
    /// Forgets mark `name`; returns whether it was set.
    pub fn remove_mark(&mut self, name: char) -> bool {
        self.marks.remove(&name).is_some()
    }
    pub fn set_visual_marks(&mut self, anchor: Pos, cursor: Pos, linewise: bool) {
        assert!(self.native_position(anchor).is_some() && self.native_position(cursor).is_some());
        self.visual_linewise = linewise;
        self.marks.insert('<', anchor);
        self.marks.insert('>', cursor);
    }
    /// The last Visual area as stored: anchor, cursor end, and whether it was linewise.
    pub fn visual_area(&self) -> Option<(Pos, Pos, bool)> {
        Some((
            *self.marks.get(&'<')?,
            *self.marks.get(&'>')?,
            self.visual_linewise,
        ))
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
            global_lines: Default::default(),
            line_views: std::sync::OnceLock::new(),
            visual_linewise: false,
            c1_controls: Arc::new(text.c1_controls()),
            raw: Arc::new(text.raw),
            empty,
            undo: undo::UndoTree::default(),
            last_change: None,
            line_changes: None,
            structural_changes: None,
            anchor: AnchorState::new(0),
            marks: BTreeMap::new(),
            jump_positions: Vec::new(),
            view_positions: Vec::new(),
            journal_notices: None,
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
    /// Line `index` (0-based) as decoded text, including its trailing LF when
    /// one follows. `None` past the last line.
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
}

/// Storage byte range of `line`, including its trailing LF when one exists.
fn line_span_with_newline(rope: &Rope, line: usize) -> Range<usize> {
    let start = rope.line_to_byte(line);
    let end = if line + 1 < rope.len_lines() {
        rope.line_to_byte(line + 1)
    } else {
        rope.len_bytes()
    };
    start..end
}

// Marks retain byte columns even when edits leave them inside a UTF-8 character or past EOL.
fn native_column(rope: &Rope, raw: &BTreeSet<usize>, pos: Pos) -> usize {
    if raw.is_empty() || pos.line >= rope.len_lines() {
        return pos.byte;
    }
    let Range { start, end } = line_span_with_newline(rope, pos.line);
    let limit = start.saturating_add(pos.byte).min(end);
    pos.byte - raw.range(start..limit).count()
}
fn internal_column(rope: &Rope, raw: &BTreeSet<usize>, line: usize, column: usize) -> usize {
    if raw.is_empty() || line >= rope.len_lines() {
        return column;
    }
    let Range { start, end } = line_span_with_newline(rope, line);
    let mut extra = 0;
    for &at in raw.range(start..end) {
        if at - start - extra >= column {
            break;
        }
        extra += 1;
    }
    column + extra
}
