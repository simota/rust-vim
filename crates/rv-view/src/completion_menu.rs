//! The Insert completion menu (Vim's popup menu): drawn below the completed
//! word, or above it when there is no room, with the selected item highlighted.
use crate::{Cell, Frame, Style};
use rv_engine::Editor;
use unicode_segmentation::UnicodeSegmentation;

pub(crate) fn paint(editor: &Editor, frame: &mut Frame) {
    let Some(menu) = editor.insert_completion_menu() else {
        return;
    };
    let Some((cursor_col, cursor_row)) = frame.cursor() else {
        return;
    };
    let (cols, rows) = editor.dimensions();
    let text_rows = rows.saturating_sub(1 + editor.status_line_rows());
    // Screen column of the start of the completed word on the cursor row.
    let line = editor.buffer().line(menu.start.line).unwrap_or_default();
    let cursor = editor.cursor();
    let typed = line
        .get(menu.start.byte..cursor.1.min(line.len()))
        .unwrap_or_default();
    let start_col = cursor_col.saturating_sub(editor.ambiwidth().width(typed) as u16);
    let item_width = menu
        .items
        .iter()
        .map(|item| editor.ambiwidth().width(item))
        .max()
        .unwrap_or(0)
        .min(usize::from(cols.saturating_sub(2)));
    // A leading blank, then the items padded to at least Vim's 'pumwidth' (15).
    let width = (item_width.max(15) + 1) as u16;
    let below = text_rows.saturating_sub(cursor_row + 1);
    let above = cursor_row;
    let wanted = u16::try_from(menu.items.len()).unwrap_or(u16::MAX);
    let (first_row, height) = if below >= wanted.min(8) || below >= above {
        (cursor_row + 1, wanted.min(below))
    } else {
        let height = wanted.min(above);
        (cursor_row - height, height)
    };
    if height == 0 {
        return;
    }
    // Keep the selected item visible.
    let top = menu.selected.map_or(0, |selected| {
        selected.saturating_sub(usize::from(height) - 1)
    });
    let left = start_col.saturating_sub(1).min(cols.saturating_sub(width));
    for (offset, item) in menu
        .items
        .iter()
        .skip(top)
        .take(usize::from(height))
        .enumerate()
    {
        let row = first_row + offset as u16;
        let style = if menu.selected == Some(top + offset) {
            Style::PopupMenuSelected
        } else {
            Style::PopupMenu
        };
        let mut col = left;
        let put = |frame: &mut Frame, text: &str, col: &mut u16| {
            let w = editor.ambiwidth().width(text).max(1) as u16;
            if *col + w > left + width || *col + w > cols {
                return false;
            }
            let mut cell = Cell::new(text, w);
            cell.style = style;
            crate::put_history_cell(frame, *col, row, cell);
            *col += w;
            true
        };
        let selected = editor.guide_enabled() && style == Style::PopupMenuSelected;
        put(frame, if selected { ">" } else { " " }, &mut col);
        for glyph in item.graphemes(true) {
            if !put(frame, glyph, &mut col) {
                break;
            }
        }
        while col < left + width && col < cols {
            put(frame, " ", &mut col);
        }
    }
}
