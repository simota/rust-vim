use crate::{Cell, Frame, Style};
use rv_engine::{Ambiwidth, Editor, format_native_message};
use unicode_segmentation::UnicodeSegmentation;

pub(super) fn render(editor: &Editor, frame: &mut Frame) {
    let Some(menu) = editor.command_completion_menu() else {
        return;
    };
    let (columns, rows) = frame.dimensions();
    let Some(row) = usize::from(rows).checked_sub(editor.command_line_display_rows() + 1) else {
        return;
    };
    let row = row as u16;
    let columns = usize::from(columns);
    let ambiwidth = editor.ambiwidth();
    let labels: Vec<_> = menu
        .matches
        .iter()
        .map(|candidate| {
            let bytes = candidate.to_bytes();
            let bytes = if menu.show_tail {
                let stem = bytes.strip_suffix(b"/").unwrap_or(&bytes);
                let start = stem
                    .iter()
                    .rposition(|&byte| byte == b'/')
                    .map_or(0, |i| i + 1);
                &bytes[start..]
            } else {
                &bytes
            };
            format_native_message(bytes, false)
        })
        .collect();
    let widths: Vec<_> = labels
        .iter()
        .map(|label| ambiwidth.width(label.display()))
        .collect();
    let last = widths.len() - 1;
    let index = menu.selected.unwrap_or(0);
    let mut first = index;
    let mut used = widths[index] + if index == last { 0 } else { 3 };
    while first > 0 {
        let start = first - 1;
        let left_marker = if start == 0 { 0 } else { 2 };
        if used + widths[start] + 2 + left_marker > columns {
            break;
        }
        used += widths[start] + 2;
        first = start;
    }
    for column in 0..columns as u16 {
        frame.set_cell(
            column,
            row,
            Cell {
                style: Style::WildMenu,
                ..Cell::default()
            },
        );
    }
    let mut column = 0;
    if first > 0 {
        draw(frame, row, &mut column, "< ", Style::WildMenu, ambiwidth);
    }
    for i in first..=last {
        let separator = if i > first { 2 } else { 0 };
        let right_marker = if i == last { 0 } else { 3 };
        if column + separator + widths[i] + right_marker > columns && i > first {
            draw(frame, row, &mut column, "  >", Style::WildMenu, ambiwidth);
            break;
        }
        if separator != 0 {
            draw(frame, row, &mut column, "  ", Style::WildMenu, ambiwidth);
        }
        let style = if Some(i) == menu.selected {
            Style::Search
        } else {
            Style::WildMenu
        };
        draw(
            frame,
            row,
            &mut column,
            labels[i].display(),
            style,
            ambiwidth,
        );
    }
}

fn draw(
    frame: &mut Frame,
    row: u16,
    column: &mut usize,
    text: &str,
    style: Style,
    ambiwidth: Ambiwidth,
) {
    let columns = usize::from(frame.dimensions().0);
    for glyph in text.graphemes(true) {
        let width = ambiwidth.width(glyph);
        if *column + width > columns || *column >= columns {
            break;
        }
        let mut cell = Cell::new(glyph, width as u16);
        cell.style = style;
        frame.set_cell(*column as u16, row, cell);
        for offset in 1..width {
            frame.set_cell((*column + offset) as u16, row, Cell::new("", 0));
        }
        *column += width;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rv_engine::{CommandLineCompletion, Effect, Event, ExHandler, Key, OptionValue};
    use std::rc::Rc;

    struct Completion;
    impl ExHandler for Completion {
        fn execute(&self, _: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
            Ok(Vec::new())
        }
        fn complete_command_line(&self, _: &Editor, _: &str) -> CommandLineCompletion {
            CommandLineCompletion::Matches {
                start: 0,
                matches: vec!["first".into(), "second".into()],
            }
        }
    }

    #[test]
    fn exactly_the_current_match_receives_the_selection_style() {
        let mut editor = Editor::default().with_ex_handler(Rc::new(Completion));
        editor
            .set_option("wildmenu", OptionValue::Bool(true))
            .unwrap();
        editor.handle(Event::Resize { cols: 20, rows: 8 });
        editor.handle(Event::Key(Key::Char(':')));
        editor.handle(Event::Key(Key::Char('\t')));

        let render_frame = |editor: &Editor| {
            let mut frame = Frame::new(20, 8);
            render(editor, &mut frame);
            frame
        };
        let frame = render_frame(&editor);
        assert_eq!(frame.cell(0, 6).unwrap().style, Style::Search);
        assert_eq!(frame.cell(7, 6).unwrap().style, Style::WildMenu);

        editor.handle(Event::Key(Key::Right));
        let frame = render_frame(&editor);
        assert_eq!(frame.cell(0, 6).unwrap().style, Style::WildMenu);
        assert_eq!(frame.cell(7, 6).unwrap().style, Style::Search);
    }
}
