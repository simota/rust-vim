//! Whole-line replacements kept as the texts before and after them.
//!
//! A batch of line replacements reports, records in undo and journals one
//! edit per line. Building those edits as it goes costs an allocation or two
//! per line for each copy; a batch instead keeps the two ropes (shared with
//! the buffer) and a row per line, and builds an edit only when one is read.

use crate::{ByteText, ChangeNotice, Edit, JournalNotice, LineReader, Pos, Snapshot};
use ropey::Rope;
use std::sync::Arc;

/// One whole-line replacement of a [`LineEdits`] batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LineRow {
    pub line: usize,
    /// Content bytes of the line before and after, without its line break.
    pub old_len: usize,
    pub new_len: usize,
}

/// The rows' cursors before and after them.
#[derive(Clone, Debug)]
pub(crate) enum Cursors {
    /// Both at the start of the row's line.
    LineStart,
    /// Before at this position, after at the start of the row's line.
    Shared(Pos),
    Rows(Arc<Vec<(Pos, Pos)>>),
}

impl Cursors {
    fn get(&self, index: usize, line: usize) -> (Pos, Pos) {
        let start = Pos { line, byte: 0 };
        match self {
            Self::LineStart => (start, start),
            Self::Shared(before) => (*before, start),
            Self::Rows(rows) => rows[index],
        }
    }
}

/// Collects [`Cursors`], keeping one per row only when no rule fits.
#[derive(Default)]
pub(crate) struct CursorLog {
    rule: Option<Rule>,
    rows: Vec<(Pos, Pos)>,
}

#[derive(Clone, Copy)]
enum Rule {
    /// One row, whose before is at its line start: both rules fit.
    Either(Pos),
    LineStart,
    Shared(Pos),
    Rows,
}

impl CursorLog {
    /// Log the cursors of the row on `line`, after the rows on `previous`.
    pub fn push(&mut self, previous: &[LineRow], line: usize, before: Pos, after: Pos) {
        let start = Pos { line, byte: 0 };
        let next = match self.rule {
            _ if after != start => None,
            None if before == start => Some(Rule::Either(before)),
            None => Some(Rule::Shared(before)),
            Some(Rule::Either(_) | Rule::LineStart) if before == start => Some(Rule::LineStart),
            Some(Rule::Either(shared) | Rule::Shared(shared)) if before == shared => {
                Some(Rule::Shared(shared))
            }
            _ => None,
        };
        if let Some(rule) = next {
            self.rule = Some(rule);
            return;
        }
        if !matches!(self.rule, Some(Rule::Rows)) {
            let cursors = self.finish_rule();
            self.rows = previous
                .iter()
                .enumerate()
                .map(|(index, row)| cursors.get(index, row.line))
                .collect();
            self.rule = Some(Rule::Rows);
        }
        self.rows.push((before, after));
    }

    fn finish_rule(&self) -> Cursors {
        match self.rule {
            None | Some(Rule::Either(_) | Rule::LineStart) => Cursors::LineStart,
            Some(Rule::Shared(before)) => Cursors::Shared(before),
            Some(Rule::Rows) => unreachable!("cursor rows"),
        }
    }

    pub fn finish(self) -> Cursors {
        match self.rule {
            Some(Rule::Rows) => Cursors::Rows(Arc::new(self.rows)),
            _ => self.finish_rule(),
        }
    }
}

/// Line replacements applied one after another in ascending line order,
/// none adding or removing a line, to text without raw bytes.
#[derive(Clone)]
pub(crate) struct LineEdits {
    before: Rope,
    after: Rope,
    rows: Arc<Vec<LineRow>>,
    cursors: Cursors,
}

impl std::fmt::Debug for LineEdits {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("LineEdits")
            .field("rows", &self.rows.len())
            .finish_non_exhaustive()
    }
}

impl LineEdits {
    pub fn new(before: Rope, after: Rope, rows: Arc<Vec<LineRow>>, cursors: Cursors) -> Self {
        Self {
            before,
            after,
            rows,
            cursors,
        }
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn rows(&self) -> &[LineRow] {
        &self.rows
    }

    /// The text before the rows.
    pub fn before(&self) -> &Rope {
        &self.before
    }

    /// The text after the rows.
    pub fn after(&self) -> &Rope {
        &self.after
    }

    /// Each row's edit and inverse as [`crate::Buffer::apply`] reports
    /// them, in row order: the rows before a row are already replaced and
    /// the rest are not, so the text before its line is that of `after`.
    pub fn edits(&self) -> Edits<'_> {
        Edits {
            rows: self.rows.iter(),
            before: LineReader::new(&self.before),
            after: LineReader::new(&self.after),
        }
    }

    /// The notices of the rows' own transactions, the first one changing
    /// the text from `version_before`.
    pub fn notices(&self, version_before: u64) -> impl Iterator<Item = ChangeNotice> + '_ {
        self.rows
            .iter()
            .zip(self.edits())
            .zip(version_before..)
            .enumerate()
            .map(|(index, ((row, (edit, inverse)), version_before))| {
                let (cursor_before, cursor_after) = self.cursors.get(index, row.line);
                ChangeNotice {
                    version_before,
                    version_after: version_before + 1,
                    edits: vec![edit],
                    inverse: vec![inverse],
                    cursor_before,
                    cursor_after,
                }
            })
    }
}

/// One notice whose edits are all the rows of a [`LineEdits`], as history
/// replay reports a batch's undo entry: forwards the rows' edits in order,
/// backwards their inverses in reverse order.
#[derive(Clone, Debug)]
pub(crate) struct BatchNotice {
    pub version_before: u64,
    pub version_after: u64,
    pub cursor_before: Pos,
    pub cursor_after: Pos,
    pub edits: LineEdits,
    pub backwards: bool,
}

impl BatchNotice {
    pub fn build(&self) -> ChangeNotice {
        let (mut forward, mut inverse): (Vec<_>, Vec<_>) = self.edits.edits().unzip();
        inverse.reverse();
        if self.backwards {
            std::mem::swap(&mut forward, &mut inverse);
        }
        ChangeNotice {
            version_before: self.version_before,
            version_after: self.version_after,
            edits: forward,
            inverse,
            cursor_before: self.cursor_before,
            cursor_after: self.cursor_after,
        }
    }

    /// The bytes the notice's edits insert.
    fn inserted_len(&self) -> usize {
        self.edits
            .rows()
            .iter()
            .map(|row| {
                if self.backwards {
                    row.old_len
                } else {
                    row.new_len
                }
            })
            .sum()
    }
}

/// The edits of a [`LineEdits`], read from both texts front to back.
pub(crate) struct Edits<'a> {
    rows: std::slice::Iter<'a, LineRow>,
    before: LineReader<'a>,
    after: LineReader<'a>,
}

impl Iterator for Edits<'_> {
    type Item = (Edit, Edit);

    fn next(&mut self) -> Option<Self::Item> {
        let row = *self.rows.next()?;
        let (_, old) = self.before.line(row.line).expect("replaced line");
        let old: ByteText = old[..row.old_len].to_owned().into();
        let (start, new) = self.after.line(row.line).expect("replaced line");
        let new: ByteText = new[..row.new_len].to_owned().into();
        Some((
            Edit {
                range: start..start + row.old_len,
                text: new,
            },
            Edit {
                range: start..start + row.new_len,
                text: old,
            },
        ))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.rows.size_hint()
    }
}

#[derive(Clone, Debug)]
enum JournalEntry {
    Notice(JournalNotice),
    Lines {
        /// The baseline of the first row's notice.
        baseline: Option<Snapshot>,
        version_before: u64,
        edits: LineEdits,
    },
    /// One notice built when it is read.
    Batch {
        baseline: Option<Snapshot>,
        notice: BatchNotice,
        empty: bool,
    },
}

/// Journal notices in application order. A line batch is kept as one entry
/// and its notices are built as they are read.
#[derive(Clone, Debug, Default)]
pub struct JournalNotices {
    entries: Vec<JournalEntry>,
}

impl JournalNotices {
    pub(crate) fn push(&mut self, notice: JournalNotice) {
        self.entries.push(JournalEntry::Notice(notice));
    }

    pub(crate) fn push_lines(
        &mut self,
        baseline: Option<Snapshot>,
        version_before: u64,
        edits: LineEdits,
    ) {
        if edits.len() > 0 {
            self.entries.push(JournalEntry::Lines {
                baseline,
                version_before,
                edits,
            });
        }
    }

    pub(crate) fn push_batch(
        &mut self,
        baseline: Option<Snapshot>,
        notice: BatchNotice,
        empty: bool,
    ) {
        self.entries.push(JournalEntry::Batch {
            baseline,
            notice,
            empty,
        });
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The number of notices.
    pub fn len(&self) -> usize {
        self.entries
            .iter()
            .map(|entry| match entry {
                JournalEntry::Notice(_) | JournalEntry::Batch { .. } => 1,
                JournalEntry::Lines { edits, .. } => edits.len(),
            })
            .sum()
    }

    /// The bytes all notices insert, counted without building them.
    pub fn inserted_len(&self) -> usize {
        self.entries
            .iter()
            .map(|entry| match entry {
                JournalEntry::Notice(notice) => notice
                    .notice
                    .edits
                    .iter()
                    .map(|edit| edit.text.len())
                    .sum::<usize>(),
                JournalEntry::Lines { edits, .. } => {
                    edits.rows().iter().map(|row| row.new_len).sum()
                }
                JournalEntry::Batch { notice, .. } => notice.inserted_len(),
            })
            .sum()
    }

    /// The first notice's baseline.
    pub fn first_baseline_mut(&mut self) -> Option<&mut Option<Snapshot>> {
        self.entries.first_mut().map(|entry| match entry {
            JournalEntry::Notice(notice) => &mut notice.baseline,
            JournalEntry::Lines { baseline, .. } | JournalEntry::Batch { baseline, .. } => baseline,
        })
    }

    /// The last notice, unless it is part of a line batch.
    pub(crate) fn last_notice_mut(&mut self) -> Option<&mut JournalNotice> {
        match self.entries.last_mut()? {
            JournalEntry::Notice(notice) => Some(notice),
            JournalEntry::Lines { .. } | JournalEntry::Batch { .. } => None,
        }
    }

    pub fn append(&mut self, other: &mut Self) {
        self.entries.append(&mut other.entries);
    }

    /// The notices, each built when it is reached.
    pub fn iter(&self) -> impl Iterator<Item = JournalNotice> + '_ {
        self.entries.iter().flat_map(|entry| {
            let (single, lines) = match entry {
                JournalEntry::Notice(notice) => (Some(notice.clone()), None),
                JournalEntry::Batch {
                    baseline,
                    notice,
                    empty,
                } => (
                    Some(JournalNotice {
                        baseline: baseline.clone(),
                        notice: notice.build(),
                        empty: *empty,
                    }),
                    None,
                ),
                JournalEntry::Lines {
                    baseline,
                    version_before,
                    edits,
                } => (None, Some((baseline, *version_before, edits))),
            };
            single.into_iter().chain(lines.into_iter().flat_map(
                |(baseline, version_before, edits)| {
                    let mut baseline = baseline.clone();
                    edits
                        .notices(version_before)
                        .map(move |notice| JournalNotice {
                            baseline: baseline.take(),
                            notice,
                            empty: false,
                        })
                },
            ))
        })
    }

    pub fn to_vec(&self) -> Vec<JournalNotice> {
        self.iter().collect()
    }
}

impl IntoIterator for JournalNotices {
    type Item = JournalNotice;
    type IntoIter = std::vec::IntoIter<JournalNotice>;
    /// Builds every notice; [`JournalNotices::iter`] builds them one by one.
    fn into_iter(self) -> Self::IntoIter {
        self.to_vec().into_iter()
    }
}

impl From<Vec<JournalNotice>> for JournalNotices {
    fn from(notices: Vec<JournalNotice>) -> Self {
        Self {
            entries: notices.into_iter().map(JournalEntry::Notice).collect(),
        }
    }
}

impl PartialEq for JournalNotices {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}
impl Eq for JournalNotices {}
