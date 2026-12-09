use crate::{Buffer, MarkPolicy, undo::LineChange};
use std::collections::BTreeSet;

/// :globalの未処理行。行番号は`stored + offset`で表す。
///
/// 各行の編集で残り全行を作り直すと`:g`全体が行数の2乗になる。
/// 一律の移動は`offset`に畳み込み、個別に書き換える要素は
/// 移動境界の手前と後ろのうち少ない側だけにする。
#[derive(Clone, Debug, Default)]
pub(crate) struct GlobalLines {
    stored: BTreeSet<isize>,
    offset: isize,
}

impl GlobalLines {
    fn stored(&self, line: usize) -> isize {
        line as isize - self.offset
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.stored.is_empty()
    }
    pub(crate) fn clear(&mut self) {
        self.stored.clear();
        self.offset = 0;
    }
    fn contains(&self, line: usize) -> bool {
        self.stored.contains(&self.stored(line))
    }
    fn insert(&mut self, line: usize) {
        let stored = self.stored(line);
        self.stored.insert(stored);
    }
    fn pop_first(&mut self) -> Option<usize> {
        self.stored
            .pop_first()
            .map(|stored| (stored + self.offset) as usize)
    }
    /// `lines`の範囲にある行を取り除く。
    fn remove_range(&mut self, lines: std::ops::Range<usize>) {
        if lines.is_empty() {
            return;
        }
        let range = self.stored(lines.start)..self.stored(lines.end);
        let removed: Vec<_> = self.stored.range(range).copied().collect();
        for stored in removed {
            self.stored.remove(&stored);
        }
    }
    /// `lines`の範囲にある行を`delta`だけ動かす。範囲外の行との順序は保たれていること。
    fn shift_range(&mut self, lines: std::ops::Range<usize>, delta: isize) {
        if delta == 0 || lines.is_empty() {
            return;
        }
        let range = self.stored(lines.start)..self.stored(lines.end);
        let moved: Vec<_> = self.stored.range(range).copied().collect();
        for stored in &moved {
            self.stored.remove(stored);
        }
        self.stored
            .extend(moved.into_iter().map(|stored| stored + delta));
    }
    /// `from`以降の全行を`delta`だけ動かす。手前の行との順序は保たれていること。
    fn shift_from(&mut self, from: usize, delta: isize) {
        if delta == 0 {
            return;
        }
        let boundary = self.stored(from);
        // 少ない側だけを書き換える。数えるのも少ない側の長さまでで止める。
        let mut before = self.stored.range(..boundary);
        let mut after = self.stored.range(boundary..);
        let prefix_smaller = loop {
            match (before.next(), after.next()) {
                (None, _) => break true,
                (_, None) => break false,
                _ => {}
            }
        };
        if prefix_smaller {
            let prefix: Vec<_> = self.stored.range(..boundary).copied().collect();
            for stored in &prefix {
                self.stored.remove(stored);
            }
            self.offset += delta;
            self.stored
                .extend(prefix.into_iter().map(|stored| stored - delta));
        } else {
            let suffix: Vec<_> = self.stored.range(boundary..).copied().collect();
            for stored in &suffix {
                self.stored.remove(stored);
            }
            self.stored
                .extend(suffix.into_iter().map(|stored| stored + delta));
        }
    }
    /// 行`at`から`before`行を`after`行へ置き換えた後の位置へ合わせる。
    /// 置換範囲内の行は消え、先頭行は置換後も行が残る場合だけ残す。
    fn replace_lines(&mut self, change: &LineChange) {
        let kept = usize::from(change.after > 0);
        let end = change.at + change.before;
        self.remove_range((change.at + kept).min(end)..end);
        self.shift_from(end, change.after as isize - change.before as isize);
    }
}

impl Buffer {
    /// :globalの一時行印。名前付きマークやundoの保存対象には含めない。
    pub fn mark_global_lines(&mut self, lines: impl IntoIterator<Item = usize>) {
        self.global_lines.clear();
        // Collecting builds the set in bulk from sorted lines.
        self.global_lines.stored = lines.into_iter().map(|line| line as isize).collect();
    }
    pub fn take_global_line(&mut self) -> Option<usize> {
        self.global_lines.pop_first()
    }
    /// Every line `take_global_line` would return, in its order.
    pub fn take_global_lines(&mut self) -> Vec<usize> {
        let lines = std::mem::take(&mut self.global_lines);
        lines
            .stored
            .into_iter()
            .map(|stored| (stored + lines.offset) as usize)
            .collect()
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
            let last = self.global_lines.contains(self.line_count() - 1);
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
            let count = (end - first) as isize;
            self.global_lines.remove_range(first..end);
            if destination < first {
                self.global_lines.shift_range(destination..first, count);
            } else if destination > end {
                self.global_lines.shift_range(end..destination, -count);
            }
        } else {
            for change in changes {
                self.global_lines.replace_lines(change);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::GlobalLines;
    use crate::undo::LineChange;
    use std::collections::BTreeSet;

    /// 変更前の実装と同じ全行書き換え。
    fn reference(lines: &BTreeSet<usize>, change: &LineChange) -> BTreeSet<usize> {
        lines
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
            .collect()
    }

    fn contents(lines: &GlobalLines) -> BTreeSet<usize> {
        lines
            .stored
            .iter()
            .map(|&stored| (stored + lines.offset) as usize)
            .collect()
    }

    #[test]
    fn replacements_match_full_rewrite() {
        // 決定的な擬似乱数で、手前側・後ろ側のどちらを書き換える場合も含める。
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = |limit: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % limit as u64) as usize
        };
        for _ in 0..200 {
            let mut lines = 40 + next(40);
            let mut expected: BTreeSet<usize> = (0..lines).filter(|_| next(3) > 0).collect();
            let mut actual = GlobalLines::default();
            for &line in &expected {
                actual.insert(line);
            }
            for _ in 0..30 {
                if next(5) == 0 {
                    let line = actual.pop_first();
                    assert_eq!(line, expected.pop_first());
                    continue;
                }
                let at = next(lines + 1);
                let before = next(lines - at + 1).min(4);
                let after = next(4);
                let change = LineChange { at, before, after };
                expected = reference(&expected, &change);
                actual.replace_lines(&change);
                lines = lines - before + after;
                assert_eq!(contents(&actual), expected, "{at} {before} {after}");
            }
        }
    }

    #[test]
    fn deleting_each_marked_line_keeps_the_rest_in_place() {
        let mut lines = GlobalLines::default();
        for line in 0..100_000 {
            lines.insert(line);
        }
        // `:g/./d`と同じく、先頭の印を取り出してその行を消す。
        for expected in 0..100_000 {
            assert_eq!(lines.pop_first(), Some(0), "{expected}");
            lines.replace_lines(&LineChange {
                at: 0,
                before: 1,
                after: 0,
            });
        }
        assert!(lines.is_empty());
    }
}
