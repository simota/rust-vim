use crate::line_deletions::Deferred;
use crate::line_edits::BatchNotice;
use crate::{Buffer, ChangeNotice, Edit, JournalNotices, MarkPolicy, Pos, Transaction};
use std::collections::{BTreeMap, VecDeque};

mod prepared_lines;
pub use prepared_lines::PreparedLineUndo;

// LinuxのNative longと同じwrapを、巨大な履歴引数の距離にも適用する。
fn history_distance(value: isize, target: isize) -> isize {
    if value > target {
        value.wrapping_sub(target)
    } else {
        target.wrapping_sub(value)
    }
}

#[derive(Clone, Debug)]
pub struct HistoryChange {
    notice: HistoryNotice,
    pub backwards: bool,
    pub saved_cursor: Pos,
    pub cursor_before_start: bool,
    pub cursor_line: usize,
    pub lines_before: usize,
    pub lines_after: usize,
}

/// The change a history step made: built, or a line batch's undo entry
/// whose edits are built only when read.
#[derive(Clone, Debug)]
enum HistoryNotice {
    Built(ChangeNotice),
    Batch(BatchNotice),
}

impl HistoryChange {
    /// The edits and versions of the step, as one [`Buffer::apply`] notice.
    pub fn notice(&self) -> ChangeNotice {
        match &self.notice {
            HistoryNotice::Built(notice) => notice.clone(),
            HistoryNotice::Batch(notice) => notice.build(),
        }
    }
}

/// 適用位置に隣接する実headerの中立な識別情報。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UndoHeader {
    pub sequence: usize,
    pub timestamp: isize,
}

/// undolistに載せるleafの中立な履歴情報。書式とlocal time変換は呼出側で扱う。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UndoBranch {
    pub sequence: usize,
    pub changes: usize,
    pub timestamp: isize,
    pub save_number: usize,
}

/// 履歴移動先と、その直後にredoする枝の予約。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HistoryTarget {
    pub sequence: usize,
    resume_before: Option<usize>,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct LineChange {
    pub at: usize,
    pub before: usize,
    pub after: usize,
}

#[derive(Clone, Debug, Default)]
struct Node {
    parent: usize,
    selected: Option<usize>,
    children: Vec<usize>,
    forward: Vec<Edit>,
    inverse: VecDeque<Edit>,
    /// Edits after `forward`, whose inverses come before `inverse`, still to
    /// be built. Recording into the node or replaying it builds them first.
    deferred: Option<Deferred>,
    lines: Vec<LineChange>,
    saved_marks: BTreeMap<char, Pos>,
    saved_visual_linewise: Option<bool>,
    cursor_before: Pos,
    native_cursor_before: crate::NativePos,
    cursor_before_start: bool,
    cursor_after: Pos,
    state_version: u64,
    unreported_state: Option<u64>,
    force_modified: bool,
    manual_modified: Option<(u64, u64)>,
    save_number: usize,
    timestamp: isize,
    empty_before: bool,
    empty_after: bool,
}

/// What `UndoTree::record` reads from a notice besides its edits.
#[derive(Clone, Copy)]
pub(super) struct Record {
    pub version_before: u64,
    pub version_after: u64,
    pub cursor_before: Pos,
    pub cursor_after: Pos,
}

#[derive(Clone, Debug)]
pub(super) struct UndoTree {
    nodes: Vec<Node>,
    current: usize,
    base: usize,
    root_sequence: usize,
    open: bool,
    save_last: usize,
    save_current: usize,
    clock: isize,
    time_current: isize,
    sequence_current: Option<usize>,
    manual_epoch: u64,
}
impl Default for UndoTree {
    fn default() -> Self {
        Self {
            nodes: vec![Node::default()],
            current: 0,
            base: 0,
            root_sequence: 0,
            open: false,
            save_last: 0,
            save_current: 0,
            clock: 0,
            time_current: 0,
            sequence_current: None,
            manual_epoch: 0,
        }
    }
}
impl UndoTree {
    fn select_child(&mut self, parent: usize, child: usize) {
        let node = &mut self.nodes[parent];
        node.selected = Some(child);
        if let Some(index) = node.children.iter().position(|&index| index == child) {
            node.children.remove(index);
        }
        node.children.insert(0, child);
    }

    /// Nativeのheader/兄弟/親の巡回。戻り時のheaderも候補として再訪する。
    fn walk(&self) -> Vec<usize> {
        let mut previous = vec![None; self.nodes.len()];
        let mut next = vec![None; self.nodes.len()];
        for node in &self.nodes {
            for pair in node.children.windows(2) {
                next[pair[0]] = Some(pair[1]);
                previous[pair[1]] = Some(pair[0]);
            }
        }
        let start = self.nodes[self.current].selected.unwrap_or(self.current);
        let mut index = start;
        let mut visited = vec![0; self.nodes.len()];
        let mut order = Vec::new();
        while index != 0 {
            order.push(index);
            visited[index] = 1;
            if let Some(child) = self.nodes[index]
                .children
                .first()
                .copied()
                .filter(|&i| visited[i] == 0)
            {
                index = child;
            } else if let Some(sibling) = next[index].filter(|&i| visited[i] == 0) {
                index = sibling;
            } else {
                let parent = self.nodes[index].parent;
                if previous[index].is_none() && parent != 0 && visited[parent] == 0 {
                    if Some(index) == self.nodes[self.current].selected {
                        visited[index] = 2;
                    }
                    index = parent;
                } else {
                    visited[index] = 2;
                    index = previous[index].unwrap_or(parent);
                }
            }
        }
        order
    }

    /// Room in the open entry for `additional` more one-line records.
    pub(super) fn reserve(&mut self, additional: usize) {
        if self.open {
            let node = &mut self.nodes[self.current];
            node.lines.reserve(additional);
        }
    }

    /// Build node `index`'s deferred edits.
    pub(super) fn materialize(&mut self, index: usize) {
        let node = &mut self.nodes[index];
        let Some(edits) = node.deferred.take() else {
            return;
        };
        node.forward.reserve(edits.len());
        node.inverse.reserve(edits.len());
        for (forward, inverse) in edits.edits() {
            node.forward.push(forward);
            node.inverse.push_front(inverse);
        }
    }

    #[cfg(test)]
    pub(super) fn materialize_all(&mut self) {
        for index in 0..self.nodes.len() {
            self.materialize(index);
        }
    }

    /// Defer the edits of the rows just recorded without them into the open
    /// node.
    pub(super) fn defer(&mut self, edits: Deferred) {
        assert!(self.open, "deferred edits without an open undo entry");
        let node = &mut self.nodes[self.current];
        assert!(node.deferred.is_none(), "undo entry already defers edits");
        node.deferred = Some(edits);
    }

    pub(super) fn record(
        &mut self,
        notice: &ChangeNotice,
        marks: BTreeMap<char, Pos>,
        lines: Vec<LineChange>,
        empty: (bool, bool, crate::NativePos),
        visual_linewise: bool,
        save: crate::UndoSave,
    ) {
        self.record_with(
            Record {
                version_before: notice.version_before,
                version_after: notice.version_after,
                cursor_before: notice.cursor_before,
                cursor_after: notice.cursor_after,
            },
            Some((&notice.edits, &notice.inverse)),
            marks,
            lines,
            empty,
            visual_linewise,
            save,
        );
    }

    /// `record` for a notice whose edits are left out, to be deferred with
    /// [`UndoTree::defer`].
    #[allow(clippy::too_many_arguments)]
    pub(super) fn record_with(
        &mut self,
        notice: Record,
        edits: Option<(&[Edit], &[Edit])>,
        marks: BTreeMap<char, Pos>,
        lines: impl IntoIterator<Item = LineChange>,
        empty: (bool, bool, crate::NativePos),
        visual_linewise: bool,
        save: crate::UndoSave,
    ) {
        if save == crate::UndoSave::Reset {
            self.root_sequence = self.sequence_current.unwrap_or_else(|| {
                if self.current == 0 {
                    self.root_sequence
                } else {
                    self.base + self.current
                }
            });
            self.sequence_current = None;
            self.base += self.nodes.len() - 1;
            self.nodes = vec![Node {
                state_version: notice.version_after,
                empty_before: empty.1,
                empty_after: empty.1,
                ..Node::default()
            }];
            self.current = 0;
            self.open = false;
            return;
        }
        if !self.open {
            self.root_sequence = 0;
            let next = self.nodes.len();
            self.select_child(self.current, next);
            self.nodes.push(Node {
                parent: self.current,
                force_modified: self.nodes[self.current].force_modified,
                manual_modified: (notice.version_before == notice.version_after)
                    .then_some(self.nodes[self.current].manual_modified)
                    .flatten(),
                unreported_state: (notice.version_before == notice.version_after)
                    .then_some(self.nodes[self.current].unreported_state)
                    .flatten(),
                timestamp: self.clock,
                saved_visual_linewise: marks.contains_key(&'<').then_some(visual_linewise),
                saved_marks: marks,
                empty_before: empty.0,
                cursor_before: notice.cursor_before,
                native_cursor_before: empty.2,
                ..Node::default()
            });
            self.current = next;
            self.sequence_current = None;
            self.time_current = self.clock.wrapping_add(1);
            self.open = true;
        }
        self.materialize(self.current);
        let node = &mut self.nodes[self.current];
        if let Some((forward, inverse)) = edits {
            node.forward.extend_from_slice(forward);
            for edit in inverse.iter().rev() {
                node.inverse.push_front(edit.clone());
            }
        }
        for change in lines {
            let reuse = (save == crate::UndoSave::Save && change.before == 1)
                .then(|| {
                    node.lines
                        .iter()
                        .enumerate()
                        .rev()
                        .take(10)
                        .take_while(|(_, entry)| {
                            entry.before == entry.after
                                && !(entry.before > 1
                                    && change.at >= entry.at
                                    && change.at < entry.at + entry.before)
                        })
                        .find(|(_, entry)| entry.before == 1 && entry.at == change.at)
                        .map(|(index, _)| index)
                })
                .flatten();
            if let Some(index) = reuse {
                let mut entry = node.lines.remove(index);
                entry.after = change.after;
                node.lines.push(entry);
            } else if save == crate::UndoSave::Continue
                && let Some(previous) = node.lines.last_mut()
                && change.at >= previous.at
                && change.at + change.before <= previous.at + previous.after
            {
                previous.after = previous.after - change.before + change.after;
            } else {
                node.lines.push(change);
            }
        }
        node.cursor_after = notice.cursor_after;
        node.state_version = notice.version_after;
        if notice.version_before != notice.version_after {
            node.unreported_state = None;
            node.manual_modified = None;
        }
        node.empty_after = empty.1;
    }
}

impl Buffer {
    /// 本文とundoを更新し、保存までは直前の保存状態も未変更として扱う。
    pub fn apply_unreported(&mut self, tx: Transaction) -> ChangeNotice {
        let state_version = self.undo.nodes[self.undo.current]
            .unreported_state
            .unwrap_or(self.state_version());
        let notice = self.apply(tx);
        self.undo.nodes[self.undo.current].unreported_state = Some(state_version);
        notice
    }
    /// 本文・履歴番号・保存回数を進めず、現在の履歴状態の変更済みflagを設定する。
    /// `saved`は呼出側が保持する保存時のstate version。
    pub fn set_modified(&mut self, modified: bool, saved: u64) {
        self.undo.manual_epoch = self
            .undo
            .manual_epoch
            .checked_add(1)
            .expect("manual modified epoch overflow");
        let node = &mut self.undo.nodes[self.undo.current];
        node.manual_modified = Some((self.undo.manual_epoch, node.state_version));
        node.force_modified = modified;
        if !modified {
            node.unreported_state = Some(saved);
        }
    }
    /// 回復した本文を含む既存履歴を、保存回数を変えず変更済みとして初期化する。
    pub fn mark_history_modified(&mut self) {
        for node in &mut self.undo.nodes {
            node.force_modified = true;
            node.unreported_state = None;
            node.manual_modified = None;
        }
    }
    pub fn manual_modified_epoch(&self) -> u64 {
        self.undo.manual_epoch
    }
    pub fn matches_saved_state(&self, saved: u64) -> bool {
        let node = &self.undo.nodes[self.undo.current];
        !node.force_modified
            && (node.state_version == saved || node.unreported_state == Some(saved))
    }
    pub fn save_undo_lines(&mut self, at: usize, count: usize, cursor: Pos) {
        self.save_undo_record(
            cursor,
            vec![LineChange {
                at,
                before: count,
                after: count,
            }],
        );
    }
    /// Exの0番地では保存cursorが先頭行より前にあり、復元列を持たない。
    pub fn save_undo_before_start(&mut self) {
        let was_open = self.undo.open;
        self.save_undo_lines(0, 0, Pos::default());
        if !was_open {
            self.undo.nodes[self.undo.current].cursor_before_start = true;
        }
    }
    /// 行保存前の割り込みで残る、編集entryのないundo header。
    pub fn save_undo_header(&mut self, cursor: Pos) {
        self.save_undo_record(cursor, Vec::new());
    }
    fn save_undo_record(&mut self, cursor: Pos, lines: Vec<LineChange>) {
        let state_version = self.state_version();
        let notice = ChangeNotice {
            version_before: self.version,
            version_after: self.version,
            edits: Vec::new(),
            inverse: Vec::new(),
            cursor_before: cursor,
            cursor_after: cursor,
        };
        self.undo.record(
            &notice,
            self.marks.clone(),
            lines,
            (
                self.empty,
                self.empty,
                crate::NativePos {
                    line: cursor.line,
                    column: self.native_byte_column(cursor),
                },
            ),
            self.visual_linewise,
            crate::UndoSave::Save,
        );
        self.undo.nodes[self.undo.current].state_version = state_version;
    }
    pub fn undo_group_is_open(&self) -> bool {
        self.undo.open
    }
    pub fn close_undo_group(&mut self) {
        self.undo.open = false;
    }
    pub fn earliest_undo_sequence(&self) -> usize {
        self.undo.root_sequence
    }
    pub fn latest_undo_sequence(&self) -> usize {
        self.undo.base + self.undo.nodes.len() - 1
    }
    /// Nativeが報告する変更番号（`undotree().seq_cur`）。枝の直前では
    /// `applied_undo_sequence`と異なり得る。
    pub fn undo_sequence(&self) -> usize {
        self.undo
            .sequence_current
            .unwrap_or_else(|| self.applied_undo_sequence())
    }
    /// undo後は次のredo先、redo後は現在のheaderを返す。leafでは現在地を使う。
    pub fn undo_header(&self, backwards: bool) -> Option<UndoHeader> {
        let index = if backwards {
            self.undo.nodes[self.undo.current]
                .selected
                .unwrap_or(self.undo.current)
        } else {
            self.undo.current
        };
        (index != 0).then(|| UndoHeader {
            sequence: self.index_sequence(index),
            timestamp: self.undo.nodes[index].timestamp,
        })
    }
    /// 現在の本文を作ったheaderの変更番号（適用済みの番号）。
    /// 枝の直前では、Nativeが報告する`undo_sequence`と異なり得る。
    pub fn applied_undo_sequence(&self) -> usize {
        self.index_sequence(self.undo.current)
    }
    fn index_sequence(&self, index: usize) -> usize {
        if index == 0 {
            self.undo.root_sequence
        } else {
            self.undo.base + index
        }
    }
    fn target_at_index(&self, index: usize) -> HistoryTarget {
        HistoryTarget {
            sequence: self.index_sequence(index),
            resume_before: None,
        }
    }
    fn target_before_index(&self, index: usize) -> HistoryTarget {
        let mut ancestor = self.undo.current;
        while ancestor != index && ancestor != 0 {
            ancestor = self.undo.nodes[ancestor].parent;
        }
        HistoryTarget {
            sequence: self.index_sequence(self.undo.nodes[index].parent),
            resume_before: (ancestor != index).then_some(self.index_sequence(index)),
        }
    }
    /// 最寄りの別の枝の直前へ止まった場合、その枝を次のredo先へ残す。
    pub fn finish_undo_target(&mut self, target: HistoryTarget) -> bool {
        if self.applied_undo_sequence() != target.sequence {
            return false;
        }
        if let Some(sequence) = target.resume_before {
            let Some(index) = self.undo_index(sequence) else {
                return false;
            };
            if index == 0 || self.undo.nodes[index].parent != self.undo.current {
                return false;
            }
            self.undo.select_child(self.undo.current, index);
            self.undo.sequence_current = Some(sequence - 1);
        }
        true
    }
    pub fn undo_branches(&self) -> Vec<UndoBranch> {
        let mut changes = vec![0usize; self.undo.nodes.len()];
        let mut branches = Vec::new();
        for (index, node) in self.undo.nodes.iter().enumerate().skip(1) {
            changes[index] = changes[node.parent] + 1;
            if node.children.is_empty() {
                branches.push(UndoBranch {
                    sequence: self.index_sequence(index),
                    changes: changes[index],
                    timestamp: node.timestamp,
                    save_number: node.save_number,
                });
            }
        }
        branches
    }
    /// 時計の取得は呼出元に任せ、次に作るundo headerの時刻だけを設定する。
    pub fn set_undo_time(&mut self, time: isize) {
        self.undo.clock = time;
    }
    pub fn undo_time(&self) -> isize {
        self.undo.time_current
    }
    pub fn undo_time_target(&self, step: isize) -> usize {
        self.undo_time_destination(step).sequence
    }
    pub fn undo_time_destination(&self, step: isize) -> HistoryTarget {
        self.find_undo_time_destination(step)
            .unwrap_or_else(|| self.target_at_index(self.undo.current))
    }
    /// 時刻の探索が見つからなかった場合と、原点/現在headerの一致を区別する。
    pub fn find_undo_time_destination(&self, step: isize) -> Option<HistoryTarget> {
        let backwards = step < 0;
        let closest_start = if backwards {
            -1
        } else {
            self.undo.clock.wrapping_add(1)
        };
        let mut target = self.undo.time_current.wrapping_add(step);
        if backwards {
            target = target.max(0);
        } else if target >= closest_start {
            target = closest_start.wrapping_sub(1);
        }
        if target == 0 {
            return Some(self.target_at_index(0));
        }
        let current = self.undo_sequence();
        let mut closest = closest_start;
        let mut closest_index = self.undo.current;
        let mut closest_sequence = current;
        for index in self.undo.walk() {
            let sequence = self.index_sequence(index);
            if if backwards {
                sequence > current
            } else {
                sequence <= current
            } {
                continue;
            }
            let timestamp = self.undo.nodes[index].timestamp;
            let replace = if timestamp == closest {
                if backwards {
                    sequence < closest_sequence
                } else {
                    sequence > closest_sequence
                }
            } else {
                closest == closest_start
                    || history_distance(timestamp, target) <= history_distance(closest, target)
            };
            if replace {
                closest = timestamp;
                closest_index = index;
                closest_sequence = sequence;
            }
        }
        if closest == closest_start {
            return None;
        }
        Some(if backwards {
            self.target_before_index(closest_index)
        } else {
            self.target_at_index(closest_index)
        })
    }
    pub fn undo_save_number(&self) -> usize {
        self.undo.save_current
    }
    pub fn latest_undo_save_number(&self) -> usize {
        self.undo.save_last
    }
    /// 成功した保存を要求時の履歴へ記録する。現在と別の枝なら未適用として扱う。
    /// 保存によって編集中のundo groupを分割しない。
    pub fn record_undo_save(&mut self, sequence: usize) -> bool {
        let Some(saved) = self.undo_index(sequence) else {
            return false;
        };
        self.record_undo_save_after(
            sequence,
            self.undo.nodes[saved].state_version,
            self.undo.manual_epoch,
        )
    }
    /// 要求時より後の手動flagを保持し、保存回数を進めずに保存状態を確定する。
    pub fn mark_saved_state_after(&mut self, sequence: usize, state: u64, epoch: u64) -> bool {
        let Some(saved) = self.undo_index(sequence) else {
            return false;
        };
        for (index, node) in self.undo.nodes.iter_mut().enumerate() {
            if node.manual_modified.is_some_and(|(generation, version)| {
                generation > epoch && version == node.state_version
            }) {
                if !node.force_modified {
                    node.unreported_state = Some(state);
                }
            } else {
                node.unreported_state = None;
                node.force_modified = index != saved;
                node.manual_modified = None;
            }
        }
        true
    }
    /// 要求時の本文版と手動flag世代で、保存履歴を確定する。
    pub fn record_undo_save_after(&mut self, sequence: usize, state: u64, epoch: u64) -> bool {
        if !self.mark_saved_state_after(sequence, state, epoch) {
            return false;
        }
        let saved = self.undo_index(sequence).expect("validated undo sequence");
        self.undo.save_last = self.undo.save_last.saturating_add(1);
        if saved != 0 {
            self.undo.nodes[saved].save_number = self.undo.save_last;
        }
        let mut ancestor = self.undo.current;
        while ancestor != saved && ancestor != 0 {
            ancestor = self.undo.nodes[ancestor].parent;
        }
        self.undo.save_current = if ancestor == saved {
            self.undo.save_last
        } else {
            self.undo.save_last - 1
        };
        true
    }
    /// 保存回数で指定した履歴位置を返す。未保存の編集全体を一回分と数える。
    pub fn undo_file_target(&self, later: bool, count: usize) -> usize {
        self.undo_file_destination(later, count)
            .map_or_else(|| self.applied_undo_sequence(), |target| target.sequence)
    }
    pub fn undo_file_destination(&self, later: bool, count: usize) -> Option<HistoryTarget> {
        let backwards = !later && count != 0;
        let count = count.min(isize::MAX as usize) as isize;
        let target = if backwards {
            let unsaved = isize::from(self.undo.nodes[self.undo.current].save_number == 0);
            let target = (self.undo.save_current as isize)
                .wrapping_sub(count)
                .wrapping_add(unsaved);
            if target <= 0 {
                return Some(self.target_at_index(0));
            }
            target
        } else {
            let target = (self.undo.save_current as isize).wrapping_add(count);
            if target > self.undo.save_last as isize {
                return self.undo_sequence_destination(
                    true,
                    self.latest_undo_sequence()
                        .saturating_sub(self.undo_sequence())
                        .saturating_add(1),
                );
            }
            target
        };
        if target == 0 {
            return Some(self.target_at_index(0));
        }
        if let Some(index) = self
            .undo
            .nodes
            .iter()
            .position(|node| node.save_number as isize == target)
        {
            return Some(self.target_at_index(index));
        }
        let current = self.undo_sequence();
        let closest = self
            .undo
            .walk()
            .into_iter()
            .filter(|&index| {
                self.undo.nodes[index].save_number > 0
                    && if backwards {
                        self.index_sequence(index) <= current
                    } else {
                        self.index_sequence(index) > current
                    }
            })
            .fold(None, |closest: Option<usize>, index| {
                if closest.is_none_or(|previous| {
                    history_distance(self.undo.nodes[index].save_number as isize, target)
                        <= history_distance(self.undo.nodes[previous].save_number as isize, target)
                }) {
                    Some(index)
                } else {
                    closest
                }
            });
        let index = closest?;
        Some(if backwards {
            self.target_before_index(index)
        } else {
            self.target_at_index(index)
        })
    }
    /// 存在する変更番号だけを解決する。0は再読込後も履歴の原点を指す。
    pub fn undo_absolute_destination(&self, sequence: usize) -> Option<HistoryTarget> {
        let index = if sequence == 0 {
            0
        } else {
            self.undo_index(sequence).filter(|&index| index != 0)?
        };
        Some(self.target_at_index(index))
    }
    /// 変更番号の探索結果。原点は空履歴でも解決し、末端の不一致はNoneとなる。
    pub fn undo_sequence_destination(&self, later: bool, count: usize) -> Option<HistoryTarget> {
        let backwards = !later && count != 0;
        let current = self.undo_sequence();
        let count = count.min(isize::MAX as usize) as isize;
        let closest_start = if backwards {
            -1
        } else {
            (self.latest_undo_sequence() as isize).wrapping_add(2)
        };
        let mut target = if backwards {
            (current as isize).wrapping_sub(count).max(0)
        } else {
            (current as isize).wrapping_add(count)
        };
        if !backwards && target >= closest_start {
            target = closest_start.wrapping_sub(1);
        }
        if target == 0 {
            return Some(self.target_at_index(0));
        }
        if target > 0
            && let Some(index) = self.undo_index(target as usize).filter(|&index| index > 0)
        {
            return Some(self.target_at_index(index));
        }
        let closest = self
            .undo
            .walk()
            .into_iter()
            .filter(|&index| {
                let sequence = self.index_sequence(index);
                if backwards {
                    sequence <= current
                } else {
                    sequence > current
                }
            })
            .fold(None, |closest: Option<usize>, index| {
                if closest.is_none_or(|previous| {
                    history_distance(self.index_sequence(index) as isize, target)
                        <= history_distance(self.index_sequence(previous) as isize, target)
                }) {
                    Some(index)
                } else {
                    closest
                }
            })?;
        Some(if backwards {
            self.target_before_index(closest)
        } else {
            self.target_at_index(closest)
        })
    }
    /// unload後の履歴に存在しない変更番号を飛び越して本文の移動先を返す。
    pub fn undo_sequence_target(&self, later: bool, count: usize) -> usize {
        self.undo_sequence_destination(later, count)
            .map_or_else(|| self.applied_undo_sequence(), |target| target.sequence)
    }
    fn undo_index(&self, sequence: usize) -> Option<usize> {
        if sequence == self.undo.root_sequence {
            return Some(0);
        }
        sequence
            .checked_sub(self.undo.base)
            .filter(|&index| index > 0 && index < self.undo.nodes.len())
    }
    /// 現在の内容を作った編集時のversion。undo/redoの通知versionとは分離する。
    pub fn state_version(&self) -> u64 {
        self.undo.nodes[self.undo.current].state_version
    }
    pub fn undo(&mut self) -> Option<HistoryChange> {
        self.close_undo_group();
        let current = self.undo.current;
        if current == 0 {
            return None;
        }
        let parent = self.undo.nodes[current].parent;
        let save_number = self.undo.nodes[current].save_number;
        if save_number > 0 {
            self.undo.save_current = save_number - 1;
        }
        self.undo.time_current = self.undo.nodes[current].timestamp;
        let notice = self.replay_undo_node(current, true);
        self.undo.select_child(parent, current);
        self.undo.current = parent;
        self.undo.sequence_current = None;
        Some(notice)
    }
    pub fn redo(&mut self) -> Option<HistoryChange> {
        self.close_undo_group();
        let next = self.undo.nodes[self.undo.current].selected?;
        let save_number = self.undo.nodes[next].save_number;
        if save_number > 0 {
            self.undo.save_current = save_number;
        }
        self.undo.time_current = self.undo.nodes[next].timestamp;
        let notice = self.replay_undo_node(next, false);
        self.undo.current = next;
        self.undo.sequence_current = None;
        Some(notice)
    }
    /// 変更番号へ共通祖先を経由して移動する。存在しない番号では状態を変更しない。
    pub fn move_to_undo_sequence(&mut self, target: usize) -> Option<Vec<HistoryChange>> {
        self.undo_index(target)?;
        self.close_undo_group();
        let mut notices = Vec::new();
        while self.applied_undo_sequence() != target {
            notices.push(
                self.step_to_undo_sequence(target)
                    .expect("existing history target"),
            );
        }
        Some(notices)
    }
    /// 次の履歴操作の方向を状態を変えずに調べる。現在地/無効な移動先はNone。
    pub fn undo_step_is_backwards(&self, target: usize) -> Option<bool> {
        self.undo_step_index(target).map(|index| index == 0)
    }
    fn undo_step_index(&self, target: usize) -> Option<usize> {
        let target = self.undo_index(target)?;
        if target >= self.undo.nodes.len() || target == self.undo.current {
            return None;
        }
        let mut next = target;
        while next != 0 && self.undo.nodes[next].parent != self.undo.current {
            next = self.undo.nodes[next].parent;
        }
        Some(next)
    }
    /// 指定した履歴へ向かう経路を一段だけ進む。移動できない場合は変更しない。
    pub fn step_to_undo_sequence(&mut self, target: usize) -> Option<HistoryChange> {
        let next = self.undo_step_index(target)?;
        if next == 0 {
            self.undo()
        } else {
            self.undo.select_child(self.undo.current, next);
            self.redo()
        }
    }
    fn replay_undo_node(&mut self, index: usize, backwards: bool) -> HistoryChange {
        // An entry holding nothing but one line batch is replayed as that
        // batch: the text becomes the batch's other rope instead of taking
        // one edit per line.
        let batch = {
            let node = &self.undo.nodes[index];
            (node.forward.is_empty()
                && node.inverse.is_empty()
                && self.raw.is_empty()
                && self.c1_controls.is_empty())
            .then(|| node.deferred.clone())
            .flatten()
            // Deleted lines would move :global's marks.
            .filter(|edits| matches!(edits, Deferred::Lines(_)) || self.global_lines.is_empty())
        };
        if batch.is_none() {
            self.undo.materialize(index);
        }
        let node = &self.undo.nodes[index];
        let mut marks = self.marks.clone();
        let mut original_marks = marks.clone();
        original_marks.retain(|name, _| name.is_ascii_lowercase() || matches!(name, '<' | '>'));
        let original_visual_linewise = original_marks
            .contains_key(&'<')
            .then_some(self.visual_linewise);
        for pos in marks.values_mut() {
            pos.byte = self.native_byte_column(*pos);
        }
        let mut saved_marks = node.saved_marks.clone();
        saved_marks.retain(|name, _| name.is_ascii_lowercase() || matches!(name, '<' | '>'));
        let saved_visual_linewise = node.saved_visual_linewise;
        if saved_visual_linewise.is_none() {
            saved_marks.remove(&'<');
            saved_marks.remove(&'>');
            original_marks.remove(&'<');
            original_marks.remove(&'>');
        }
        let mut lines = node.lines.clone();
        if backwards {
            lines.reverse();
            for change in &mut lines {
                std::mem::swap(&mut change.before, &mut change.after);
            }
        }
        let lines_before = lines.iter().map(|entry| entry.before).sum();
        let lines_after = lines.iter().map(|entry| entry.after).sum();
        let empty = if backwards {
            node.empty_before
        } else {
            node.empty_after
        };
        let saved_cursor = node.cursor_before;
        let native_cursor_before = node.native_cursor_before;
        let cursor_before_start = node.cursor_before_start;
        let mut cursor_line = saved_cursor.line;
        let mut chosen = None;
        for (index, change) in lines.iter().enumerate() {
            if change.at < chosen.unwrap_or(usize::MAX) {
                if (cursor_before_start && change.at == 0)
                    || (!cursor_before_start
                        && saved_cursor.line.saturating_add(1) >= change.at
                        && saved_cursor.line <= change.at + change.after)
                {
                    cursor_line = saved_cursor.line;
                    chosen = Some(cursor_line);
                } else if change.after > 0 || (chosen.is_none() && index + 1 == lines.len()) {
                    cursor_line = change.at;
                    chosen = Some(cursor_line);
                }
            }
        }
        let mut operation_start = self.line_count();
        let mut operation_end = 0;
        let mut last_changed_line = None;
        for change in &lines {
            last_changed_line = Some(change.at);
            if change.before != change.after {
                if operation_start > change.at + change.before {
                    operation_start = operation_start - change.before + change.after;
                }
                if operation_end > change.at + change.before {
                    operation_end = operation_end - change.before + change.after;
                }
            }
            operation_start = operation_start.min(change.at + 1);
            operation_end = operation_end.max(change.at + change.after.max(1));
            if change.before == change.after {
                continue;
            }
            marks.retain(|name, pos| {
                if crate::apply::is_unset_last_position(*name, *pos) {
                    return true;
                }
                if pos.line >= change.at && pos.line < change.at + change.before {
                    if crate::apply::survives_line_deletion(*name) {
                        pos.line = change.at;
                        return true;
                    }
                    return false;
                }
                if pos.line >= change.at + change.before {
                    pos.line = pos.line - change.before + change.after;
                }
                true
            });
        }
        let (cursor_before, cursor_after) = if backwards {
            (node.cursor_after, node.cursor_before)
        } else {
            (node.cursor_before, node.cursor_after)
        };
        let tx = batch.is_none().then(|| Transaction {
            undo_save: crate::UndoSave::Save,
            edits: if backwards {
                node.inverse.iter().cloned().collect()
            } else {
                node.forward.clone()
            },
            mark_policy: MarkPolicy::Text,
            cursor_before,
            cursor_after,
        });
        self.adjust_tracked_lines(&lines);
        let jumps = std::mem::take(&mut self.jump_positions);
        let views = std::mem::take(&mut self.view_positions);
        let notice = match (tx, batch) {
            (Some(tx), _) => HistoryNotice::Built(self.apply(crate::apply::unrecorded(tx))),
            (None, Some(edits)) => HistoryNotice::Batch(self.replay_line_batch(
                edits,
                backwards,
                cursor_before,
                cursor_after,
                empty,
            )),
            (None, None) => unreachable!("history replay without edits"),
        };
        let version_after = match &notice {
            HistoryNotice::Built(notice) => notice.version_after,
            HistoryNotice::Batch(notice) => notice.version_after,
        };
        self.view_positions = views;
        self.jump_positions = jumps;
        let saved_cursor = self.native_mark_position(native_cursor_before);
        for pos in marks.values_mut() {
            pos.byte = crate::internal_column(&self.rope, &self.raw, pos.line, pos.byte);
        }
        marks.extend(saved_marks);
        self.marks = marks;
        if operation_end > 0 {
            self.set_operation_marks(
                Pos {
                    line: operation_start - 1,
                    byte: 0,
                },
                Pos {
                    line: operation_end - 1,
                    byte: 0,
                },
            );
        } else {
            self.set_operation_marks(
                Pos {
                    line: self.line_count() - 1,
                    byte: 0,
                },
                None,
            );
        }
        if let Some(line) = last_changed_line {
            self.set_change_mark(Pos { line, byte: 0 });
        }
        self.empty = empty;
        if let Some(entry) = self
            .journal_notices
            .as_mut()
            .and_then(JournalNotices::last_notice_mut)
            && entry.notice.version_after == version_after
        {
            entry.empty = empty;
        }
        if let Some(linewise) = saved_visual_linewise {
            self.visual_linewise = linewise;
            self.undo.nodes[index].saved_visual_linewise = original_visual_linewise;
        }
        self.undo.nodes[index].saved_marks = original_marks;
        HistoryChange {
            notice,
            backwards,
            saved_cursor,
            cursor_before_start,
            cursor_line,
            lines_before,
            lines_after,
        }
    }
}
