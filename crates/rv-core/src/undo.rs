use crate::{Buffer, ChangeNotice, Edit, MarkPolicy, Pos, Transaction};
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Debug)]
pub struct HistoryChange {
    pub notice: ChangeNotice,
    pub backwards: bool,
    pub saved_cursor: Pos,
    pub cursor_line: usize,
}

#[derive(Clone, Copy)]
pub(super) struct LineChange {
    pub at: usize,
    pub before: usize,
    pub after: usize,
}

#[derive(Default)]
struct Node {
    parent: usize,
    selected: Option<usize>,
    forward: Vec<Edit>,
    inverse: VecDeque<Edit>,
    lines: Vec<LineChange>,
    saved_marks: BTreeMap<char, Pos>,
    saved_visual_linewise: Option<bool>,
    cursor_before: Pos,
    cursor_after: Pos,
    state_version: u64,
    empty_before: bool,
    empty_after: bool,
}

pub(super) struct UndoTree {
    nodes: Vec<Node>,
    current: usize,
    open: bool,
}
impl Default for UndoTree {
    fn default() -> Self {
        Self {
            nodes: vec![Node::default()],
            current: 0,
            open: false,
        }
    }
}
impl UndoTree {
    pub(super) fn record(
        &mut self,
        notice: &ChangeNotice,
        marks: BTreeMap<char, Pos>,
        lines: Vec<LineChange>,
        empty: (bool, bool),
        visual_linewise: bool,
        save: crate::UndoSave,
    ) {
        if !self.open {
            let next = self.nodes.len();
            self.nodes[self.current].selected = Some(next);
            self.nodes.push(Node {
                parent: self.current,
                saved_visual_linewise: marks.contains_key(&'<').then_some(visual_linewise),
                saved_marks: marks,
                empty_before: empty.0,
                cursor_before: notice.cursor_before,
                ..Node::default()
            });
            self.current = next;
            self.open = true;
        }
        let node = &mut self.nodes[self.current];
        node.forward.extend_from_slice(&notice.edits);
        for edit in notice.inverse.iter().rev() {
            node.inverse.push_front(edit.clone());
        }
        for change in lines {
            if save == crate::UndoSave::Continue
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
        node.empty_after = empty.1;
    }
}

impl Buffer {
    pub fn save_undo_lines(&mut self, at: usize, count: usize, cursor: Pos) {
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
            vec![LineChange {
                at,
                before: count,
                after: count,
            }],
            (self.empty, self.empty),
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
    pub fn latest_undo_sequence(&self) -> usize {
        self.undo.nodes.len() - 1
    }
    pub fn undo_sequence(&self) -> usize {
        self.undo.current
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
        let notice = self.replay_undo_node(current, true);
        self.undo.nodes[parent].selected = Some(current);
        self.undo.current = parent;
        Some(notice)
    }
    pub fn redo(&mut self) -> Option<HistoryChange> {
        self.close_undo_group();
        let next = self.undo.nodes[self.undo.current].selected?;
        let notice = self.replay_undo_node(next, false);
        self.undo.current = next;
        Some(notice)
    }
    /// 変更番号へ共通祖先を経由して移動する。存在しない番号では状態を変更しない。
    pub fn move_to_undo_sequence(&mut self, target: usize) -> Option<Vec<HistoryChange>> {
        if target >= self.undo.nodes.len() {
            return None;
        }
        self.close_undo_group();
        let mut notices = Vec::new();
        while self.undo.current != target {
            notices.push(
                self.step_to_undo_sequence(target)
                    .expect("existing history target"),
            );
        }
        Some(notices)
    }
    /// 指定した履歴へ向かう経路を一段だけ進む。移動できない場合は変更しない。
    pub fn step_to_undo_sequence(&mut self, target: usize) -> Option<HistoryChange> {
        if target >= self.undo.nodes.len() || target == self.undo.current {
            return None;
        }
        let mut next = target;
        while next != 0 && self.undo.nodes[next].parent != self.undo.current {
            next = self.undo.nodes[next].parent;
        }
        if next == 0 {
            self.undo()
        } else {
            self.undo.nodes[self.undo.current].selected = Some(next);
            self.redo()
        }
    }
    fn replay_undo_node(&mut self, index: usize, backwards: bool) -> HistoryChange {
        let node = &self.undo.nodes[index];
        let mut marks = self.marks.clone();
        let mut original_marks = marks.clone();
        original_marks.retain(|name, _| name.is_ascii_lowercase() || matches!(name, '<' | '>'));
        let original_visual_linewise = original_marks
            .contains_key(&'<')
            .then_some(self.visual_linewise);
        for pos in marks.values_mut() {
            pos.byte = self.native_byte_column(*pos).expect("mark line");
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
        let empty = if backwards {
            node.empty_before
        } else {
            node.empty_after
        };
        let saved_cursor = node.cursor_before;
        let mut cursor_line = saved_cursor.line;
        let mut chosen = None;
        for (index, change) in lines.iter().enumerate() {
            if change.at < chosen.unwrap_or(usize::MAX) {
                if saved_cursor.line.saturating_add(1) >= change.at
                    && saved_cursor.line <= change.at + change.after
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
        for change in lines {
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
                if *name == '"' && *pos == Pos::default() {
                    return true;
                }
                if pos.line >= change.at && pos.line < change.at + change.before {
                    if (matches!(name, '<' | '>')
                        || name.is_ascii_uppercase()
                        || name.is_ascii_digit())
                    {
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
        let tx = Transaction {
            undo_save: crate::UndoSave::Save,
            edits: if backwards {
                node.inverse.iter().cloned().collect()
            } else {
                node.forward.clone()
            },
            mark_policy: MarkPolicy::Text,
            cursor_before: if backwards {
                node.cursor_after
            } else {
                node.cursor_before
            },
            cursor_after: if backwards {
                node.cursor_before
            } else {
                node.cursor_after
            },
        };
        let (notice, _) = self.apply_raw(tx);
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
        }
        if let Some(line) = last_changed_line {
            self.set_change_mark(Pos { line, byte: 0 });
        }
        self.empty = empty;
        if let Some(linewise) = saved_visual_linewise {
            self.visual_linewise = linewise;
            self.undo.nodes[index].saved_visual_linewise = original_visual_linewise;
        }
        self.undo.nodes[index].saved_marks = original_marks;
        HistoryChange {
            notice,
            backwards,
            saved_cursor,
            cursor_line,
        }
    }
}
