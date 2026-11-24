use crate::{Buffer, MarkPolicy, undo::LineChange};
use std::collections::BTreeSet;
impl Buffer {
    /// :globalの一時行印。名前付きマークやundoの保存対象には含めない。
    pub fn mark_global_lines(&mut self, lines: impl IntoIterator<Item = usize>) {
        self.global_lines = lines.into_iter().collect();
    }
    pub fn take_global_line(&mut self) -> Option<usize> {
        self.global_lines.pop_first()
    }
    pub fn clear_global_lines(&mut self) {
        self.global_lines.clear();
    }
    pub(super) fn adjust_global_lines(&mut self, policy: MarkPolicy, changes: &[LineChange]) {
        if self.global_lines.is_empty() {
            return;
        }
        if let MarkPolicy::Reload { .. } = policy {
            self.global_lines.clear();
        } else if matches!(policy, MarkPolicy::Linewise { at: 0, deleted, inserted: 0 } | MarkPolicy::Filter { at: 0, deleted, inserted: 0, .. } if deleted == self.line_count())
        {
            let last = self.global_lines.contains(&(self.line_count() - 1));
            self.global_lines.clear();
            if last {
                self.global_lines.insert(0);
            }
        } else if let MarkPolicy::Move {
            first,
            end,
            destination,
        } = policy
        {
            let count = end - first;
            self.global_lines = self
                .global_lines
                .iter()
                .filter_map(|&line| {
                    if (first..end).contains(&line) {
                        None
                    } else if destination < first && (destination..first).contains(&line) {
                        Some(line + count)
                    } else if destination > end && (end..destination).contains(&line) {
                        Some(line - count)
                    } else {
                        Some(line)
                    }
                })
                .collect();
        } else {
            for change in changes {
                self.global_lines = self
                    .global_lines
                    .iter()
                    .filter_map(|&line| {
                        if line < change.at {
                            Some(line)
                        } else if line >= change.at + change.before {
                            Some(line - change.before + change.after)
                        } else if line == change.at && change.after > 0 {
                            Some(line)
                        } else {
                            None
                        }
                    })
                    .collect::<BTreeSet<_>>();
            }
        }
    }
}
