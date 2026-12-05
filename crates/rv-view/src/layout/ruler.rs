use super::{Cell, Frame, Style, mode_tab_end};
use rv_engine::Editor;

pub(crate) fn render_ruler(editor: &Editor, frame: &mut Frame, status_line: bool) {
    let Some(viewport) = frame.ruler_viewport.as_ref() else {
        return;
    };
    let (columns, rows) = frame.dimensions();
    let Some(row) = rows.checked_sub(if status_line { 2 } else { 1 }) else {
        return;
    };
    let start = editor.ruler_column().min(columns);
    let width = usize::from(columns - start);
    let buffer = editor.presentation_buffer();
    let line = if buffer.is_empty_buffer() {
        0
    } else {
        editor.presentation_cursor().0 + 1
    };
    let display = frame
        .ruler_virtual_column
        .filter(|_| editor.command_line().is_none());
    let Some((column, display)) = editor.ruler_cursor_columns(display, mode_tab_end(editor)) else {
        return;
    };
    let label_end = width.saturating_sub(usize::from(!status_line));
    let text = ruler_text(
        line,
        column,
        display,
        viewport.clone(),
        buffer.line_count(),
        label_end,
    );
    let style = if status_line {
        Style::StatusLine
    } else {
        Style::Normal
    };
    for (offset, ch) in text
        .chars()
        .chain(std::iter::repeat(' '))
        .take(width)
        .enumerate()
    {
        let mut cell = Cell::new(ch.to_string(), 1);
        cell.style = style;
        frame.set_cell(start + offset as u16, row, cell);
    }
}

/// `line,col[-virtcol]` followed by the relative position, right-aligned to
/// `label_end` columns when both fit.
pub(super) fn ruler_text(
    line: usize,
    column: usize,
    display: usize,
    viewport: std::ops::Range<usize>,
    line_count: usize,
    label_end: usize,
) -> String {
    let mut text = if column == display {
        format!("{line},{column}")
    } else {
        format!("{line},{column}-{display}")
    };
    let above = viewport.start;
    let below = line_count.saturating_sub(viewport.end);
    let position = match (above, below) {
        (0, 0) => "All".into(),
        (0, _) => "Top".into(),
        (_, 0) => "Bot".into(),
        _ => {
            let distance = above + below;
            let percentage = if above > 1_000_000 {
                above / (distance / 100)
            } else {
                above * 100 / distance
            };
            format!("{percentage:2}%")
        }
    };
    if text.len() + position.len() < label_end {
        text.extend(std::iter::repeat_n(
            ' ',
            label_end - text.len() - position.len(),
        ));
        text.push_str(&position);
    }
    text
}
