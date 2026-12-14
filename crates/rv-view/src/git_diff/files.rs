use super::{Frame, GitDiff, Style, paint, width};
use unicode_segmentation::UnicodeSegmentation;

pub(super) struct FileEntry {
    pub name: String,
    pub row: usize,
    pub added: usize,
    pub removed: usize,
}

pub(super) fn tail(text: &str, limit: usize) -> String {
    if width(text) <= limit {
        return text.to_owned();
    }
    if limit == 0 {
        return String::new();
    }
    let mut start = text.len();
    let mut used = 1;
    for (i, g) in text.grapheme_indices(true).rev() {
        used += width(g);
        if used > limit {
            break;
        }
        start = i;
    }
    format!("<{}", &text[start..])
}

fn bar(frame: &mut Frame, y: u16, text: &str, style: Style) {
    let end = paint(frame, y, 0, text, style);
    for x in end as u16..frame.dimensions().0 {
        frame.set_cell_parts(x, y, " ", 1, None, style);
    }
}

impl GitDiff {
    pub fn file_index(&self, top: usize) -> usize {
        self.rows[top].file
    }

    pub fn file_row(&self, index: usize) -> Option<usize> {
        self.files.get(index).map(|f| f.row)
    }

    pub fn matching_files(&self, filter: &str) -> Vec<usize> {
        let needle = filter.to_lowercase();
        self.files
            .iter()
            .enumerate()
            .filter(|(_, f)| needle.is_empty() || f.name.to_lowercase().contains(&needle))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn render_files(
        &self,
        height: u16,
        matches: &[usize],
        selected: usize,
        query: Option<&str>,
    ) -> Frame {
        let mut frame = Frame::new(self.cols, height);
        let cols = usize::from(self.cols);
        let first = u16::from(height >= 3);
        let bottom = height.saturating_sub(1);
        if first > 0 {
            let added: usize = matches.iter().map(|&i| self.files[i].added).sum();
            let removed: usize = matches.iter().map(|&i| self.files[i].removed).sum();
            let title = format!(
                " Files  {}/{}    +{added} -{removed}",
                matches.len(),
                self.files.len()
            );
            bar(&mut frame, 0, &title, Style::DiffFile);
        }
        let space = bottom.saturating_sub(first).max(1);
        let count = if space >= 8 { space / 2 } else { space };
        let start = selected
            .saturating_sub(usize::from(count) / 2)
            .min(matches.len().saturating_sub(usize::from(count)));
        let mut y = first;
        for (i, &index) in matches.iter().enumerate().skip(start).take(count.into()) {
            let file = &self.files[index];
            let style = if i == selected {
                Style::DiffHunk
            } else {
                Style::Normal
            };
            let sign = if i == selected { "> " } else { "  " };
            let plus = format!(" +{} ", file.added);
            let minus = format!(" -{} ", file.removed);
            let stats = plus.len() + minus.len();
            let show = cols >= stats + 12;
            let end = if show { cols - stats } else { cols };
            let name = tail(&file.name, end.saturating_sub(3));
            bar(&mut frame, y, &format!("{sign}{name}"), style);
            if show {
                paint(&mut frame, y, end, &plus, Style::DiffAdded);
                paint(&mut frame, y, end + plus.len(), &minus, Style::DiffRemoved);
            }
            y += 1;
        }
        if let Some(&index) = matches.get(selected) {
            let file = &self.files[index];
            let end = self.file_row(index + 1).unwrap_or(self.rows.len());
            if bottom.saturating_sub(y) >= 3 {
                Self::paint_rows(&mut frame, y..bottom, &self.rows[file.row..end]);
            }
        } else {
            bar(&mut frame, first, " No matching files", Style::ModeMessage);
        }
        if height >= 2 {
            if let Some(filter) = query {
                let value = tail(filter, cols.saturating_sub(2));
                bar(&mut frame, bottom, &format!("/{value}"), Style::StatusLine);
                frame.set_cursor(Some(((width(&value) + 1) as u16, bottom)));
            } else {
                let mut hints = String::from(" Enter open");
                for hint in ["  / filter", "  Esc back", "  j/k select", "  g/G ends"] {
                    if hints.len() + hint.len() <= cols {
                        hints += hint;
                    }
                }
                bar(&mut frame, bottom, &hints, Style::StatusLine);
            }
        }
        frame
    }
}
