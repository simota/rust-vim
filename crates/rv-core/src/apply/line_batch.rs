use crate::{
    Buffer, ByteText, ChangeNotice, Edit, JournalNotice, LineChanges, MarkPolicy, NativePos, Pos,
    Transaction, UndoSave, undo,
};

/// One whole-line replacement for [`Buffer::apply_line_replacements`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineReplacement {
    pub line: usize,
    pub text: ByteText,
    pub cursor_before: Pos,
    pub cursor_after: Pos,
}

/// A batch rebuilds the rope when it replaces at least one line in this many.
const REBUILD_SHARE: usize = 8;

impl Buffer {
    /// Replace whole lines, each as its own `MarkPolicy::Substitute`
    /// transaction in the given order, with its own cursors and `undo_save`.
    ///
    /// Text, marks, undo history, journal notices, versions and change
    /// records are the same as applying those transactions one by one with
    /// [`Buffer::apply`]. When no replacement adds or removes a line and the
    /// buffer has no raw bytes or C1 controls, the replacements share one
    /// rope update instead of a snapshot and full lookups per line.
    pub fn apply_line_replacements(
        &mut self,
        replacements: Vec<LineReplacement>,
        undo_save: UndoSave,
    ) {
        let batched = matches!(undo_save, UndoSave::Save | UndoSave::Continue)
            && self.raw.is_empty()
            && self.c1_controls.is_empty()
            && replacements
                .windows(2)
                .all(|pair| pair[0].line < pair[1].line)
            && replacements
                .last()
                .is_none_or(|last| last.line < self.line_count())
            && replacements.iter().all(|replacement| {
                replacement.text.raw.is_empty()
                    && !replacement.text.as_str().contains('\n')
                    && replacement.text.c1_controls().is_empty()
            });
        if !batched {
            for replacement in replacements {
                let start = self
                    .pos_to_byte(Pos {
                        line: replacement.line,
                        byte: 0,
                    })
                    .expect("replaced line");
                let end = start
                    + self
                        .line_content(replacement.line)
                        .expect("replaced line")
                        .len_bytes();
                self.apply(Transaction {
                    edits: vec![Edit {
                        range: start..end,
                        text: replacement.text,
                    }],
                    mark_policy: MarkPolicy::Substitute,
                    undo_save,
                    cursor_before: replacement.cursor_before,
                    cursor_after: replacement.cursor_after,
                });
            }
            return;
        }
        let Some(last_index) = replacements.len().checked_sub(1) else {
            return;
        };
        // Without raw bytes, native mark columns equal byte columns, and a
        // line-preserving Substitute edit moves no mark, jump or view line.
        let mut opening_marks = Some(self.marks.clone());
        let mut baseline = self
            .journal_notices
            .as_ref()
            .is_some_and(Vec::is_empty)
            .then(|| self.snapshot());
        // When the batch touches a large share of the lines, every row but
        // the last streams into one new rope instead of a tree edit per row;
        // the last row stays an in-place edit so that `last_change` records
        // the text just before it.
        let rebuilt = last_index >= 64 && last_index * REBUILD_SHARE >= self.line_count();
        let source = rebuilt.then(|| self.rope.clone());
        let mut builder = rebuilt.then(ropey::RopeBuilder::new);
        // Bytes of `source` already streamed, and how far the rows written so
        // far moved the rest of the text.
        let mut copied = 0;
        let mut shift = 0isize;
        for (index, replacement) in replacements.into_iter().enumerate() {
            let line = replacement.line;
            let inserted = replacement.text.len();
            let cursor_before = replacement.cursor_before;
            let cursor_native = NativePos {
                line: cursor_before.line,
                column: self.native_byte_column(cursor_before),
            };
            let (start, end, old) = match (&source, &mut builder) {
                (Some(source), Some(builder)) if index < last_index => {
                    let start = source.line_to_byte(line);
                    let end = if line + 1 < source.len_lines() {
                        source.line_to_byte(line + 1) - 1
                    } else {
                        source.len_bytes()
                    };
                    for chunk in source.byte_slice(copied..start).chunks() {
                        builder.append(chunk);
                    }
                    builder.append(replacement.text.as_str());
                    copied = end;
                    let old = source.byte_slice(start..end).to_string();
                    let moved = |byte: usize| byte.strict_add_signed(shift);
                    let range = (moved(start), moved(end));
                    shift += inserted as isize - (end - start) as isize;
                    (range.0, range.1, old)
                }
                _ => {
                    if let (Some(source), Some(builder)) = (source.as_ref(), builder.take()) {
                        let mut builder = builder;
                        for chunk in source.byte_slice(copied..).chunks() {
                            builder.append(chunk);
                        }
                        self.rope = builder.finish();
                    }
                    let start = self.rope.line_to_byte(line);
                    let end = if line + 1 < self.rope.len_lines() {
                        self.rope.line_to_byte(line + 1) - 1
                    } else {
                        self.rope.len_bytes()
                    };
                    if index == last_index {
                        self.last_change = Some((self.snapshot(), Pos { line, byte: 0 }));
                    }
                    let old = self.rope.byte_slice(start..end).to_string();
                    let chars = self.rope.byte_to_char(start)..self.rope.byte_to_char(end);
                    self.rope.remove(chars.clone());
                    self.rope.insert(chars.start, replacement.text.as_str());
                    (start, end, old)
                }
            };
            let version_before = self.version;
            self.version = version_before
                .checked_add(1)
                .expect("buffer version overflow");
            let notice = ChangeNotice {
                version_before,
                version_after: self.version,
                edits: vec![Edit {
                    range: start..end,
                    text: ByteText {
                        utf8: replacement.text.utf8,
                        raw: Default::default(),
                    },
                }],
                inverse: vec![Edit {
                    range: start..start + inserted,
                    text: ByteText {
                        utf8: old,
                        raw: Default::default(),
                    },
                }],
                cursor_before,
                cursor_after: replacement.cursor_after,
            };
            let later = LineChanges {
                first: line,
                end: line + 1,
                line_delta: 0,
            };
            if let Some(region) = self.line_changes.as_mut() {
                region.merge(later);
            } else {
                self.line_changes = Some(later);
            }
            self.anchor.record(later);
            self.line_views.take();
            let before_empty = self.empty;
            self.empty = false;
            if let Some(journal) = &mut self.journal_notices {
                journal.push(JournalNotice {
                    baseline: baseline.take(),
                    notice: notice.clone(),
                    empty: false,
                });
            }
            self.undo.record(
                &notice,
                // Only the call that opens an undo entry reads the marks.
                opening_marks.take().unwrap_or_default(),
                vec![undo::LineChange {
                    at: line,
                    before: 1,
                    after: 1,
                }],
                (before_empty, false, cursor_native),
                self.visual_linewise,
                undo_save,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LineReplacement;
    use crate::{Buffer, ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};

    struct Random(u64);
    impl Random {
        fn below(&mut self, limit: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % limit as u64) as usize
        }
    }

    fn buffer(text: &[u8], journal: bool, marks: &[(char, Pos)]) -> Buffer {
        let mut buffer = Buffer::with_empty_buffer(ByteText::from_bytes(text), text.is_empty());
        for &(name, pos) in marks {
            buffer.set_mark(name, pos);
        }
        buffer.set_journal_recording(journal);
        buffer
    }

    /// Everything a sequence of transactions leaves behind, in comparable form.
    fn state(buffer: &mut Buffer) -> String {
        let journal: Vec<_> = buffer
            .take_journal_notices()
            .into_iter()
            .map(|entry| {
                (
                    entry
                        .baseline
                        .map(|snapshot| (snapshot.version(), snapshot.text())),
                    entry.notice,
                    entry.empty,
                )
            })
            .collect();
        let anchor = buffer.take_anchor_changes();
        let last_change = buffer
            .last_change
            .as_ref()
            .map(|(snapshot, from)| (snapshot.version(), snapshot.text(), *from));
        let line_changes = buffer.take_line_changes();
        format!(
            "{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}",
            buffer.snapshot().text(),
            buffer.version,
            buffer.marks,
            buffer.empty,
            buffer.undo,
            journal,
            line_changes,
            (anchor.from, anchor.to, anchor.lines, anchor.reset),
            last_change,
            buffer.raw,
            buffer.c1_controls,
        )
    }

    #[test]
    fn batched_replacements_match_one_transaction_per_line() {
        let pieces: [&[u8]; 9] = [
            b"",
            b"a",
            b"abc",
            b"\xe3\x81\x82x",
            b"e\xcc\x81",
            b"\t ",
            b"\xc2\x85",
            b"\xff",
            b"zz",
        ];
        let replacements: [&[u8]; 7] = [
            b"",
            b"q",
            b"QQQQ",
            b"\xe6\xbc\xa2",
            b"a\nb",
            b"\xc2\x90",
            b"\xfe",
        ];
        let mut random = Random(0x1234_5678_9abc_def1);
        for case in 0..400 {
            // Every third case is long enough for the batch to rebuild the
            // rope (a share of at least 1/REBUILD_SHARE and over 64 rows).
            let count = if case % 5 == 0 {
                1
            } else if case % 3 == 0 {
                130 + random.below(300)
            } else {
                1 + random.below(8)
            };
            // Long cases keep to text the batch accepts (the leading pieces),
            // or a single raw byte would send them down the fallback.
            let long = count >= 130;
            let piece_choices = if long { 6 } else { pieces.len() };
            let replacement_choices = if long { 4 } else { replacements.len() };
            let mut text = Vec::new();
            for line in 0..count {
                if line > 0 {
                    text.push(b'\n');
                }
                if case % 5 != 0 {
                    text.extend_from_slice(pieces[random.below(piece_choices)]);
                }
            }
            let journal = random.below(2) == 0;
            let mark_names = ['a', 'b', '<', '>', 'A', '"'];
            let marks: Vec<_> = (0..random.below(4))
                .map(|_| {
                    let line = random.below(count);
                    (
                        mark_names[random.below(mark_names.len())],
                        Pos { line, byte: 0 },
                    )
                })
                .collect();
            let mut lines: Vec<usize> = (0..count).filter(|_| random.below(2) == 0).collect();
            lines.dedup();
            let save = [UndoSave::Save, UndoSave::Continue][random.below(2)];
            let cursor = Pos {
                line: random.below(count),
                byte: 0,
            };
            let batch: Vec<_> = lines
                .iter()
                .map(|&line| LineReplacement {
                    line,
                    text: ByteText::from_bytes(replacements[random.below(replacement_choices)]),
                    cursor_before: [cursor, Pos { line, byte: 0 }][random.below(2)],
                    cursor_after: Pos {
                        line: random.below(count),
                        byte: 0,
                    },
                })
                .collect();
            // Start from an open or closed undo entry and an earlier change.
            let prior = random.below(3);
            let prepare = |buffer: &mut Buffer| {
                if prior > 0 {
                    buffer.apply(Transaction {
                        edits: vec![Edit {
                            range: 0..0,
                            text: "p".into(),
                        }],
                        mark_policy: MarkPolicy::Text,
                        undo_save: UndoSave::Save,
                        cursor_before: Pos::default(),
                        cursor_after: Pos::default(),
                    });
                }
                if prior == 2 {
                    buffer.close_undo_group();
                }
            };
            let mut expected = buffer(&text, journal, &marks);
            prepare(&mut expected);
            let has_newline = batch.iter().any(|r| r.text.as_str().contains('\n'));
            let mut added = 0;
            for replacement in batch.clone() {
                let line = replacement.line + added;
                let start = expected.pos_to_byte(Pos { line, byte: 0 }).unwrap();
                let end = start + expected.line_content(line).unwrap().len_bytes();
                added += replacement.text.as_str().matches('\n').count();
                expected.apply(Transaction {
                    edits: vec![Edit {
                        range: start..end,
                        text: replacement.text,
                    }],
                    mark_policy: MarkPolicy::Substitute,
                    undo_save: save,
                    cursor_before: replacement.cursor_before,
                    cursor_after: replacement.cursor_after,
                });
            }
            if has_newline {
                // Line numbers move after an inserted line, so the batch API
                // is only given replacements that keep the line count.
                continue;
            }
            let mut actual = buffer(&text, journal, &marks);
            prepare(&mut actual);
            actual.apply_line_replacements(batch, save);
            let (expected_state, actual_state) = (state(&mut expected), state(&mut actual));
            assert_eq!(expected_state, actual_state, "case {case}: {text:?}");
            // Undo and redo the same history entry.
            let undone = (
                expected.undo().map(|c| format!("{:?}", c.notice)),
                actual.undo().map(|c| format!("{:?}", c.notice)),
            );
            assert_eq!(undone.0, undone.1, "case {case}");
            assert_eq!(state(&mut expected), state(&mut actual), "case {case} undo");
            let redone = (
                expected.redo().map(|c| format!("{:?}", c.notice)),
                actual.redo().map(|c| format!("{:?}", c.notice)),
            );
            assert_eq!(redone.0, redone.1, "case {case}");
            assert_eq!(state(&mut expected), state(&mut actual), "case {case} redo");
        }
    }
}
