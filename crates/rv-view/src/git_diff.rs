mod files;
use super::{Cell, Frame, Style, put_history_cell};
use files::{FileEntry, tail};
use rv_engine::Ambiwidth;
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

struct Span {
    x: usize,
    text: String,
    style: Style,
    padding: usize,
}

struct Row {
    source: usize,
    paired: Option<usize>,
    file: usize,
    spans: Vec<Span>,
}

impl Row {
    fn write(&mut self, x: usize, text: impl Into<String>, style: Style) {
        self.spans.push(Span {
            x,
            text: text.into(),
            padding: 0,
            style,
        });
    }
}

pub struct GitDiff {
    cols: u16,
    split: bool,
    files: Vec<FileEntry>,
    rows: Vec<Row>,
    hunks: Vec<usize>,
}

fn width(s: &str) -> usize {
    Ambiwidth::Single.width(s)
}

fn clean(text: &str) -> String {
    display_text(text, false)
}

fn display_text(text: &str, show_whitespace: bool) -> String {
    let mut out = String::new();
    let mut col = 0;
    let trailing = text.trim_end_matches([' ', '\t']).len();
    for (index, g) in text.grapheme_indices(true) {
        if show_whitespace && g == " " && index >= trailing {
            out.push('·');
            col += 1;
        } else if g == "\t" {
            let spaces = 4 - col % 4;
            if show_whitespace {
                out.push('→');
                out.push_str(&"   "[..spaces - 1]);
            } else {
                out.push_str(&"    "[..spaces]);
            }
            col += spaces;
        } else if g.chars().any(char::is_control) {
            out.push('�');
            col += 1;
        } else {
            out.push_str(g);
            col += width(g);
        }
    }
    out
}

fn wrap(text: &str, limit: usize) -> Vec<Range<usize>> {
    let mut parts = Vec::new();
    let (mut start, mut col) = (0, 0);
    for (at, g) in text.grapheme_indices(true) {
        let w = width(g);
        if col > 0 && col + w > limit {
            parts.push(start..at);
            start = at;
            col = 0;
        }
        col += w;
    }
    parts.push(start..text.len());
    parts
}

fn hunk_start(text: &str) -> Option<(usize, usize)> {
    let mut fields = text.strip_prefix("@@ -")?.split_whitespace();
    let old = fields.next()?.split(',').next()?.parse().ok()?;
    let new = fields
        .next()?
        .strip_prefix('+')?
        .split(',')
        .next()?
        .parse()
        .ok()?;
    Some((old, new))
}

type Highlights = Vec<Range<usize>>;

fn changed(old: &str, new: &str) -> (Highlights, Highlights) {
    let prefix: usize = old
        .graphemes(true)
        .zip(new.graphemes(true))
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len())
        .sum();
    let suffix: usize = old[prefix..]
        .graphemes(true)
        .rev()
        .zip(new[prefix..].graphemes(true).rev())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len())
        .sum();
    let a = &old[prefix..old.len() - suffix];
    let b = &new[prefix..new.len() - suffix];
    let mut removed = Vec::new();
    let mut added = Vec::new();
    // Bound Myers' worst-case cost for minified files and unrelated long lines.
    if a.len() + b.len() > 1024 {
        if prefix + suffix > 0 {
            if !a.is_empty() {
                removed.push(prefix..prefix + a.len());
            }
            if !b.is_empty() {
                added.push(prefix..prefix + b.len());
            }
        }
        return (removed, added);
    }
    let left: Vec<_> = a.graphemes(true).collect();
    let right: Vec<_> = b.graphemes(true).collect();
    let edits = similar::capture_diff_slices(similar::Algorithm::Myers, &left, &right);
    if prefix + suffix == 0 && edits.len() == 1 {
        return (removed, added);
    }
    let (mut x, mut y) = (prefix, prefix);
    for edit in edits {
        let (tag, before, after) = edit.as_tag_tuple();
        let dx: usize = left[before].iter().map(|s| s.len()).sum();
        let dy: usize = right[after].iter().map(|s| s.len()).sum();
        if tag != similar::DiffTag::Equal {
            if dx > 0 {
                removed.push(x..x + dx);
            }
            if dy > 0 {
                added.push(y..y + dy);
            }
        }
        x += dx;
        y += dy;
    }
    (removed, added)
}

struct Columns {
    pane: usize,
    digits: usize,
    split: bool,
    available: usize,
}

impl Columns {
    fn new(cols: u16, split: bool, max_line: usize) -> Self {
        let pane = if split {
            usize::from(cols.saturating_sub(1)) / 2
        } else {
            usize::from(cols)
        };
        let digits = max_line.to_string().len().max(3);
        let fields = if split { 1 } else { 2 };
        let digits = if pane >= (digits + 1) * fields + 12 {
            digits
        } else {
            0
        };
        let gutter = if digits > 0 { (digits + 1) * fields } else { 0 };
        let available = pane - gutter - if pane >= 4 { 2 } else { 0 };
        Self {
            pane,
            digits,
            split,
            available,
        }
    }
}

struct Code {
    source: usize,
    old: Option<usize>,
    new: Option<usize>,
    text: String,
    emphasis: Highlights,
    note: Option<String>,
}

impl Code {
    fn paint(&self, row: &mut Row, columns: &Columns, right: bool, part: Range<usize>) {
        let Columns {
            pane,
            digits,
            split,
            ..
        } = *columns;
        let x = if right { pane + 1 } else { 0 };
        let (sign, style, strong) = match (self.old, self.new) {
            (None, Some(_)) => ("+ ", Style::DiffAdded, Style::DiffAddedText),
            (Some(_), None) => ("- ", Style::DiffRemoved, Style::DiffRemovedText),
            _ => ("  ", Style::Normal, Style::Normal),
        };
        let number = |n: Option<usize>| match n {
            Some(n) if part.start == 0 => format!("{n:>digits$} "),
            _ => " ".repeat(digits + 1),
        };
        let mut gutter = String::new();
        if digits > 0 {
            if !right {
                gutter += &number(self.old);
            }
            if !split || right {
                gutter += &number(self.new);
            }
        }
        let at = x + gutter.len();
        if !gutter.is_empty() {
            row.write(x, gutter, Style::DiffGutter);
        }
        let marker = if pane < 4 {
            ""
        } else if part.start > 0 {
            "> "
        } else {
            sign
        };
        let mut pos = at + marker.len();
        row.write(at, marker, style);
        let mut cursor = part.start;
        let mut write = |end, color| {
            if cursor < end {
                let s = &self.text[cursor..end];
                row.write(pos, s, color);
                pos += width(s);
                cursor = end;
            }
        };
        for range in &self.emphasis {
            if range.start >= part.end {
                break;
            }
            write(range.start, style);
            write(range.end.min(part.end), strong);
        }
        write(part.end, style);
        if style != Style::Normal && pos < x + pane {
            row.spans.last_mut().unwrap().padding = x + pane - pos;
        }
    }
}

impl GitDiff {
    pub fn new(patch: &str, cols: u16) -> Self {
        Self::layout(patch, cols, None)
    }

    pub fn layout(patch: &str, cols: u16, split: Option<bool>) -> Self {
        let mut view = Self {
            cols,
            split: split.unwrap_or(cols >= 120) && cols >= 64,
            files: Vec::new(),
            rows: Vec::new(),
            hunks: Vec::new(),
        };
        let lines: Vec<_> = patch.lines().collect();
        if lines.is_empty() {
            view.banner(0, "No unstaged changes", Style::ModeMessage);
        }
        let mut start = 0;
        while start < lines.len() {
            let end = (start + 1..lines.len())
                .find(|&i| lines[i].starts_with("diff --"))
                .unwrap_or(lines.len());
            view.file(start, &lines[start..end]);
            start = end;
        }
        view
    }

    fn row(&self, source: usize) -> Row {
        Row {
            source,
            paired: None,
            file: self.files.len().saturating_sub(1),
            spans: Vec::new(),
        }
    }

    fn banner(&mut self, source: usize, text: &str, style: Style) {
        let limit = usize::from(self.cols);
        let text = clean(text);
        for part in wrap(&text, limit) {
            let mut row = self.row(source);
            let s = &text[part];
            row.write(
                0,
                format!("{s}{}", " ".repeat(limit.saturating_sub(width(s)))),
                style,
            );
            self.rows.push(row);
        }
    }

    fn file(&mut self, base: usize, lines: &[&str]) {
        let first = lines
            .iter()
            .position(|s| hunk_start(s).is_some())
            .unwrap_or(lines.len());
        let header = &lines[..first];
        let paths = lines[0].strip_prefix("diff --git ");
        let name = paths
            .map(|paths| {
                paths
                    .split_at_checked(paths.len() / 2)
                    .filter(|(a, b)| b.strip_prefix(' ') == Some(*a))
                    .map_or(paths, |(a, _)| a)
            })
            .or_else(|| lines[0].strip_prefix("diff --cc "))
            .or_else(|| lines[0].strip_prefix("diff --combined "));
        if let Some(name) = name {
            let added = lines[first..].iter().filter(|s| s.starts_with('+')).count();
            let removed = lines[first..].iter().filter(|s| s.starts_with('-')).count();
            self.files.push(FileEntry {
                name: clean(name),
                row: self.rows.len(),
                added,
                removed,
            });
            self.banner(
                base,
                &format!(" {}  {name}   +{added} -{removed}", self.files.len()),
                Style::DiffFile,
            );
        }
        for (i, &s) in header.iter().enumerate() {
            if (i == 0 && name.is_some())
                || paths.is_some()
                    && (s.starts_with("index ") || s.starts_with("--- ") || s.starts_with("+++ "))
            {
                continue;
            }
            self.banner(base + i, s, Style::ModeMessage);
        }
        let mut i = first;
        while i < lines.len() {
            let end = (i + 1..lines.len())
                .find(|&j| hunk_start(lines[j]).is_some())
                .unwrap_or(lines.len());
            self.hunk(base + i, &lines[i..end]);
            i = end;
        }
    }

    fn hunk(&mut self, base: usize, lines: &[&str]) {
        self.hunks.push(self.rows.len());
        self.banner(base, lines[0], Style::DiffHunk);
        let (mut old, mut new) = hunk_start(lines[0]).unwrap();
        let columns = Columns::new(
            self.cols,
            self.split,
            old.max(new).saturating_add(lines.len()),
        );
        let mut i = 1;
        while i < lines.len() {
            let mut take = |i: usize, before: bool, after: bool| {
                let code = Code {
                    source: base + i,
                    old: before.then_some(old),
                    new: after.then_some(new),
                    text: display_text(&lines[i][1..], before != after),
                    note: lines
                        .get(i + 1)
                        .filter(|s| s.starts_with("\\ "))
                        .map(|s| clean(s)),
                    emphasis: Vec::new(),
                };
                old += usize::from(before);
                new += usize::from(after);
                code
            };
            if lines[i].starts_with(' ') {
                let context = take(i, true, true);
                self.code(Some(&context), self.split.then_some(&context), &columns);
                i += 1 + usize::from(context.note.is_some());
            } else if lines[i].starts_with(['-', '+']) {
                let mut minus = Vec::new();
                let mut plus = Vec::new();
                while i < lines.len() && lines[i].starts_with('-') {
                    let code = take(i, true, false);
                    i += 1 + usize::from(code.note.is_some());
                    minus.push(code);
                }
                while i < lines.len() && lines[i].starts_with('+') {
                    let code = take(i, false, true);
                    i += 1 + usize::from(code.note.is_some());
                    plus.push(code);
                }
                for (a, b) in minus.iter_mut().zip(&mut plus) {
                    (a.emphasis, b.emphasis) = changed(&a.text, &b.text);
                }
                if self.split {
                    for j in 0..minus.len().max(plus.len()) {
                        self.code(minus.get(j), plus.get(j), &columns);
                    }
                } else {
                    for code in minus.iter().chain(&plus) {
                        self.code(Some(code), None, &columns);
                    }
                }
            } else {
                self.banner(base + i, lines[i], Style::DiffGutter);
                i += 1;
            }
        }
    }

    fn code(&mut self, left: Option<&Code>, right: Option<&Code>, columns: &Columns) {
        enum Part {
            Text(Range<usize>),
            Note(Range<usize>),
        }
        let parts = |side: Option<&Code>| {
            let mut ranges = Vec::new();
            if let Some(code) = side {
                ranges.extend(
                    wrap(&code.text, columns.available)
                        .into_iter()
                        .map(Part::Text),
                );
                if let Some(note) = &code.note {
                    ranges.extend(wrap(note, columns.pane).into_iter().map(Part::Note));
                }
            }
            ranges
        };
        let a = parts(left);
        let b = parts(right);
        for i in 0..a.len().max(b.len()) {
            let mut row = self.row(left.or(right).unwrap().source);
            row.paired = right.map(|code| code.source);
            if self.split {
                row.write(columns.pane, "|", Style::DiffGutter);
            }
            for (is_right, code, ranges) in [(false, left, &a), (true, right, &b)] {
                if let (Some(code), Some(range)) = (code, ranges.get(i)) {
                    match range {
                        Part::Text(range) => code.paint(&mut row, columns, is_right, range.clone()),
                        Part::Note(range) => {
                            let x = if is_right { columns.pane + 1 } else { 0 };
                            row.write(
                                x,
                                &code.note.as_ref().unwrap()[range.clone()],
                                Style::DiffGutter,
                            );
                        }
                    }
                }
            }
            self.rows.push(row);
        }
    }

    pub fn is_split(&self) -> bool {
        self.split
    }
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }
    pub fn source_line(&self, row: usize) -> usize {
        self.rows[row].source
    }
    pub fn first_row(&self, line: usize) -> usize {
        let index = self.rows.partition_point(|row| row.source < line);
        if self.split
            && self.rows.get(index).is_none_or(|row| row.source != line)
            && let Some(paired) = self.rows[..index]
                .iter()
                .position(|r| r.paired == Some(line))
        {
            return paired;
        }
        index.min(self.rows.len() - 1)
    }
    pub fn next_hunk(&self, top: usize) -> usize {
        self.hunks.iter().copied().find(|&i| i > top).unwrap_or(top)
    }
    pub fn previous_hunk(&self, top: usize) -> usize {
        self.hunks
            .iter()
            .rev()
            .copied()
            .find(|&i| i < top)
            .unwrap_or(0)
    }

    fn paint_rows(frame: &mut Frame, ys: Range<u16>, rows: &[Row]) {
        for (y, row) in ys.zip(rows) {
            for span in &row.spans {
                let end = paint(frame, y, span.x, &span.text, span.style);
                for x in end..end + span.padding {
                    frame.set_cell_parts(x as u16, y, " ", 1, None, span.style);
                }
            }
        }
    }

    pub fn render(&self, top: usize, height: u16) -> Frame {
        let mut frame = Frame::new(self.cols, height);
        let body = height.saturating_sub(1).max(1);
        Self::paint_rows(&mut frame, 0..body, &self.rows[top..]);
        if height > 1 {
            let cols = usize::from(self.cols);
            let mut status = if cols < 32 {
                format!(" {}/{}", top + 1, self.rows.len())
            } else {
                format!(" git diff  {}/{} ", top + 1, self.rows.len())
            };
            if let Some(file) = self.files.get(self.rows[top].file) {
                let room = cols.saturating_sub(status.len() + 18);
                if room > 1 {
                    status.push(' ');
                    status += &tail(&file.name, room);
                }
            }
            for hint in [
                "  q quit",
                "  f files",
                "  n/p hunk",
                "  s layout",
                "  [/] file",
                "  j/k scroll",
                "  g/G ends",
            ] {
                if (hint == "  s layout" && self.cols < 64)
                    || (self.files.is_empty() && matches!(hint, "  f files" | "  [/] file"))
                {
                    continue;
                }
                if width(&status) + hint.len() <= cols {
                    status += hint;
                }
            }
            status += &" ".repeat(cols.saturating_sub(width(&status)));
            paint(&mut frame, body, 0, &status, Style::StatusLine);
        }
        frame
    }
}

fn paint(frame: &mut Frame, y: u16, mut x: usize, text: &str, style: Style) -> usize {
    for glyph in text.graphemes(true) {
        let w = width(glyph);
        if x + w > usize::from(frame.dimensions().0) {
            break;
        }
        if w > 0 {
            let mut cell = Cell::new(glyph, w as u16);
            cell.style = style;
            put_history_cell(frame, x as u16, y, cell);
            x += w;
        }
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    const PATCH: &str = "diff --git 日本 語.rs 日本 語.rs\nindex a..b\n--- 日本 語.rs\n+++ 日本 語.rs\n@@ -7,2 +9,3 @@ fn main\n-foo(旧)\n+foo(新)\n+extra\n same\n@@ -20 +23 @@\n--- old\n+++ new";

    fn line(frame: &Frame, y: u16) -> String {
        (0..frame.dimensions().0)
            .map(|x| frame.cell(x, y).unwrap().text.as_str())
            .collect::<String>()
            .trim_end()
            .to_owned()
    }

    #[test]
    fn unified_keeps_headers_separate_from_code_and_tracks_both_line_numbers() {
        let view = GitDiff::new(PATCH, 80);
        let frame = view.render(0, 12);
        assert_eq!(line(&frame, 0), " 1  日本 語.rs   +3 -2");
        assert_eq!(line(&frame, 2), "  7     - foo(旧)");
        assert_eq!(line(&frame, 3), "      9 + foo(新)");
        assert_eq!(line(&frame, 5), "  8  11   same");
        assert_eq!(line(&frame, 7), " 20     - -- old");
        assert_eq!(line(&frame, 8), "     23 + ++ new");
        assert_eq!(frame.cell(14, 2).unwrap().style, Style::DiffRemovedText);
        assert_eq!(frame.cell(14, 3).unwrap().style, Style::DiffAddedText);
        assert_eq!(frame.cell(16, 3).unwrap().style, Style::DiffAdded);
        assert_eq!(frame.cell(79, 2).unwrap().style, Style::DiffRemoved);
        assert_eq!(view.next_hunk(1), 6);
        assert_eq!(view.previous_hunk(6), 1);
    }

    #[test]
    fn split_pairs_replacements_and_leaves_missing_side_empty() {
        let view = GitDiff::new(PATCH, 120);
        assert!(view.is_split());
        let frame = view.render(0, 10);
        assert!(line(&frame, 2).starts_with("  7 - foo(旧)"));
        assert!(line(&frame, 2).ends_with("|  9 + foo(新)"));
        assert_eq!(line(&frame, 3).trim_start(), "| 10 + extra");
        assert_eq!(view.first_row(6), 2);
        assert_eq!(view.first_row(7), 3);
        assert!(GitDiff::layout(PATCH, 80, Some(true)).is_split());
        assert!(!GitDiff::layout(PATCH, 63, Some(true)).is_split());
        assert!(!GitDiff::layout(PATCH, 120, Some(false)).is_split());
    }

    #[test]
    fn wraps_wide_text_and_keeps_terminal_controls_out_of_cells() {
        let patch = "abc日本\n\x1b[2J";
        let view = GitDiff::new(patch, 4);
        let frame = view.render(0, 4);
        assert_eq!(frame.cell(0, 1).unwrap().text, "日");
        assert_eq!(frame.cell(1, 1).unwrap().width, 0);
        assert_eq!(frame.cell(2, 1).unwrap().text, "本");
        assert_eq!(frame.cell(0, 2).unwrap().text, "�");
        assert_eq!(GitDiff::new(patch, 10).first_row(view.source_line(2)), 1);
    }

    #[test]
    fn wrapped_pairs_keep_graphemes_aligned_and_resume_with_the_next_line() {
        let patch = format!(
            "@@ -1,2 +1,2 @@\n-{}x\n+{}y\n next",
            "あ".repeat(15),
            "あ".repeat(15)
        );
        let view = GitDiff::layout(&patch, 64, Some(true));
        let frame = view.render(0, 6);
        assert_eq!(
            line(&frame, 2).trim_start(),
            "> あああx                  |    > あああy"
        );
        assert!(line(&frame, 3).ends_with("|  2   next"));
        assert_eq!(frame.cell(12, 2).unwrap().style, Style::DiffRemovedText);
        assert_eq!(frame.cell(44, 2).unwrap().style, Style::DiffAddedText);
    }

    #[test]
    fn eof_notes_do_not_separate_paired_changes() {
        let patch =
            "@@ -1 +1 @@\n-abc\n\\ No newline at end of file\n+abd\n\\ No newline at end of file";
        let frame = GitDiff::new(patch, 120).render(0, 6);
        assert!(line(&frame, 1).ends_with("|  1 + abd"));
        assert_eq!(line(&frame, 2).matches("No newline").count(), 2);
        assert_eq!(display_text("\tHello  ", true), "→   Hello··");
        assert_eq!(display_text("日\t本", false), "日  本");
    }

    #[test]
    fn binary_and_mode_changes_keep_their_metadata() {
        let patch = "diff --git a a\nold mode 100644\nnew mode 100755\ndiff --git b b\nBinary files b and b differ";
        let frame = GitDiff::new(patch, 60).render(0, 7);
        assert_eq!(line(&frame, 1), "old mode 100644");
        assert_eq!(line(&frame, 4), "Binary files b and b differ");
    }

    #[test]
    fn independent_edits_leave_intervening_graphemes_unhighlighted() {
        let patch = "@@ -1 +1 @@\n-x=1 + 日本語 + 2\n+x=3 + 日本語 + 4";
        let view = GitDiff::new(patch, 80);
        let frame = view.render(0, 4);
        for (x, style) in [
            (12, Style::DiffAddedText),
            (16, Style::DiffAdded),
            (25, Style::DiffAddedText),
        ] {
            assert_eq!(frame.cell(x, 2).unwrap().style, style);
        }
        let long = format!("foo{}bar", "x".repeat(1200));
        let (left, right) = changed(&long, "foo!bar");
        assert_eq!(left.first(), Some(&(3..1203)));
        assert_eq!(right.first(), Some(&(3..4)));
    }

    #[test]
    fn file_list_limits_preview_to_selection_and_filters_paths() {
        let patch = format!("diff --git a a\n@@ -1 +1 @@\n-old\n+new\n{PATCH}");
        let view = GitDiff::new(&patch, 60);
        let all = view.matching_files("");
        let frame = view.render_files(16, &all, 0, None);
        assert_eq!(line(&frame, 0), " Files  2/2    +4 -3");
        assert!(line(&frame, 1).starts_with("> a "));
        assert!(line(&frame, 6).ends_with("+ new"));
        assert!(line(&frame, 7).is_empty());
        let matches = view.matching_files("語.RS");
        assert_eq!(matches, [1]);
        let filtered = view.render_files(16, &matches, 0, Some("語.RS"));
        assert!(line(&filtered, 1).starts_with("> 日本 語.rs"));
        assert_eq!(filtered.cursor(), Some((6, 15)));
        assert_eq!(view.file_index(view.file_row(1).unwrap()), 1);
        assert_eq!(
            line(&view.render_files(5, &[], 0, Some("x")), 1),
            " No matching files"
        );
    }

    #[test]
    fn narrow_file_list_keeps_the_selection_and_filename_visible() {
        let patch: String = (0..20)
            .map(|i| format!("diff --git long/日本語/{i}.rs long/日本語/{i}.rs\n"))
            .collect();
        let view = GitDiff::new(&patch, 12);
        let frame = view.render_files(5, &view.matching_files(""), 19, None);
        assert!(line(&frame, 3).starts_with("> <"));
        assert!(line(&frame, 3).ends_with("19.rs"));
    }

    #[test]
    fn empty_patch_has_a_visible_message() {
        let frame = GitDiff::new("", 20).render(0, 1);
        assert_eq!(line(&frame, 0), "No unstaged changes");
    }
}
