use crate::line_edits::{BatchNotice, CursorLog, LineEdits, LineRow};
use crate::{
    Buffer, ByteText, Edit, JournalNotices, LineChanges, MarkPolicy, NativePos, Pos, Transaction,
    UndoSave, undo,
};
use std::sync::Arc;

/// One whole-line replacement for [`Buffer::apply_line_replacements`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineReplacement {
    pub line: usize,
    pub text: ByteText,
    pub cursor_before: Pos,
    pub cursor_after: Pos,
}

/// One row of [`Buffer::apply_line_texts`]: line `line` becomes the text from
/// the previous row's `end` (or the start) to `end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineTextRow {
    pub line: usize,
    pub end: usize,
    pub cursor_before: Pos,
    pub cursor_after: Pos,
}

/// A batch rebuilds the rope when it replaces at least one line in this many.
const REBUILD_SHARE: usize = 8;

/// Text a batch can write: no line break, raw byte or C1 control.
fn batchable_text(text: &str) -> bool {
    memchr::memchr(b'\n', text.as_bytes()).is_none()
        && (memchr::memchr(0xc2, text.as_bytes()).is_none()
            || ByteText::from(text).c1_controls().is_empty())
}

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
        let batched = self.batchable(undo_save, replacements.iter().map(|row| row.line))
            && replacements.iter().all(|replacement| {
                replacement.text.raw.is_empty() && batchable_text(replacement.text.as_str())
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
        self.apply_rows(
            replacements.len(),
            replacements.iter().map(|row| {
                (
                    row.line,
                    row.text.as_str(),
                    row.cursor_before,
                    row.cursor_after,
                )
            }),
            undo_save,
        );
    }

    /// [`Buffer::apply_line_replacements`] with the new lines' texts in one
    /// string, read through `rows`.
    pub fn apply_line_texts(
        &mut self,
        text: &str,
        rows: impl ExactSizeIterator<Item = LineTextRow> + Clone,
        undo_save: UndoSave,
    ) {
        let texts = || {
            rows.clone().scan(0, |start, row| {
                let row_text = &text[*start..row.end];
                *start = row.end;
                Some((row.line, row_text, row.cursor_before, row.cursor_after))
            })
        };
        if !(self.batchable(undo_save, rows.clone().map(|row| row.line)) && batchable_text(text)) {
            let replacements = texts()
                .map(
                    |(line, text, cursor_before, cursor_after)| LineReplacement {
                        line,
                        text: text.into(),
                        cursor_before,
                        cursor_after,
                    },
                )
                .collect();
            self.apply_line_replacements(replacements, undo_save);
            return;
        }
        self.apply_rows(rows.len(), texts(), undo_save);
    }

    /// Whether rows on `lines` can share one rope update.
    fn batchable(&self, undo_save: UndoSave, mut lines: impl Iterator<Item = usize>) -> bool {
        if !(matches!(undo_save, UndoSave::Save | UndoSave::Continue)
            && self.raw.is_empty()
            && self.c1_controls.is_empty())
        {
            return false;
        }
        let mut previous = None;
        lines.all(|line| {
            let ascending = previous.is_none_or(|previous| previous < line);
            previous = Some(line);
            ascending && line < self.line_count()
        })
    }

    /// The batch of `apply_line_replacements`: `count` rows of line, text
    /// and cursors that `batchable` accepts, with batchable texts.
    fn apply_rows<'t>(
        &mut self,
        count: usize,
        rows: impl Iterator<Item = (usize, &'t str, Pos, Pos)>,
        undo_save: UndoSave,
    ) {
        let Some(last_index) = count.checked_sub(1) else {
            return;
        };
        // Without raw bytes, native mark columns equal byte columns, and a
        // line-preserving Substitute edit moves no mark, jump or view line.
        let mut opening_marks = Some(self.marks.clone());
        let baseline = self
            .journal_notices
            .as_ref()
            .is_some_and(JournalNotices::is_empty)
            .then(|| self.snapshot());
        let before = self.rope.clone();
        let first_version = self.version;
        // When the batch touches a large share of the lines, every row but
        // the last streams into one new rope instead of a tree edit per row;
        // the last row stays an in-place edit so that `last_change` records
        // the text just before it.
        let rebuilt = last_index >= 64 && last_index * REBUILD_SHARE >= self.line_count();
        let mut source = rebuilt.then(|| LineStream::new(&before));
        let mut builder = rebuilt.then(TextBuilder::default);
        let mut recorded = Vec::with_capacity(count);
        let mut cursors = CursorLog::default();
        for (index, (line, text, cursor_before, cursor_after)) in rows.enumerate() {
            let cursor_native = NativePos {
                line: cursor_before.line,
                column: self.native_byte_column(cursor_before),
            };
            let old_len = match (&mut source, &mut builder) {
                (Some(stream), Some(builder)) if index < last_index => {
                    let start = stream.copy_to_line(line, builder);
                    builder.append(text);
                    stream.skip_line() - start
                }
                _ => {
                    if let (Some(stream), Some(mut builder)) = (source.take(), builder.take()) {
                        stream.copy_rest(&mut builder);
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
                    let chars = self.rope.byte_to_char(start)..self.rope.byte_to_char(end);
                    self.rope.remove(chars.clone());
                    self.rope.insert(chars.start, text);
                    end - start
                }
            };
            let version_before = self.version;
            self.version = version_before
                .checked_add(1)
                .expect("buffer version overflow");
            cursors.push(&recorded, line, cursor_before, cursor_after);
            recorded.push(LineRow {
                line,
                old_len,
                new_len: text.len(),
            });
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
            // The edits themselves are deferred below.
            self.undo.record_with(
                undo::Record {
                    version_before,
                    version_after: self.version,
                    cursor_before,
                    cursor_after,
                },
                None,
                // Only the call that opens an undo entry reads the marks.
                opening_marks.take().unwrap_or_default(),
                [undo::LineChange {
                    at: line,
                    before: 1,
                    after: 1,
                }],
                (before_empty, false, cursor_native),
                self.visual_linewise,
                undo_save,
            );
            if index == 0 {
                self.undo.reserve(last_index);
            }
        }
        let edits = LineEdits::new(
            before,
            self.rope.clone(),
            Arc::new(recorded),
            cursors.finish(),
        );
        self.undo.defer(edits.clone());
        if let Some(journal) = &mut self.journal_notices {
            journal.push_lines(baseline, first_version, edits);
        }
    }
}

impl Buffer {
    /// Replay a line batch's undo entry without recording it: what
    /// [`Buffer::apply`] does for an unrecorded transaction of the batch's
    /// edits (backwards: their inverses in reverse order), except that marks,
    /// jumps and views are left to the caller, as history replay sets them.
    /// The text is the batch's `after` (backwards: `before`) and has no raw
    /// bytes or C1 controls; `empty` is what the caller sets afterwards and
    /// the journal records.
    pub(crate) fn replay_line_batch(
        &mut self,
        edits: LineEdits,
        backwards: bool,
        cursor_before: Pos,
        cursor_after: Pos,
        empty: bool,
    ) -> BatchNotice {
        debug_assert!(self.raw.is_empty() && self.c1_controls.is_empty());
        let rows = edits.rows();
        let first = rows.first().expect("line batch row").line;
        let baseline = self
            .journal_notices
            .as_ref()
            .is_some_and(JournalNotices::is_empty)
            .then(|| self.snapshot());
        let version_after = self
            .version
            .checked_add(1)
            .expect("buffer version overflow");
        // Every row starts its line, so the earliest edit starts the first
        // row's line, whose start no other row moves.
        let from = Pos {
            line: first,
            byte: self
                .line_content(first)
                .expect("changed line")
                .previous_boundary(0)
                .unwrap_or(0),
        };
        self.last_change = Some((self.snapshot(), from));
        let mut record = |row: &LineRow| {
            let later = LineChanges {
                first: row.line,
                end: row.line + 1,
                line_delta: 0,
            };
            LineChanges::merge_into(&mut self.line_changes, later);
            self.anchor.record(later);
        };
        if backwards {
            rows.iter().rev().for_each(&mut record);
        } else {
            rows.iter().for_each(&mut record);
        }
        let notice = BatchNotice {
            version_before: self.version,
            version_after,
            cursor_before,
            cursor_after,
            backwards,
            edits,
        };
        self.rope = if backwards {
            notice.edits.before().clone()
        } else {
            notice.edits.after().clone()
        };
        self.empty = false;
        self.line_views.take();
        self.version = version_after;
        if let Some(journal) = &mut self.journal_notices {
            journal.push_batch(baseline, notice.clone(), empty);
        }
        notice
    }
}

/// A rope builder fed in pieces of about `PIECE` bytes, as its appends cost
/// much more per call than per byte.
#[derive(Default)]
struct TextBuilder {
    builder: ropey::RopeBuilder,
    pending: String,
}

impl TextBuilder {
    const PIECE: usize = 1 << 16;

    fn append(&mut self, text: &str) {
        if self.pending.capacity() == 0 {
            self.pending.reserve(Self::PIECE);
        }
        self.pending.push_str(text);
        if self.pending.len() >= Self::PIECE {
            self.builder.append(&self.pending);
            self.pending.clear();
        }
    }

    fn finish(mut self) -> ropey::Rope {
        self.builder.append(&self.pending);
        self.builder.finish()
    }
}

/// Reads a rope front to back by lines, copying what it passes over.
struct LineStream<'a> {
    chunks: ropey::iter::Chunks<'a>,
    chunk: &'a str,
    /// Offset of the read position in `chunk`.
    at: usize,
    /// Byte and line of the read position in the rope.
    byte: usize,
    line: usize,
}

impl<'a> LineStream<'a> {
    fn new(rope: &'a ropey::Rope) -> Self {
        let mut chunks = rope.chunks();
        let chunk = chunks.next().unwrap_or("");
        Self {
            chunks,
            chunk,
            at: 0,
            byte: 0,
            line: 0,
        }
    }

    fn next_chunk(&mut self) -> bool {
        self.byte += self.chunk.len() - self.at;
        self.at = 0;
        match self.chunks.next() {
            Some(chunk) => {
                self.chunk = chunk;
                true
            }
            None => {
                self.chunk = "";
                false
            }
        }
    }

    /// Copy everything up to the start of `line` (at or after the read
    /// position's line) into `builder`; returns that line's start byte.
    fn copy_to_line(&mut self, line: usize, builder: &mut TextBuilder) -> usize {
        while self.line < line {
            let rest = &self.chunk[self.at..];
            let mut taken = 0;
            while self.line < line {
                match memchr::memchr(b'\n', &rest.as_bytes()[taken..]) {
                    Some(newline) => {
                        taken += newline + 1;
                        self.line += 1;
                    }
                    None => {
                        taken = rest.len();
                        break;
                    }
                }
            }
            if taken > 0 {
                builder.append(&rest[..taken]);
            }
            if taken == rest.len() {
                if !self.next_chunk() {
                    assert_eq!(self.line, line, "line past the end");
                }
            } else {
                self.at += taken;
                self.byte += taken;
            }
        }
        self.byte
    }

    /// Skip the read position's line content without its line break;
    /// returns the byte just after it.
    fn skip_line(&mut self) -> usize {
        loop {
            let rest = &self.chunk[self.at..];
            if let Some(newline) = memchr::memchr(b'\n', rest.as_bytes()) {
                self.at += newline;
                self.byte += newline;
                return self.byte;
            }
            if !self.next_chunk() {
                return self.byte;
            }
        }
    }

    fn copy_rest(mut self, builder: &mut TextBuilder) {
        loop {
            let rest = &self.chunk[self.at..];
            if !rest.is_empty() {
                builder.append(rest);
            }
            if !self.next_chunk() {
                return;
            }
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
        // Compare built edits on a copy: the buffer keeps a batch's edits
        // deferred, so that its later undo and redo replay the batch.
        let mut undo = buffer.undo.clone();
        undo.materialize_all();
        format!(
            "{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}",
            buffer.snapshot().text(),
            buffer.version,
            buffer.marks,
            buffer.empty,
            undo,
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
        for case in 0..800 {
            // Every third case is long enough for the batch to rebuild the
            // rope (a share of at least 1/REBUILD_SHARE and over 64 rows).
            let count = if case % 5 == 0 {
                1
            } else if case % 3 == 0 {
                130 + random.below(if case % 2 == 0 { 300 } else { 4000 })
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
            // Cursors at random, at each line's start, before at one shared
            // position, or one of those rules broken by one row.
            let scheme = random.below(4);
            let rule = random.below(2);
            let broken = random.below(lines.len().max(1));
            let batch: Vec<_> = lines
                .iter()
                .enumerate()
                .map(|(index, &line)| {
                    let start = Pos { line, byte: 0 };
                    let other = Pos {
                        line: random.below(count),
                        byte: 0,
                    };
                    let (cursor_before, cursor_after) = match scheme {
                        0 => ([cursor, start][random.below(2)], other),
                        _ if scheme == 3 && index == broken => {
                            [(other, start), (start, other), (cursor, other)][random.below(3)]
                        }
                        1 => (start, start),
                        _ => ([cursor, start][rule], start),
                    };
                    LineReplacement {
                        line,
                        text: ByteText::from_bytes(replacements[random.below(replacement_choices)]),
                        cursor_before,
                        cursor_after,
                    }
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
            if random.below(2) == 0 && batch.iter().all(|row| !row.text.has_raw_bytes()) {
                let mut text = String::new();
                let rows: Vec<_> = batch
                    .iter()
                    .map(|row| {
                        text.push_str(row.text.as_str());
                        super::LineTextRow {
                            line: row.line,
                            end: text.len(),
                            cursor_before: row.cursor_before,
                            cursor_after: row.cursor_after,
                        }
                    })
                    .collect();
                actual.apply_line_texts(&text, rows.into_iter(), save);
            } else {
                actual.apply_line_replacements(batch, save);
            }
            // Read the history while the batch's edits may still be deferred:
            // record into the same entry, or undo and redo it at once.
            match random.below(3) {
                1 => {
                    for buffer in [&mut expected, &mut actual] {
                        buffer.apply(Transaction {
                            edits: vec![Edit {
                                range: 0..0,
                                text: "f".into(),
                            }],
                            mark_policy: MarkPolicy::Text,
                            undo_save: UndoSave::Continue,
                            cursor_before: Pos::default(),
                            cursor_after: Pos::default(),
                        });
                    }
                }
                2 => {
                    let undone = (
                        expected.undo().map(|c| format!("{:?}", c.notice())),
                        actual.undo().map(|c| format!("{:?}", c.notice())),
                    );
                    assert_eq!(undone.0, undone.1, "case {case} early undo");
                    let redone = (
                        expected.redo().map(|c| format!("{:?}", c.notice())),
                        actual.redo().map(|c| format!("{:?}", c.notice())),
                    );
                    assert_eq!(redone.0, redone.1, "case {case} early redo");
                }
                _ => {}
            }
            let (expected_state, actual_state) = (state(&mut expected), state(&mut actual));
            assert_eq!(expected_state, actual_state, "case {case}: {text:?}");
            // Undo and redo the same history entry.
            let undone = (
                expected.undo().map(|c| format!("{:?}", c.notice())),
                actual.undo().map(|c| format!("{:?}", c.notice())),
            );
            assert_eq!(undone.0, undone.1, "case {case}");
            assert_eq!(state(&mut expected), state(&mut actual), "case {case} undo");
            let redone = (
                expected.redo().map(|c| format!("{:?}", c.notice())),
                actual.redo().map(|c| format!("{:?}", c.notice())),
            );
            assert_eq!(redone.0, redone.1, "case {case}");
            assert_eq!(state(&mut expected), state(&mut actual), "case {case} redo");
        }
    }
}
