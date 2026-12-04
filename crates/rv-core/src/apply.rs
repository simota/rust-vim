use super::*;
mod line_batch;
pub use line_batch::LineReplacement;

/// Core内部の履歴再生・準備済み行操作にだけ使う履歴指定。
/// 公開APIからは生成できず、通常のTransactionでは既存のUndoSaveを使う。
///
/// 型の参照は可能だが、値の生成はCore内へ限定する。
/// ```
/// let _: Option<rv_core::Unrecorded> = None;
/// ```
/// ```compile_fail
/// let _ = rv_core::Unrecorded { private: () };
/// ```
/// ```compile_fail
/// let _ = rv_core::apply::unrecorded;
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unrecorded {
    private: (),
}

pub(super) fn unrecorded(mut tx: Transaction) -> Transaction {
    tx.undo_save = UndoSave::Unrecorded(Unrecorded { private: () });
    tx
}

impl Buffer {
    pub(super) fn adjust_tracked_lines(&mut self, changes: &[undo::LineChange]) {
        for change in changes
            .iter()
            .filter(|change| change.before != change.after)
        {
            for position in &mut self.jump_positions {
                if position.line >= change.at + change.before {
                    position.line = position.line - change.before + change.after;
                } else if position.line >= change.at {
                    position.line = change.at;
                }
            }
            for view in &mut self.view_positions {
                let end = change.at + change.before;
                let previous = change.at.saturating_sub(1);
                if view.cursor.line >= end {
                    view.cursor.line = view.cursor.line - change.before + change.after;
                } else if view.cursor.line >= change.at {
                    view.cursor = NativePos {
                        line: previous,
                        column: 0,
                    };
                }
                if view.topline >= end {
                    view.topline = view.topline - change.before + change.after;
                } else if view.topline >= change.at {
                    view.topline = previous;
                    view.topline_removed = true;
                }
            }
        }
    }

    /// Release the text and undo nodes while retaining marks and undo sequence counters.
    pub fn unload_text(&mut self) {
        self.apply(Transaction {
            edits: vec![Edit {
                range: 0..self.len_bytes(),
                text: ByteText::default(),
            }],
            mark_policy: MarkPolicy::Reload { empty: true },
            undo_save: UndoSave::Reset,
            cursor_before: Pos::default(),
            cursor_after: Pos::default(),
        });
        self.last_change = None;
        self.line_changes = None;
        self.anchor.lines = None;
        self.anchor.reset = true;
    }

    /// 不正なUTF-8境界や範囲は内部の呼び出し側のバグとしてpanicする。
    /// 検証途中で失敗してもバッファの内容とversionは変更しない。
    pub fn apply(&mut self, tx: Transaction) -> ChangeNotice {
        if matches!(tx.undo_save, UndoSave::Unrecorded(_)) {
            return self.apply_raw(tx).0;
        }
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
        let record_journal = !matches!(tx.mark_policy, MarkPolicy::Reload { .. });
        let baseline = (record_journal && self.journal_notices.as_ref().is_some_and(Vec::is_empty))
            .then(|| self.snapshot());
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
            if tx.mark_policy == MarkPolicy::Join {
                for position in self
                    .jump_positions
                    .iter_mut()
                    .chain(self.view_positions.iter_mut().map(|view| &mut view.cursor))
                {
                    if position.line == last {
                        position.line = first;
                        position.column = start_column
                            + (position.column + edit.text.len() - edit.text.raw.len())
                                .saturating_sub(end_column);
                    } else if position.line > last {
                        position.line -= 1;
                    }
                }
                for view in &mut self.view_positions {
                    if view.topline >= last {
                        view.topline -= 1;
                        view.topline_removed |= view.topline == first;
                    }
                }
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
                    MarkPolicy::InsertWrap if inserted != 0 => {
                        debug_assert_eq!(first, last);
                        debug_assert_eq!(inserted, 1);
                        if pos.line == first && pos.byte >= end_column {
                            pos.line += 1;
                            pos.byte = pos.byte - end_column
                                + edit.text.native_offset(edit.text.len())
                                - 1;
                        } else if pos.line > first {
                            pos.line += 1;
                        }
                    }
                    MarkPolicy::Linewise { .. }
                    | MarkPolicy::Filter { .. }
                    | MarkPolicy::SubstituteInsert { .. }
                    | MarkPolicy::Move { .. }
                    | MarkPolicy::MoveInsert { .. }
                    | MarkPolicy::InsertWrap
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
            (raw, c1_controls) = replace_edit_text(&mut rope, raw, c1_controls, edit, start..end);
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
            ..
        } = tx.mark_policy
        {
            let filter = matches!(tx.mark_policy, MarkPolicy::Filter { .. });
            let keep_filter_marks = matches!(
                tx.mark_policy,
                MarkPolicy::Filter {
                    keep_marks: true,
                    ..
                }
            );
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
                    if keep_filter_marks && pos.line < at + inserted {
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
            let move_line = |line| {
                if (first..end).contains(&line) {
                    target + line - first
                } else if destination < first && (destination..first).contains(&line) {
                    line + count
                } else if destination > end && (end..destination).contains(&line) {
                    line - count
                } else {
                    line
                }
            };
            for (name, pos) in &mut marks {
                if *name == '"' && *pos == Pos::default() {
                    continue;
                }
                pos.line = move_line(pos.line);
            }
            for position in &mut self.jump_positions {
                position.line = move_line(position.line);
            }
            for view in &mut self.view_positions {
                view.cursor.line = move_line(view.cursor.line);
                view.topline = move_line(view.topline);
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
        match tx.mark_policy {
            MarkPolicy::Reload { .. }
            | MarkPolicy::Move { .. }
            | MarkPolicy::MoveInsert { .. }
            | MarkPolicy::Join => {}
            MarkPolicy::SubstituteInsert { at, inserted } => {
                for position in &mut self.jump_positions {
                    if position.line > at {
                        position.line += inserted;
                    }
                }
                for view in &mut self.view_positions {
                    if view.cursor.line > at {
                        view.cursor.line += inserted;
                    }
                    if view.topline > at {
                        view.topline += inserted;
                    }
                }
            }
            _ => self.adjust_tracked_lines(&lines),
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
        } else if matches!(tx.mark_policy, MarkPolicy::Linewise { at: 0, deleted, inserted: 0 } | MarkPolicy::Filter { at: 0, deleted, inserted: 0, .. } if deleted == self.line_count())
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
            self.anchor.record(later);
            if later.line_delta != 0
                && !matches!(tx.mark_policy, MarkPolicy::Reload { .. })
                && let Some(ordered) = &mut self.structural_changes
            {
                ordered.push(later);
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
        if record_journal && let Some(journal) = &mut self.journal_notices {
            journal.push(JournalNotice {
                baseline,
                notice: notice.clone(),
                empty,
            });
        }
        (notice, lines)
    }
}

impl Snapshot {
    /// Replay a batch of persisted edits on a clone of the original text.
    /// A malformed edit leaves this snapshot intact.
    pub fn replay_edits(&mut self, edits: &[Edit], empty: bool) -> bool {
        let mut rope = self.rope.clone();
        let mut raw = (*self.raw).clone();
        let mut c1_controls = (*self.c1_controls).clone();
        for edit in edits {
            if edit.range.start > edit.range.end || edit.range.end > rope.len_bytes() {
                return false;
            }
            let start = rope.byte_to_char(edit.range.start);
            let end = rope.byte_to_char(edit.range.end);
            if rope.char_to_byte(start) != edit.range.start
                || rope.char_to_byte(end) != edit.range.end
            {
                return false;
            }
            let (new_raw, new_c1) =
                replace_edit_text(&mut rope, raw, c1_controls, edit, start..end);
            raw = new_raw;
            c1_controls = new_c1;
        }
        if empty && rope.len_bytes() != 0 {
            return false;
        }
        self.rope = rope;
        self.raw = Arc::new(raw);
        self.c1_controls = Arc::new(c1_controls);
        self.empty = empty;
        true
    }
}

fn replace_edit_text(
    rope: &mut crate::Rope,
    raw: std::collections::BTreeSet<usize>,
    c1_controls: std::collections::BTreeSet<usize>,
    edit: &Edit,
    chars: std::ops::Range<usize>,
) -> (
    std::collections::BTreeSet<usize>,
    std::collections::BTreeSet<usize>,
) {
    let relocate = |at| {
        if at < edit.range.start {
            Some(at)
        } else if at >= edit.range.end {
            Some(at - edit.range.len() + edit.text.len())
        } else {
            None
        }
    };
    let raw = raw
        .into_iter()
        .filter_map(relocate)
        .chain(edit.text.raw.iter().map(|at| at + edit.range.start))
        .collect();
    let c1_controls = c1_controls
        .into_iter()
        .filter_map(relocate)
        .chain(
            edit.text
                .c1_controls()
                .into_iter()
                .map(|at| at + edit.range.start),
        )
        .collect();
    rope.remove(chars.clone());
    rope.insert(chars.start, edit.text.as_str());
    (raw, c1_controls)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_physical_change_does_not_record_a_history_entry() {
        let mut buffer = Buffer::new("abc".into());
        let transaction = |range, text: &str| Transaction {
            edits: vec![Edit {
                range,
                text: text.into(),
            }],
            mark_policy: MarkPolicy::Text,
            undo_save: UndoSave::Save,
            cursor_before: Pos::default(),
            cursor_after: Pos::default(),
        };
        buffer.apply(transaction(0..1, "X"));
        buffer.close_undo_group();
        let history = buffer.undo_branches();
        let state = buffer.state_version();
        let notice = buffer.apply(unrecorded(transaction(1..2, "Y")));
        assert_eq!(buffer.text(), "XYc");
        assert_eq!((notice.version_before, notice.version_after), (1, 2));
        assert_eq!(notice.inverse, transaction(1..2, "b").edits);
        assert_eq!(buffer.undo_branches(), history);
        assert_eq!(buffer.undo_sequence(), 1);
        assert_eq!(buffer.state_version(), state);
        assert_eq!(buffer.version(), 2);
    }

    fn insert(at: usize, text: &str) -> Transaction {
        Transaction {
            edits: vec![Edit {
                range: at..at,
                text: text.into(),
            }],
            mark_policy: MarkPolicy::Text,
            undo_save: UndoSave::Save,
            cursor_before: Pos::default(),
            cursor_after: Pos::default(),
        }
    }

    #[test]
    fn anchor_changes_accumulate_line_edits_independently_of_rendering() {
        let mut buffer = Buffer::new("a\nb\nc\n".into());
        let start = buffer.take_anchor_changes();
        assert_eq!(
            (start.from, start.to, start.lines, start.reset),
            (0, 0, None, false)
        );
        buffer.apply(insert(0, "new\n"));
        buffer.close_undo_group();
        // Rendering consumes its own record without disturbing this one.
        assert!(buffer.take_line_changes().is_some());
        let changes = buffer.take_anchor_changes();
        assert_eq!(
            (changes.instance, changes.from, changes.to),
            (start.instance, 0, 1)
        );
        let lines = changes.lines.expect("line edit");
        // Old lines 1 and 2 moved down; line 0 counts as edited because the
        // insertion touched it.
        assert_eq!(lines.map_unchanged(1, 2), Some((2, 3)));
        assert_eq!(lines.map_unchanged(0, 0), None);

        buffer.undo().expect("undo");
        let undone = buffer.take_anchor_changes();
        assert_eq!(undone.from, 1);
        assert_eq!(
            undone.lines.and_then(|lines| lines.map_unchanged(3, 3)),
            Some((2, 2))
        );
        assert!(!undone.reset);

        buffer.unload_text();
        assert!(buffer.take_anchor_changes().reset);
        assert!(!buffer.take_anchor_changes().reset, "reported once");
        assert_ne!(
            Buffer::from_snapshot(buffer.snapshot())
                .take_anchor_changes()
                .instance,
            start.instance,
            "a buffer built from a snapshot has its own history"
        );
    }

    #[test]
    fn edited_lines_cannot_be_carried() {
        // Line 1 was replaced by two lines.
        let changes = LineChanges {
            first: 1,
            end: 3,
            line_delta: 1,
        };
        assert_eq!(changes.map_unchanged(0, 0), Some((0, 0)));
        assert_eq!(changes.map_unchanged(1, 1), None);
        assert_eq!(changes.map_unchanged(0, 1), None, "a span into the edit");
        assert_eq!(changes.map_unchanged(2, 4), Some((3, 5)));
        // Two lines were deleted at line 1.
        let deleted = LineChanges {
            first: 1,
            end: 1,
            line_delta: -2,
        };
        assert_eq!(deleted.map_unchanged(2, 2), None);
        assert_eq!(deleted.map_unchanged(3, 3), Some((1, 1)));
    }
}
