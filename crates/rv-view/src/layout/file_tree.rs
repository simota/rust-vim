use crate::{Cell, Frame, Style, put_history_cell};
use rv_engine::{Ambiwidth, Editor, FileTree, TreeEntry, format_native_message};
use unicode_segmentation::UnicodeSegmentation;

struct Panel<'a> {
    frame: &'a mut Frame,
    right: u16,
    width: Ambiwidth,
}

impl Panel<'_> {
    fn fill(&mut self, row: u16, style: Style) {
        for col in 0..self.right {
            self.frame.set_cell_parts(col, row, " ", 1, None, style);
        }
    }

    fn write(&mut self, row: u16, mut col: u16, text: &str, style: Style) -> u16 {
        for glyph in text.graphemes(true) {
            let size = self.width.width(glyph).max(1) as u16;
            if col + size > self.right {
                break;
            }
            let mut cell = Cell::new(glyph, size);
            cell.style = style;
            put_history_cell(self.frame, col, row, cell);
            col += size;
        }
        col
    }

    fn symbol(&self, glyph: &'static str, fallback: &'static str) -> &'static str {
        if self.width.width(glyph) == 1 {
            glyph
        } else {
            fallback
        }
    }

    fn clipped(
        &mut self,
        row: u16,
        start: u16,
        end: u16,
        text: &str,
        style: Style,
        tail_only: bool,
    ) -> u16 {
        let room = usize::from(end.saturating_sub(start));
        if self.width.width(text) <= room {
            return self.write(row, start, text, style);
        }
        if room == 0 {
            return start;
        }
        let mut used = 1;
        let mut head = 0;
        if !tail_only {
            for (i, glyph) in text.grapheme_indices(true) {
                let w = self.width.width(glyph).max(1);
                if used + w > room.div_ceil(2) {
                    break;
                }
                used += w;
                head = i + glyph.len();
            }
        }
        let mut tail = text.len();
        for (i, glyph) in text.grapheme_indices(true).rev() {
            used += self.width.width(glyph).max(1);
            if used > room {
                break;
            }
            tail = i;
        }
        let x = self.write(row, start, &text[..head], style);
        let x = self.write(row, x, self.symbol("…", "~"), style);
        self.write(row, x, &text[tail..], style)
    }

    fn entry(
        &mut self,
        editor: &Editor,
        tree: &FileTree,
        index: usize,
        row: u16,
        entry: &TreeEntry,
    ) {
        let selected = tree.focused && index == tree.selected;
        let current = !entry.directory && editor.is_known_buffer_path(&entry.path, true);
        let style = if selected {
            Style::TreeSelected
        } else if current {
            Style::TreeCurrent
        } else if entry.directory {
            Style::TreeFolder
        } else {
            Style::TreeBody
        };
        if selected {
            self.fill(row, style);
            self.write(row, 0, self.symbol("▏", ">"), style);
            if tree.query().is_none() {
                self.frame.set_cursor(Some((0, row)));
            }
        }
        let depth = if tree.query().is_some() {
            0
        } else {
            entry.depth.min(usize::from(self.right / 5)) as u16
        };
        let indent = 1 + depth * 2;
        for (offset, has_sibling) in tree.branches(index).take(usize::from(depth)).enumerate() {
            let bar = match (offset, has_sibling) {
                (0, true) => self.symbol("├", "+"),
                (0, false) => self.symbol("└", "\\"),
                (_, true) => self.symbol("│", "|"),
                (_, false) => continue,
            };
            let x = indent - 2 * (offset as u16 + 1);
            self.write(row, x, bar, if selected { style } else { Style::TreeMuted });
        }
        let icon = if entry.expanded {
            self.symbol("▾", "-")
        } else if entry.directory {
            self.symbol("▸", "+")
        } else if current && editor.is_modified() {
            "+"
        } else if current {
            self.symbol("●", "*")
        } else {
            " "
        };
        self.write(row, indent, icon, style);
        let name = format_native_message(entry.path.file_name().unwrap().as_encoded_bytes(), false);
        let end = if entry.status.is_some() {
            self.right - 3
        } else {
            self.right - 1
        };
        self.clipped(row, indent + 2, end, name.display(), style, false);
        if let Some(status) = entry.status {
            let color = match status {
                'A' | '?' => Style::TreeAdded,
                'D' | 'U' => Style::TreeRemoved,
                _ => Style::TreeChanged,
            };
            self.write(
                row,
                self.right - 2,
                &status.to_string(),
                if selected { style } else { color },
            );
        }
    }
}

pub(super) fn paint(editor: &Editor, frame: &mut Frame) {
    let width = editor.file_tree_width();
    if width == 0 {
        return;
    }
    let tree = editor.file_tree().unwrap();
    let top = editor.tab_line_rows();
    let bottom = editor.dimensions().1 - 2;
    let height = editor.file_tree_height();
    let first = tree.first_visible(height);
    let right = width - 1;
    let mut panel = Panel {
        frame,
        right,
        width: editor.ambiwidth(),
    };
    let bar = panel.symbol("│", "|");
    for row in top..=bottom {
        panel.fill(row, Style::TreeBody);
        panel
            .frame
            .set_cell_parts(right, row, bar, 1, None, Style::TreeMuted);
    }
    let title_style = if tree.focused {
        Style::StatusLine
    } else {
        Style::TreeFolder
    };
    panel.fill(top, title_style);
    let count = if tree.is_empty() {
        "0".into()
    } else {
        format!("{}/{}", tree.selected + 1, tree.len())
    };
    let count_x = right.saturating_sub(count.len() as u16 + 1);
    let count_x = if count_x < 8 { right } else { count_x };
    if tree.focused {
        panel.frame.set_cursor(Some((0, top)));
    }
    if let Some(first) = tree.help {
        panel.write(top, 1, "Files / Keys", title_style);
        for (i, (key, action)) in FileTree::HELP
            .iter()
            .skip(first.min(FileTree::HELP.len().saturating_sub(height)))
            .take(height)
            .enumerate()
        {
            panel.write(top + i as u16 + 1, 1, key, Style::TreeCurrent);
            panel.write(top + i as u16 + 1, 7, action, Style::TreeBody);
        }
        panel.write(bottom, 1, "j/k   Esc back", Style::TreeMuted);
        return;
    }
    if let Some(query) = tree.query() {
        panel.write(top, 1, "/", title_style);
        let end = panel.clipped(top, 3, count_x.saturating_sub(2), query, title_style, true);
        panel.frame.set_cursor(Some((end, top)));
    } else {
        let name = tree.root.file_name().unwrap_or(tree.root.as_os_str());
        let name = format_native_message(name.as_encoded_bytes(), false);
        panel.write(top, 1, "Files", title_style);
        if count_x >= 12 {
            panel.clipped(top, 8, count_x - 1, name.display(), title_style, false);
        }
    }
    if count_x < right {
        panel.write(top, count_x, &count, title_style);
    }
    if tree.len() > height {
        let size = (height * height / tree.len()).max(1);
        let start = first * (height - size) / (tree.len() - height);
        for y in start..start + size {
            panel.frame.set_cell_parts(
                right,
                top + 1 + y as u16,
                panel.symbol("┃", "#"),
                1,
                None,
                Style::TreeCurrent,
            );
        }
    }
    for offset in 0..height {
        let index = first + offset;
        let Some(entry) = tree.entry(index) else {
            break;
        };
        panel.entry(editor, tree, index, top + 1 + offset as u16, entry);
    }
    if tree.is_empty() {
        let label = if tree.pending.is_some() {
            "Loading..."
        } else if tree.error.is_some() {
            "Read failed"
        } else if tree.query().is_some() {
            "No matches"
        } else if !tree.entries.is_empty() {
            ". show hidden"
        } else {
            "Empty folder"
        };
        panel.write(top + 1, 1, label, Style::TreeMuted);
    }
    if top + 1 + (height as u16) < bottom
        && let Some(entry) = tree.entry(tree.selected)
    {
        let path = entry.path.strip_prefix(&tree.root).unwrap();
        let label = format_native_message(path.as_os_str().as_encoded_bytes(), false);
        panel.clipped(
            bottom - 1,
            1,
            right - 1,
            label.display(),
            Style::TreeMuted,
            true,
        );
    }
    if let Some(error) = &tree.error {
        panel.write(bottom, 1, error, Style::TreeRemoved);
    } else {
        let hint = if tree.pending.is_some() {
            "Refreshing..."
        } else if tree.query().is_some() {
            if right >= 23 {
                "Enter go  Esc cancel"
            } else {
                "Esc cancel"
            }
        } else if !tree.focused {
            "Ctrl-X ← focus"
        } else if tree.hide_dotfiles {
            ". show hidden"
        } else if right >= 32 {
            "/ filter   f current   ? keys"
        } else if right >= 20 {
            "/ filter   ? keys"
        } else {
            "/ find  ? help"
        };
        panel.write(bottom, 1, hint, Style::TreeCurrent);
    }
}
