use crate::apply::{is_unset_last_position, survives_line_deletion};
use crate::line_deletions::{Deferred, DeletedRow, DeletionKind, LineDeletions};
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

/// One deletion for [`Buffer::delete_lines`]: line `line` of the text the
/// earlier deletions left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineDeletion {
    pub line: usize,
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
        let edits = Deferred::Lines(edits);
        self.undo.defer(edits.clone());
        if let Some(journal) = &mut self.journal_notices {
            journal.push_lines(baseline, first_version, edits);
        }
    }
}

impl Buffer {
    /// Delete one line per row, each as its own transaction in the given
    /// order with `MarkPolicy::Linewise { at: line, deleted: 1, inserted: 0 }`,
    /// its own cursors and `undo_save`: the line and its line break, or for
    /// the last line the line break before it, or the only line's text.
    ///
    /// Text, marks, tracked positions, undo history, journal notices,
    /// versions and change records are the same as applying those
    /// transactions one by one with [`Buffer::apply`]. When each row's line
    /// is at or after the previous row's and the buffer has no raw bytes, C1
    /// controls or :global marks, the deletions share one rope update.
    pub fn delete_lines(&mut self, rows: Vec<LineDeletion>, undo_save: UndoSave) {
        let mut count = self.line_count();
        let mut previous = 0;
        let batched = matches!(undo_save, UndoSave::Save | UndoSave::Continue)
            && self.raw.is_empty()
            && self.c1_controls.is_empty()
            && self.global_lines.is_empty()
            && rows.iter().all(|row| {
                let valid = row.line >= previous && row.line < count;
                previous = row.line;
                count = count.saturating_sub(1).max(1);
                valid
            });
        if !batched {
            for row in rows {
                let tx = self.line_deletion(row, undo_save);
                self.apply(tx);
            }
            return;
        }
        let Some(last_index) = rows.len().checked_sub(1) else {
            return;
        };
        let opening_marks = self.marks.clone();
        let baseline = self
            .journal_notices
            .as_ref()
            .is_some_and(JournalNotices::is_empty)
            .then(|| self.snapshot());
        let before = self.rope.clone();
        let first_version = self.version;
        let line_count = self.line_count();
        let kinds: Vec<_> = rows
            .iter()
            .enumerate()
            .map(|(index, row)| DeletionKind::of(row.line, line_count - index))
            .collect();
        // Marks and positions follow each row in turn; a row only moves
        // what is at or after its line, and rows never go back.
        let mut marks = std::mem::take(&mut self.marks);
        marks.retain(|name, pos| {
            for row in &rows {
                // A `"` mark moved to the start is unset for later rows.
                if is_unset_last_position(*name, *pos) || pos.line < row.line {
                    break;
                }
                if pos.line > row.line {
                    pos.line -= 1;
                } else if !survives_line_deletion(*name) {
                    return false;
                }
            }
            true
        });
        self.marks = marks;
        // A deletion that leaves the only line keeps the line count, and
        // `adjust_tracked_lines` passes over it.
        let moving = &rows[..rows.len() - usize::from(kinds[last_index] == DeletionKind::Only)];
        for position in &mut self.jump_positions {
            for row in moving {
                if position.line > row.line {
                    position.line -= 1;
                } else if position.line == row.line {
                    position.line = row.line;
                } else {
                    break;
                }
            }
        }
        for view in &mut self.view_positions {
            for row in moving {
                let previous = row.line.saturating_sub(1);
                if view.cursor.line > row.line {
                    view.cursor.line -= 1;
                } else if view.cursor.line == row.line {
                    view.cursor = NativePos {
                        line: previous,
                        column: 0,
                    };
                }
                if view.topline > row.line {
                    view.topline -= 1;
                } else if view.topline == row.line {
                    view.topline = previous;
                    view.topline_removed = true;
                }
            }
        }
        // Every row but the last streams into a new rope when the rows are a
        // large share of the lines; the last stays an in-place edit so that
        // `last_change` records the text just before it.
        if last_index >= 64 && last_index * REBUILD_SHARE >= line_count {
            let mut stream = LineStream::new(&before);
            let mut builder = TextBuilder::default();
            for (index, row) in rows[..last_index].iter().enumerate() {
                stream.copy_to_line(row.line + index, &mut builder);
                stream.skip_line();
                stream.skip_line_break();
            }
            stream.copy_rest(&mut builder);
            self.rope = builder.finish();
        } else {
            for row in &rows[..last_index] {
                let range = self.deleted_range(row.line);
                self.rope
                    .remove(self.rope.byte_to_char(range.start)..self.rope.byte_to_char(range.end));
            }
        }
        let mut deleted = Vec::with_capacity(rows.len());
        let mut opening_marks = Some(opening_marks);
        for (index, row) in rows.iter().enumerate() {
            let kind = kinds[index];
            if index == last_index {
                let range = self.deleted_range(row.line);
                let from = self.byte_to_pos(range.start).map(|mut from| {
                    from.byte = self
                        .line_content(from.line)
                        .expect("changed line")
                        .previous_boundary(from.byte)
                        .unwrap_or(0);
                    from
                });
                self.last_change = from.map(|from| (self.snapshot(), from));
                self.rope
                    .remove(self.rope.byte_to_char(range.start)..self.rope.byte_to_char(range.end));
            }
            let version_before = self.version;
            self.version = version_before
                .checked_add(1)
                .expect("buffer version overflow");
            let change = kind.linewise_change(row.line);
            let later = LineChanges {
                first: change.at,
                end: change.at + change.after,
                line_delta: change.after as isize - change.before as isize,
            };
            LineChanges::merge_into(&mut self.line_changes, later);
            self.anchor.record(later);
            if later.line_delta != 0
                && let Some(ordered) = &mut self.structural_changes
            {
                ordered.push(later);
            }
            let before_empty = self.empty;
            self.empty = kind == DeletionKind::Only;
            self.undo.record_with(
                undo::Record {
                    version_before,
                    version_after: self.version,
                    cursor_before: row.cursor_before,
                    cursor_after: row.cursor_after,
                },
                None,
                // Only the call that opens an undo entry reads the marks.
                opening_marks.take().unwrap_or_default(),
                [change],
                (
                    before_empty,
                    self.empty,
                    NativePos {
                        line: row.cursor_before.line,
                        column: row.cursor_before.byte,
                    },
                ),
                self.visual_linewise,
                undo_save,
            );
            if index == 0 {
                self.undo.reserve(last_index);
            }
            deleted.push(DeletedRow {
                line: row.line,
                cursor_before: row.cursor_before,
                cursor_after: row.cursor_after,
            });
        }
        self.line_views.take();
        let edits = Deferred::Deletions(LineDeletions::new(
            before,
            self.rope.clone(),
            Arc::new(deleted),
        ));
        self.undo.defer(edits.clone());
        if let Some(journal) = &mut self.journal_notices {
            journal.push_lines(baseline, first_version, edits);
        }
    }

    /// The byte range [`Buffer::delete_lines`] removes for a row on `line`.
    fn deleted_range(&self, line: usize) -> std::ops::Range<usize> {
        let start = self.rope.line_to_byte(line);
        match DeletionKind::of(line, self.line_count()) {
            DeletionKind::Inner => start..self.rope.line_to_byte(line + 1),
            DeletionKind::Tail => start - 1..self.rope.len_bytes(),
            DeletionKind::Only => 0..self.rope.len_bytes(),
        }
    }

    /// The transaction of one [`Buffer::delete_lines`] row.
    fn line_deletion(&self, row: LineDeletion, undo_save: UndoSave) -> Transaction {
        Transaction {
            edits: vec![Edit {
                range: self.deleted_range(row.line),
                text: ByteText::default(),
            }],
            mark_policy: MarkPolicy::Linewise {
                at: row.line,
                deleted: 1,
                inserted: 0,
            },
            undo_save,
            cursor_before: row.cursor_before,
            cursor_after: row.cursor_after,
        }
    }

    /// Replay a line batch's undo entry without recording it: what
    /// [`Buffer::apply`] does for an unrecorded transaction of the batch's
    /// edits (backwards: their inverses in reverse order), except that marks,
    /// jumps and views are left to the caller, as history replay sets them.
    /// The text is the batch's `after` (backwards: `before`) and has no raw
    /// bytes or C1 controls; `empty` is what the caller sets afterwards and
    /// the journal records.
    pub(crate) fn replay_line_batch(
        &mut self,
        edits: Deferred,
        backwards: bool,
        cursor_before: Pos,
        cursor_after: Pos,
        empty: bool,
    ) -> BatchNotice {
        debug_assert!(self.raw.is_empty() && self.c1_controls.is_empty());
        let baseline = self
            .journal_notices
            .as_ref()
            .is_some_and(JournalNotices::is_empty)
            .then(|| self.snapshot());
        let version_after = self
            .version
            .checked_add(1)
            .expect("buffer version overflow");
        let first_start = match &edits {
            // Every row starts its line, so the earliest edit starts the
            // first row's line, whose start no other row moves.
            Deferred::Lines(lines) => self.rope.line_to_byte(lines.rows()[0].line),
            Deferred::Deletions(deletions) => deletions.first_start(),
        };
        let from = self.byte_to_pos(first_start).map(|mut from| {
            from.byte = self
                .line_content(from.line)
                .expect("changed line")
                .previous_boundary(from.byte)
                .unwrap_or(0);
            from
        });
        self.last_change = from.map(|from| (self.snapshot(), from));
        let mut record = |change: undo::LineChange| {
            let later = LineChanges {
                first: change.at,
                end: change.at + change.after,
                line_delta: change.after as isize - change.before as isize,
            };
            LineChanges::merge_into(&mut self.line_changes, later);
            self.anchor.record(later);
            if later.line_delta != 0
                && let Some(ordered) = &mut self.structural_changes
            {
                ordered.push(later);
            }
        };
        match &edits {
            Deferred::Lines(lines) => {
                let change = |row: &LineRow| undo::LineChange {
                    at: row.line,
                    before: 1,
                    after: 1,
                };
                if backwards {
                    lines.rows().iter().rev().map(change).for_each(&mut record);
                } else {
                    lines.rows().iter().map(change).for_each(&mut record);
                }
            }
            Deferred::Deletions(deletions) => {
                let change = |index| {
                    deletions
                        .kind(index)
                        .text_change(deletions.rows()[index].line, !backwards)
                };
                if backwards {
                    (0..deletions.rows().len())
                        .rev()
                        .map(change)
                        .for_each(&mut record);
                } else {
                    (0..deletions.rows().len())
                        .map(change)
                        .for_each(&mut record);
                }
            }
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

    /// Skip the line break at the read position.
    fn skip_line_break(&mut self) {
        if self.at == self.chunk.len() && !self.next_chunk() {
            return;
        }
        debug_assert_eq!(self.chunk.as_bytes()[self.at], b'\n');
        self.at += 1;
        self.byte += 1;
        self.line += 1;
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

    #[test]
    fn batched_deletions_match_one_transaction_per_line() {
        use super::LineDeletion;
        use crate::{NativePos, ViewPosition};
        let pieces = ["", "a", "abc", "\u{3042}x", "e\u{301}", "\t ", "  zz"];
        let mut random = Random(0x0dd5_eed5_1234_9876);
        for case in 0..1500 {
            let count = if case % 3 == 0 {
                70 + random.below(600)
            } else {
                1 + random.below(8)
            };
            let mut text = String::new();
            for line in 0..count {
                if line > 0 {
                    text.push('\n');
                }
                text.push_str(pieces[random.below(pieces.len())]);
            }
            if random.below(6) == 0 {
                // A final line break leaves an empty last line.
                text.push('\n');
            }
            let lines = text.split('\n').count();
            // Rows at or after the previous row's line, in the text the
            // earlier rows leave; sometimes every line, down to the only one.
            let mut rows = Vec::new();
            let mut remaining = lines;
            let mut at = 0;
            let all = random.below(4) == 0;
            while remaining > 0 && at < remaining {
                if all || random.below(3) == 0 {
                    let before = Pos {
                        line: at,
                        byte: random.below(3),
                    };
                    let after = Pos {
                        line: random.below(remaining),
                        byte: random.below(2),
                    };
                    rows.push(LineDeletion {
                        line: at,
                        cursor_before: before,
                        cursor_after: after,
                    });
                    if remaining == 1 {
                        break;
                    }
                    remaining -= 1;
                } else {
                    at += 1;
                }
            }
            let journal = random.below(2) == 0;
            let mark_names = ['a', 'b', '<', '>', 'A', '"', '1', '['];
            let marks: Vec<_> = (0..random.below(6))
                .map(|_| {
                    (
                        mark_names[random.below(mark_names.len())],
                        Pos {
                            line: random.below(lines),
                            byte: 0,
                        },
                    )
                })
                .collect();
            let jumps: Vec<_> = (0..random.below(4))
                .map(|_| NativePos {
                    line: random.below(lines),
                    column: random.below(3),
                })
                .collect();
            let views: Vec<_> = (0..random.below(3))
                .map(|_| ViewPosition {
                    cursor: NativePos {
                        line: random.below(lines),
                        column: random.below(3),
                    },
                    topline: random.below(lines),
                    topline_removed: false,
                })
                .collect();
            let save = [UndoSave::Save, UndoSave::Continue][random.below(2)];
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
            let run = |buffer: &mut Buffer, batch: bool| {
                let (mut jumps, mut views) = (jumps.clone(), views.clone());
                buffer.with_tracked_positions(&mut jumps, &mut views, |buffer| {
                    let ((), changes) = buffer.with_structural_changes(|buffer| {
                        if batch {
                            buffer.delete_lines(rows.clone(), save);
                        } else {
                            for row in rows.clone() {
                                let tx = buffer.line_deletion(row, save);
                                buffer.apply(tx);
                            }
                        }
                    });
                    format!("{changes:?}")
                }) + &format!("\n{jumps:?}\n{views:?}")
            };
            let mut expected = buffer(text.as_bytes(), journal, &marks);
            prepare(&mut expected);
            let mut actual = buffer(text.as_bytes(), journal, &marks);
            prepare(&mut actual);
            assert_eq!(
                run(&mut expected, false),
                run(&mut actual, true),
                "case {case}"
            );
            // Read the history while the batch's edits may still be deferred.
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
                    assert_eq!(
                        state(&mut expected),
                        state(&mut actual),
                        "case {case} early undo"
                    );
                    let redone = (
                        expected.redo().map(|c| format!("{:?}", c.notice())),
                        actual.redo().map(|c| format!("{:?}", c.notice())),
                    );
                    assert_eq!(redone.0, redone.1, "case {case} early redo");
                }
                _ => {}
            }
            assert_eq!(
                state(&mut expected),
                state(&mut actual),
                "case {case}: {text:?}"
            );
            for step in 0..2 {
                let undone = (
                    expected.undo().map(|c| format!("{:?}", c.notice())),
                    actual.undo().map(|c| format!("{:?}", c.notice())),
                );
                assert_eq!(undone.0, undone.1, "case {case} undo {step}");
                assert_eq!(
                    state(&mut expected),
                    state(&mut actual),
                    "case {case} undo {step}"
                );
                let redone = (
                    expected.redo().map(|c| format!("{:?}", c.notice())),
                    actual.redo().map(|c| format!("{:?}", c.notice())),
                );
                assert_eq!(redone.0, redone.1, "case {case} redo {step}");
                assert_eq!(
                    state(&mut expected),
                    state(&mut actual),
                    "case {case} redo {step}"
                );
            }
        }
    }
}
