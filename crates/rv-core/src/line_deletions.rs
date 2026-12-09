//! Whole-line deletions kept as the texts before and after them.
//!
//! Like [`LineEdits`] for line replacements, a batch of single-line
//! deletions keeps the two ropes and a row per deletion, and builds each
//! deletion's edit only when one is read.

use crate::line_edits::LineEdits;
use crate::{ChangeNotice, Edit, LineReader, Pos, undo::LineChange};
use ropey::Rope;
use std::sync::Arc;

/// One deletion of a [`LineDeletions`] batch: line `line` of the text left
/// by the rows before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DeletedRow {
    pub line: usize,
    pub cursor_before: Pos,
    pub cursor_after: Pos,
}

/// How a row's line sits in the text it is deleted from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DeletionKind {
    /// A line followed by another: the line and its line break.
    Inner,
    /// The last of several lines: the line break before it and the line.
    Tail,
    /// The only line: its text, leaving one empty line.
    Only,
}

impl DeletionKind {
    pub fn of(line: usize, line_count: usize) -> Self {
        if line_count == 1 {
            Self::Only
        } else if line + 1 == line_count {
            Self::Tail
        } else {
            Self::Inner
        }
    }

    /// The line record of [`crate::Buffer::apply`] for the deletion with
    /// `MarkPolicy::Linewise`.
    pub fn linewise_change(self, line: usize) -> LineChange {
        LineChange {
            at: line,
            before: 1,
            after: usize::from(self == Self::Only),
        }
    }

    /// The line record of the deletion's edit (`forwards`) or of its inverse
    /// replayed with `MarkPolicy::Text`.
    pub fn text_change(self, line: usize, forwards: bool) -> LineChange {
        let (at, joined) = match self {
            Self::Inner => (line, true),
            Self::Tail => (line - 1, true),
            Self::Only => (0, false),
        };
        let (before, after) = match (joined, forwards) {
            (false, _) => (1, 1),
            (true, true) => (2, 1),
            (true, false) => (1, 2),
        };
        LineChange { at, before, after }
    }
}

/// Single-line deletions applied one after another, each on a line at or
/// after the previous one's, to text without raw bytes or C1 controls.
#[derive(Clone)]
pub(crate) struct LineDeletions {
    before: Rope,
    after: Rope,
    rows: Arc<Vec<DeletedRow>>,
}

impl std::fmt::Debug for LineDeletions {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("LineDeletions")
            .field("rows", &self.rows.len())
            .finish_non_exhaustive()
    }
}

impl LineDeletions {
    pub fn new(before: Rope, after: Rope, rows: Arc<Vec<DeletedRow>>) -> Self {
        Self {
            before,
            after,
            rows,
        }
    }

    pub fn rows(&self) -> &[DeletedRow] {
        &self.rows
    }

    /// The kind of row `index`.
    pub fn kind(&self, index: usize) -> DeletionKind {
        DeletionKind::of(self.rows[index].line, self.before.len_lines() - index)
    }

    /// Each row's edit and inverse as [`crate::Buffer::apply`] reports them,
    /// in row order.
    pub fn edits(&self) -> impl Iterator<Item = (Edit, Edit)> + '_ {
        let mut reader = LineReader::new(&self.before);
        let mut removed = 0;
        self.rows.iter().enumerate().map(move |(index, row)| {
            // The rows before this one deleted lines before its line.
            let (start, text) = reader.line(row.line + index).expect("deleted line");
            let start = start - removed;
            let content = text.strip_suffix('\n').unwrap_or(text);
            let (range, text) = match self.kind(index) {
                DeletionKind::Inner => (start..start + content.len() + 1, format!("{content}\n")),
                DeletionKind::Tail => (start - 1..start + content.len(), format!("\n{content}")),
                DeletionKind::Only => (0..content.len(), content.to_owned()),
            };
            removed += range.len();
            (
                Edit {
                    range: range.clone(),
                    text: Default::default(),
                },
                Edit {
                    range: range.start..range.start,
                    text: text.into(),
                },
            )
        })
    }

    /// The notices of the rows' own transactions and whether each left the
    /// buffer empty, the first one changing the text from `version_before`.
    pub fn notices(&self, version_before: u64) -> impl Iterator<Item = (ChangeNotice, bool)> + '_ {
        self.rows
            .iter()
            .zip(self.edits())
            .zip(version_before..)
            .enumerate()
            .map(move |(index, ((row, (edit, inverse)), version_before))| {
                (
                    ChangeNotice {
                        version_before,
                        version_after: version_before + 1,
                        edits: vec![edit],
                        inverse: vec![inverse],
                        cursor_before: row.cursor_before,
                        cursor_after: row.cursor_after,
                    },
                    self.kind(index) == DeletionKind::Only,
                )
            })
    }

    /// The smallest start of the rows' edits. Rows start at or after the
    /// previous row's start, except that a tail row starts one byte before
    /// its line; only the last row can be one.
    pub fn first_start(&self) -> usize {
        let start_of = |index: usize| {
            let row = self.rows[index];
            let removed_before = if index == 0 {
                0
            } else {
                // Everything removed except the last row's range.
                let last = self.rows.len() - 1;
                debug_assert_eq!(index, last);
                let line = row.line + index;
                let content = self.before.line(line).len_bytes()
                    - usize::from(line + 1 < self.before.len_lines());
                let length = match self.kind(index) {
                    DeletionKind::Inner | DeletionKind::Tail => content + 1,
                    DeletionKind::Only => content,
                };
                self.before.len_bytes() - self.after.len_bytes() - length
            };
            let start = self.before.line_to_byte(row.line + index) - removed_before;
            match self.kind(index) {
                DeletionKind::Tail => start - 1,
                DeletionKind::Inner | DeletionKind::Only => start,
            }
        };
        let last = self.rows.len() - 1;
        start_of(0).min(start_of(last))
    }
}

/// The edits a history entry has yet to build: a batch of line
/// replacements or of line deletions.
#[derive(Clone, Debug)]
pub(crate) enum Deferred {
    Lines(LineEdits),
    Deletions(LineDeletions),
}

impl Deferred {
    pub fn len(&self) -> usize {
        match self {
            Self::Lines(edits) => edits.len(),
            Self::Deletions(edits) => edits.rows().len(),
        }
    }

    pub fn before(&self) -> &Rope {
        match self {
            Self::Lines(edits) => edits.before(),
            Self::Deletions(edits) => &edits.before,
        }
    }

    pub fn after(&self) -> &Rope {
        match self {
            Self::Lines(edits) => edits.after(),
            Self::Deletions(edits) => &edits.after,
        }
    }

    pub fn edits(&self) -> Box<dyn Iterator<Item = (Edit, Edit)> + '_> {
        match self {
            Self::Lines(edits) => Box::new(edits.edits()),
            Self::Deletions(edits) => Box::new(edits.edits()),
        }
    }

    pub fn notices(
        &self,
        version_before: u64,
    ) -> Box<dyn Iterator<Item = (ChangeNotice, bool)> + '_> {
        match self {
            Self::Lines(edits) => {
                Box::new(edits.notices(version_before).map(|notice| (notice, false)))
            }
            Self::Deletions(edits) => Box::new(edits.notices(version_before)),
        }
    }

    /// The bytes the rows insert, or with `backwards` their inverses.
    pub fn inserted_len(&self, backwards: bool) -> usize {
        match self {
            Self::Lines(edits) => edits
                .rows()
                .iter()
                .map(|row| if backwards { row.old_len } else { row.new_len })
                .sum(),
            Self::Deletions(edits) => {
                if backwards {
                    edits.before.len_bytes() - edits.after.len_bytes()
                } else {
                    0
                }
            }
        }
    }
}
