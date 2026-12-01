use super::{display, measure};
use rv_core::{Buffer, Line, Snapshot};
use std::{borrow::Cow, collections::BTreeMap};

const STRIDE: usize = 1024;

#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Point {
    pub byte: usize,
    pub row: usize,
    pub col: u16,
    pub logical_col: usize,
    pub native_col: usize,
}
impl Point {
    fn prepare(&mut self, width: u16, metrics: rv_engine::TextMetrics) {
        let mut cols = metrics.columns_on_row(self.row);
        if self.col == cols {
            self.row += 1;
            self.col = 0;
            cols = metrics.columns_on_row(self.row);
        }
        if width > cols - self.col && width <= metrics.columns_on_row(self.row + 1) {
            self.row += 1;
            self.col = 0;
        }
    }
    fn advance(&mut self, text: Line<'_>, grapheme: &str, metrics: rv_engine::TextMetrics) {
        // A lone printable ASCII byte without raw bytes is one cell with no
        // head padding, no expansion and no shaping, so the general lookups
        // below all resolve to width 1.
        if !text.has_raw_bytes() && matches!(grapheme.as_bytes(), [b' '..=b'~']) {
            self.native_col += 1;
            self.advance_cell(1, metrics);
            self.byte += 1;
            return;
        }
        let cells = metrics.cells(text, self.byte, grapheme, self.native_col);

        self.native_col += if !metrics.fits_on_screen_row(self.native_col + cells.head, cells.width)
            && !super::expansion(text, self.byte, grapheme)
        {
            1
        } else {
            cells.total()
        };
        if grapheme == "\t" {
            let spaces = metrics.tab_padding(self.logical_col);
            self.advance_expansion(spaces, metrics);
        } else {
            let width = metrics
                .ambiwidth
                .width(&display(text, self.byte, Cow::Borrowed(grapheme)))
                .max(1) as u16;
            if super::expansion(text, self.byte, grapheme) {
                self.advance_expansion(usize::from(width), metrics);
            } else {
                self.advance_cell(width, metrics);
            }
        }
        self.byte += grapheme.len();
    }
    fn advance_cell(&mut self, width: u16, metrics: rv_engine::TextMetrics) {
        let cols = metrics.columns_on_row(self.row);
        let head = usize::from(
            width <= metrics.columns_on_row(self.row + 1)
                && width > cols - self.col
                && self.col != cols,
        );
        self.prepare(width, metrics);
        self.col += if width > metrics.columns_on_row(self.row) {
            1
        } else {
            width
        };
        self.logical_col += usize::from(width) + head;
    }
    fn advance_expansion(&mut self, width: usize, metrics: rv_engine::TextMetrics) {
        let cells = usize::from(self.col) + width;
        let cols = usize::from(metrics.columns_on_row(self.row));
        if cells <= cols {
            self.col = cells as u16;
        } else {
            let next = usize::from(metrics.columns_on_row(1));
            self.row += 1 + (cells - cols - 1) / next;
            self.col = ((cells - cols - 1) % next + 1) as u16;
        }
        self.logical_col += width;
    }
}

struct LineIndex {
    points: Vec<Point>,
    frontier: Point,
}
impl Default for LineIndex {
    fn default() -> Self {
        Self {
            points: vec![Point::default()],
            frontier: Point::default(),
        }
    }
}
impl LineIndex {
    fn extend(&mut self, text: Line<'_>, metrics: rv_engine::TextMetrics, byte: usize, row: usize) {
        if self.frontier.byte >= byte && self.frontier.row >= row {
            return;
        }
        for (_, grapheme) in text
            .graphemes_from(self.frontier.byte)
            .expect("checkpoint boundary")
        {
            if self.frontier.byte >= byte && self.frontier.row >= row {
                break;
            }
            self.frontier.advance(text, &grapheme, metrics);
            if self.frontier.byte - self.points.last().expect("origin").byte >= STRIDE {
                self.points.push(self.frontier);
            }
        }
    }
    fn at_byte(&mut self, text: Line<'_>, metrics: rv_engine::TextMetrics, byte: usize) -> Point {
        self.extend(text, metrics, byte, 0);
        let point = self
            .points
            .partition_point(|point| point.byte <= byte)
            .saturating_sub(1);
        let mut point = self.points[point];
        for (start, grapheme) in text
            .graphemes_from(point.byte)
            .expect("checkpoint boundary")
        {
            if start >= byte {
                break;
            }
            point.advance(text, &grapheme, metrics);
        }
        point
    }
    fn at_row(&mut self, text: Line<'_>, metrics: rv_engine::TextMetrics, row: usize) -> Point {
        self.extend(text, metrics, 0, row);
        let index = self
            .points
            .partition_point(|point| point.row < row || (point.row == row && point.col == 0))
            .saturating_sub(1);
        self.points[index]
    }
    fn truncate(&mut self, byte: usize) {
        let keep = self
            .points
            .partition_point(|point| point.byte < byte)
            .max(1);
        self.points.truncate(keep);
        self.frontier = *self.points.last().expect("origin");
    }
}

/// `measure` for a line too short to index: the same walk as an index
/// without checkpoints, and the painter's cursor column, including its
/// zero-width rule.
fn measure_short(
    text: Line<'_>,
    metrics: rv_engine::TextMetrics,
    cursor: Option<usize>,
    tab_end: bool,
) -> (usize, usize) {
    let mut point = Point::default();
    let target = cursor.unwrap_or(text.len_bytes());
    for (start, grapheme) in text.graphemes() {
        if start >= target {
            break;
        }
        point.advance(text, &grapheme, metrics);
    }
    let Some(byte) = cursor else {
        let rows = metrics
            .screen_position(point.native_col.saturating_sub(1))
            .0
            + 1;
        return (rows, 0);
    };
    let column = text
        .graphemes_from(byte)
        .and_then(|mut it| it.next())
        .map_or(point.native_col, |(_, g)| {
            let cells = metrics.cells(text, byte, &g, point.native_col);
            if cells.width == 0 {
                point.native_col.saturating_sub(1)
            } else if g == "\t" && tab_end {
                point.native_col + cells.width - 1
            } else {
                point.native_col + cells.head
            }
        });
    let row = metrics.screen_position(column).0;
    (row + 1, row)
}

#[derive(Default)]
pub(super) struct Index {
    snapshot: Option<Snapshot>,
    metrics: rv_engine::TextMetrics,
    lines: BTreeMap<usize, LineIndex>,
}
impl Index {
    pub fn sync(&mut self, buffer: &Buffer, metrics: impl Into<rv_engine::TextMetrics>) {
        let metrics = metrics.into();
        let next = buffer.snapshot();
        if self.metrics != metrics {
            self.lines.clear();
        } else if let Some(before) = &self.snapshot
            && !before.shares_text(&next)
        {
            if let Some(from) = buffer.changed_from(before) {
                self.lines.retain(|&line, _| line <= from.line);
                if let Some(index) = self.lines.get_mut(&from.line) {
                    index.truncate(from.byte);
                }
            } else {
                self.lines.clear();
            }
        }
        self.metrics = metrics;
        self.snapshot = Some(next);
    }
    pub fn measure(
        &mut self,
        buffer: &Buffer,
        line: usize,
        cursor: Option<usize>,
        tab_end: bool,
    ) -> (usize, usize) {
        let text = buffer.line_content(line).expect("layout line");
        let cursor = cursor.map(|byte| text.floor_boundary(byte));
        if self.metrics.columns == 0 {
            return measure(text, self.metrics, cursor, tab_end);
        }
        if text.len_bytes() < STRIDE {
            return measure_short(text, self.metrics, cursor, tab_end);
        }
        let index = self.lines.entry(line).or_default();
        let point = index.at_byte(text, self.metrics, cursor.unwrap_or(text.len_bytes()));
        if let Some(byte) = cursor {
            let offset = text
                .graphemes_from(byte)
                .and_then(|mut it| it.next())
                .map_or(0, |(_, g)| {
                    let cells = self.metrics.cells(text, byte, &g, point.native_col);
                    if g == "\t" && tab_end {
                        cells.width - 1
                    } else {
                        cells.head
                    }
                });
            let row = self.metrics.screen_position(point.native_col + offset).0;
            (row + 1, row)
        } else {
            (
                self.metrics
                    .screen_position(point.native_col.saturating_sub(1))
                    .0
                    + 1,
                0,
            )
        }
    }

    pub fn start_before_column(&mut self, buffer: &Buffer, line: usize, column: usize) -> Point {
        let text = buffer.line_content(line).expect("render line");
        if text.len_bytes() < STRIDE {
            return Point::default();
        }
        let index = self.lines.entry(line).or_default();
        let row = self.metrics.screen_position(column).0;
        index.extend(text, self.metrics, 0, row);
        let point = index
            .points
            .partition_point(|point| point.native_col <= column);
        index.points[point.saturating_sub(1)]
    }

    pub fn start(&mut self, buffer: &Buffer, line: usize, row: usize) -> Point {
        let text = buffer.line_content(line).expect("render line");
        if text.len_bytes() < STRIDE {
            return Point::default();
        }
        self.lines
            .entry(line)
            .or_default()
            .at_row(text, self.metrics, row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rv_core::{Edit, MarkPolicy, Pos, Transaction};

    #[test]
    fn indexed_positions_match_the_scanning_measure_for_mixed_ascii_lines() {
        // Printable ASCII (including space and `~`) mixed with tabs, wide,
        // combining, control and unprintable characters around wrap points.
        let unit = "ab ~\tc日d\u{301}e\u{1}f\u{200b}gh  ~~~xyz12345678\u{7f}é ";
        let buffer = Buffer::new(unit.repeat(2_000 / unit.len() + 1));
        let text = buffer.line_content(0).unwrap();
        let boundaries: Vec<usize> = text.graphemes().map(|(at, _)| at).collect();
        for columns in [1, 2, 3, 7, 80] {
            for continuation_columns in [0, 1, 5] {
                for ambiwidth in [rv_engine::Ambiwidth::Single, rv_engine::Ambiwidth::Double] {
                    let metrics = rv_engine::TextMetrics {
                        columns,
                        continuation_columns,
                        ambiwidth,
                        ..rv_engine::TextMetrics::default()
                    };
                    let mut index = Index::default();
                    index.sync(&buffer, metrics);
                    for &cursor in boundaries.iter().step_by(23).chain(boundaries.last()) {
                        for tab_end in [false, true] {
                            assert_eq!(
                                index.measure(&buffer, 0, Some(cursor), tab_end),
                                measure(text, metrics, Some(cursor), tab_end),
                                "{metrics:?} cursor={cursor} tab_end={tab_end}"
                            );
                        }
                    }
                    assert_eq!(
                        index.measure(&buffer, 0, None, false),
                        measure(text, metrics, None, false),
                        "{metrics:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn short_lines_measure_like_the_scanning_measure() {
        let pieces: &[&[u8]] = &[
            b"a",
            b" ",
            b"~",
            b"\t",
            "日".as_bytes(),
            "e\u{301}".as_bytes(),
            b"\x01",
            b"\x7f",
            "\u{200b}".as_bytes(),
            "é".as_bytes(),
            "\u{644}".as_bytes(),
            "\u{627}".as_bytes(),
            "\u{623}".as_bytes(),
            "😀".as_bytes(),
            "🇯🇵".as_bytes(),
            "\u{85}".as_bytes(),
            "\u{feff}".as_bytes(),
            b"\xfe",
            b"\xc0\x80",
            b"\xe6\x97",
            b"\xed\xa0\x80",
        ];
        let mut seed = 0x2545_f491_u32;
        let mut next = |limit: usize| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 8) as usize % limit
        };
        for case in 0..80 {
            // Half the lines stay valid UTF-8 so the ASCII shortcut applies.
            let choices = if case % 2 == 0 { 17 } else { pieces.len() };
            let length = next(24);
            let bytes: Vec<u8> = (0..length)
                .flat_map(|_| pieces[next(choices)].iter().copied())
                .collect();
            let buffer =
                Buffer::with_empty_buffer(rv_core::ByteText::from_bytes(&bytes), bytes.is_empty());
            let text = buffer.line_content(0).unwrap();
            for columns in [1, 2, 3, 4, 5, 7, 11, 80] {
                // Zero, or the full width when the number column only
                // narrows the first row.
                for continuation_columns in [0, columns, columns + 4] {
                    let metrics = rv_engine::TextMetrics {
                        columns,
                        continuation_columns,
                        ambiwidth: if case % 3 == 0 {
                            rv_engine::Ambiwidth::Double
                        } else {
                            rv_engine::Ambiwidth::Single
                        },
                        tabstop: std::num::NonZeroUsize::new(if case % 4 == 0 { 3 } else { 8 })
                            .unwrap(),
                    };
                    let mut index = Index::default();
                    index.sync(&buffer, metrics);
                    for tab_end in [false, true] {
                        for at in (0..=text.len_bytes()).map(Some).chain([None]) {
                            let expected = measure(
                                text,
                                metrics,
                                at.map(|at| text.floor_boundary(at)),
                                tab_end,
                            );
                            assert_eq!(
                                index.measure(&buffer, 0, at, tab_end),
                                expected,
                                "{bytes:?} {metrics:?} cursor={at:?} tab_end={tab_end}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_tail_edit_retains_the_indexed_prefix_but_invalidates_the_suffix() {
        let mut buffer = Buffer::new("a".repeat(20_000));
        let mut index = Index::default();
        index.sync(&buffer, 80);
        index.measure(&buffer, 0, Some(19_999), true);
        buffer.apply(Transaction {
            undo_save: rv_core::UndoSave::Save,
            edits: vec![Edit {
                range: 19_999..19_999,
                text: "日".into(),
            }],
            mark_policy: MarkPolicy::Text,
            cursor_before: Pos::default(),
            cursor_after: Pos::default(),
        });
        index.sync(&buffer, 80);
        let prefix = index.lines.get(&0).unwrap().frontier.byte;
        assert!(prefix > 10_000 && prefix < 19_999);
        assert_eq!(
            index.measure(&buffer, 0, Some(20_002), true),
            measure(buffer.line_content(0).unwrap(), 80, Some(20_002), true)
        );
    }
}
