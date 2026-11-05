use crate::{Buffer, ChangeNotice, Edit, MarkPolicy, Pos, Transaction};
use std::collections::{BTreeMap, VecDeque};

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
    cursor_before: Pos,
    cursor_after: Pos,
    state_version: u64,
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
    ) {
        if !self.open {
            let next = self.nodes.len();
            self.nodes[self.current].selected = Some(next);
            self.nodes.push(Node {
                parent: self.current,
                saved_marks: marks,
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
        node.lines.extend(lines);
        node.cursor_after = notice.cursor_after;
        node.state_version = notice.version_after;
    }
}

impl Buffer {
    pub fn close_undo_group(&mut self) {
        self.undo.open = false;
    }
    pub fn undo_sequence(&self) -> usize {
        self.undo.current
    }
    /// 現在の内容を作った編集時のversion。undo/redoの通知versionとは分離する。
    pub fn state_version(&self) -> u64 {
        self.undo.nodes[self.undo.current].state_version
    }
    pub fn undo(&mut self) -> Option<ChangeNotice> {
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
    pub fn redo(&mut self) -> Option<ChangeNotice> {
        self.close_undo_group();
        let next = self.undo.nodes[self.undo.current].selected?;
        let notice = self.replay_undo_node(next, false);
        self.undo.current = next;
        Some(notice)
    }
    /// 変更番号へ共通祖先を経由して移動する。存在しない番号では状態を変更しない。
    pub fn move_to_undo_sequence(&mut self, target: usize) -> Option<Vec<ChangeNotice>> {
        if target >= self.undo.nodes.len() {
            return None;
        }
        self.close_undo_group();
        let mut path = Vec::new();
        let mut common = target;
        while common > self.undo.current {
            path.push(common);
            common = self.undo.nodes[common].parent;
        }
        let mut notices = Vec::new();
        while self.undo.current != common {
            if self.undo.current > common {
                notices.push(self.undo().expect("ancestor undo"));
            } else {
                path.push(common);
                common = self.undo.nodes[common].parent;
            }
        }
        for next in path.into_iter().rev() {
            self.undo.nodes[self.undo.current].selected = Some(next);
            notices.push(self.redo().expect("selected descendant"));
        }
        Some(notices)
    }
    fn replay_undo_node(&mut self, index: usize, backwards: bool) -> ChangeNotice {
        let node = &self.undo.nodes[index];
        let mut marks = self.marks.clone();
        let original_marks = marks.clone();
        let mut lines = node.lines.clone();
        if backwards {
            lines.reverse();
            for change in &mut lines {
                std::mem::swap(&mut change.before, &mut change.after);
            }
        }
        for change in lines {
            if change.before == change.after {
                continue;
            }
            marks.retain(|_, pos| {
                if pos.line >= change.at && pos.line < change.at + change.before {
                    return false;
                }
                if pos.line >= change.at + change.before {
                    pos.line = pos.line - change.before + change.after;
                }
                true
            });
        }
        marks.extend(node.saved_marks.iter().map(|(&name, &pos)| (name, pos)));
        let tx = Transaction {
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
        self.marks = marks;
        self.undo.nodes[index].saved_marks = original_marks;
        notice
    }
}
