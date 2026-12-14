use crate::{Cell, Frame, Style};
use rv_engine::Editor;
use unicode_segmentation::UnicodeSegmentation;

pub(super) fn paint(editor: &Editor, frame: &mut Frame) {
    let Some(menu) = editor.command_palette() else {
        return;
    };
    let (cols, rows) = frame.dimensions();
    if cols == 0 || rows == 0 {
        return;
    }
    let width = cols.min(68);
    let left = (cols - width) / 2;
    let height = rows.min(13);
    let top = (rows - height) / 3;
    let header = u16::from(height >= 3);
    let footer = u16::from(height >= 5);
    let visible = usize::from(height - header - footer - 1);
    let selected = menu.selected();
    let count = menu.items().len();
    let first = selected
        .saturating_sub(visible / 2)
        .min(count.saturating_sub(visible));
    let line = |frame: &mut Frame, row, text: &str, style| {
        if left > 0 && frame.cell(left, row).is_some_and(|c| c.width == 0) {
            frame.set_cell(left - 1, row, Cell::default());
        }
        if frame.cell(left + width, row).is_some_and(|c| c.width == 0) {
            frame.set_cell(left + width, row, Cell::default());
        }
        for col in 0..width {
            let i = usize::from(col);
            frame.set_cell_parts(
                left + col,
                row,
                text.get(i..i + 1).unwrap_or(" "),
                1,
                None,
                style,
            );
        }
    };
    if header > 0 {
        let position = if count == 0 { 0 } else { selected + 1 };
        let counter = format!("{position}/{count} ");
        let space = usize::from(width).saturating_sub(counter.len());
        line(
            frame,
            top,
            &format!("{:<space$}{counter}", " Command palette"),
            Style::StatusLine,
        );
    }
    let input = top + header;
    let query = menu.query();
    line(frame, input, " > ", Style::Normal);
    let mut used = 0;
    let mut start = query.len();
    for (i, glyph) in query.grapheme_indices(true).rev() {
        let size = editor.ambiwidth().width(glyph).max(1);
        if used + size > usize::from(width.saturating_sub(4)) {
            break;
        }
        used += size;
        start = i;
    }
    let mut cursor = left + 3.min(width - 1);
    for glyph in query[start..].graphemes(true) {
        let size = editor.ambiwidth().width(glyph).max(1) as u16;
        crate::put_history_cell(frame, cursor, input, Cell::new(glyph, size));
        cursor += size;
    }
    frame.set_cursor(Some((cursor, input)));
    let mut items = menu.items().skip(first);
    for offset in 0..visible {
        let row = input + 1 + offset as u16;
        let Some(entry) = items.next() else {
            line(
                frame,
                row,
                if count == 0 && offset == 0 {
                    "   No matching commands"
                } else {
                    ""
                },
                Style::PopupMenu,
            );
            continue;
        };
        let active = first + offset == selected;
        let marker = if active { ">" } else { " " };
        let style = if active {
            Style::PopupMenuSelected
        } else {
            Style::PopupMenu
        };
        let suffix = if entry.run { "" } else { " ..." };
        let command = format!(":{}{suffix}", entry.command);
        let text = if entry.label.is_empty() || width < 48 {
            format!(" {marker} {command}")
        } else {
            format!(" {marker} {:<26} {command}", entry.label)
        };
        line(frame, row, &text, style);
    }
    if footer > 0 {
        line(
            frame,
            top + height - 1,
            " Up/Down select   Enter choose   Tab edit   Esc cancel",
            Style::StatusLineNC,
        );
    }
}
