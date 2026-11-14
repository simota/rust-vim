use super::LineChange;
use crate::{
    Buffer, ByteText, ChangeNotice, Edit, NativePos, Pos, Snapshot, Transaction, UndoSave,
};
use std::ops::Range;

/// 保存する行範囲と、読込後に確定する置換範囲（0始まり、終端を含まない）。
pub struct PreparedLineUndo {
    range: Range<usize>,
    new_end: Option<usize>,
    snapshot: Snapshot,
    text: ByteText,
    header: usize,
    cursor: Pos,
}

impl Buffer {
    /// 最初の物理変更より前に行を保存する。Noneの終端はNativeのu_saveと同じく、
    /// 保存時の末尾ならEOF、それ以外は適用後の行数差で確定する。
    /// 予約を破棄しても、I/O失敗時と同じく空のundo headerは残る。
    pub fn prepare_line_undo(
        &mut self,
        range: Range<usize>,
        new_end: Option<usize>,
        cursor: Pos,
    ) -> PreparedLineUndo {
        assert!(range.start <= range.end && range.end <= self.line_count());
        assert!(new_end.is_none_or(|end| end >= range.start));
        if self.undo.open {
            let node = &self.undo.nodes[self.undo.current];
            assert!(
                node.forward.is_empty() && node.lines.is_empty(),
                "undo entry already changed"
            );
        }
        let text = if range.is_empty() {
            "".into()
        } else {
            let start = self.rope.line_to_byte(range.start);
            let end = if range.end == self.line_count() {
                self.len_bytes()
            } else {
                self.rope.line_to_byte(range.end) - 1
            };
            self.byte_text(start..end)
        };
        let snapshot = self.snapshot();
        self.save_undo_header(cursor);
        PreparedLineUndo {
            range,
            new_end,
            snapshot,
            text,
            header: self.undo.current,
            cursor,
        }
    }

    /// 読込と準備済み行操作を物理的に適用し、保存した行範囲だけをundoへ結ぶ。
    /// 各Transactionのundo_saveはContinueとする。物理変更通知は加工せず返す。
    /// 不正な後続編集や終端でも、本文・mark・版・既存履歴を変更しない。
    pub fn apply_with_line_undo(
        &mut self,
        saved: PreparedLineUndo,
        transactions: Vec<Transaction>,
    ) -> Vec<ChangeNotice> {
        assert_eq!(
            self.version(),
            saved.snapshot.version(),
            "stale saved lines"
        );
        assert!(
            self.snapshot().shares_text(&saved.snapshot),
            "different saved text"
        );
        assert_eq!(self.undo.current, saved.header, "different undo header");
        let node = &self.undo.nodes[saved.header];
        assert!(
            self.undo.open && node.forward.is_empty() && node.lines.is_empty(),
            "undo entry already changed"
        );
        assert!(
            transactions
                .iter()
                .all(|tx| tx.undo_save == UndoSave::Continue)
        );

        // Ropeと原byteは共有し、履歴を複製せずに全編集を検証する。
        let mut working = Self::from_snapshot(self.snapshot());
        working.version = self.version;
        working.marks = self.marks.clone();
        working.global_lines = self.global_lines.clone();
        working.visual_linewise = self.visual_linewise;
        working.last_change = self.last_change.clone();
        working.line_changes = self.line_changes;
        let notices: Vec<_> = transactions
            .into_iter()
            .map(|tx| working.apply(crate::apply::unrecorded(tx)))
            .collect();
        let end = saved.new_end.unwrap_or_else(|| {
            if saved.range.end == saved.snapshot.line_count() {
                working.line_count()
            } else {
                saved
                    .range
                    .end
                    .checked_add_signed(
                        working.line_count() as isize - saved.snapshot.line_count() as isize,
                    )
                    .expect("undo end before buffer")
            }
        });
        assert!(
            saved.range.start <= end && end <= working.line_count(),
            "undo end outside buffer"
        );
        let mut text = saved.text;
        let (start, finish) = if end < working.line_count() {
            if !saved.range.is_empty() {
                text.push('\n');
            }
            (
                working.rope.line_to_byte(saved.range.start),
                working.rope.line_to_byte(end),
            )
        } else if saved.range.start > 0 {
            if !saved.range.is_empty() {
                let mut prefixed = ByteText::from("\n");
                prefixed.push_text(&text);
                text = prefixed;
            }
            let start = if saved.range.start == working.line_count() {
                working.len_bytes()
            } else {
                working.rope.line_to_byte(saved.range.start) - 1
            };
            (start, working.len_bytes())
        } else {
            (0, working.len_bytes())
        };
        let restored_empty = saved.snapshot.is_empty_buffer()
            && working.len_bytes() - (finish - start) + text.len() == 0;
        let forward = Edit {
            range: start..start + text.len(),
            text: working.byte_text(start..finish),
        };
        let inverse = Edit {
            range: start..finish,
            text,
        };
        let history = ChangeNotice {
            version_before: saved.snapshot.version(),
            version_after: working.version(),
            edits: vec![forward],
            inverse: vec![inverse],
            cursor_before: saved.cursor,
            cursor_after: notices
                .last()
                .map_or(saved.cursor, |notice| notice.cursor_after),
        };
        let cursor = NativePos {
            line: saved.cursor.line,
            column: self
                .native_byte_column(saved.cursor)
                .expect("saved undo cursor"),
        };
        working.undo = std::mem::take(&mut self.undo);
        working.undo.record(
            &history,
            self.marks.clone(),
            vec![LineChange {
                at: saved.range.start,
                before: saved.range.len(),
                after: end - saved.range.start,
            }],
            (restored_empty, working.empty, cursor),
            working.visual_linewise,
            UndoSave::Continue,
        );
        // Nativeは保存時のEMPTYを、復元した本文も空のときだけ戻す。
        working.undo.nodes[saved.header].empty_before = restored_empty;
        *self = working;
        notices
    }
}
