use rv_core::{HighlightKind, HighlightSpan, Highlights};
use rv_engine::{Editor, Effect, Event, FileCommand, Key, OptionValue, SplitDirection};
use rv_view::Frame;
use std::fmt::Write;

fn editor(text: &str, cols: u16, rows: u16) -> Editor {
    let mut editor = Editor::with_text(text.into());
    editor.handle(Event::Resize { cols, rows });
    editor
}

fn keys(editor: &mut Editor, text: &str) {
    for character in text.chars() {
        editor.handle(Event::Key(Key::Char(character)));
    }
}

fn describe(editor: &Editor) -> String {
    let mut frame = Frame::new(0, 0);
    rv_view::render(editor, &mut frame);
    let (cols, rows) = frame.dimensions();
    let mut image = format!("dimensions: {cols}x{rows}\ncursor: {:?}\n", frame.cursor());
    for row in 0..rows {
        write!(image, "row {row}:").unwrap();
        for col in 0..cols {
            let cell = frame.cell(col, row).unwrap();
            write!(image, " {:?}/{}:{:?}", cell.text, cell.width, cell.style).unwrap();
            if let Some(native) = cell.native_codepoint {
                write!(image, "(U+{native:X})").unwrap();
            }
        }
        image.push('\n');
    }
    image
}

#[test]
fn wraps_wide_and_combining_text() {
    let editor = editor("ab日e\u{301}語\nx", 5, 5);
    insta::assert_snapshot!(describe(&editor));
}

#[test]
fn combines_visual_search_cursorline_and_syntax_styles() {
    let mut editor = editor("foo x\nfoo y", 10, 5);
    editor
        .set_option("cursorline", OptionValue::Bool(true))
        .unwrap();
    editor
        .set_option("hlsearch", OptionValue::Bool(true))
        .unwrap();
    editor.set_search_pattern("foo".into());
    for effect in editor.handle(Event::Resize { cols: 10, rows: 5 }) {
        if let Effect::SearchHighlights(request) = effect {
            editor.handle(Event::SearchHighlighted {
                request: request.id,
                result: request.run(|| false).map(Option::unwrap),
            });
        }
    }
    let id = editor
        .window(editor.active_window_id())
        .unwrap()
        .buffer_id();
    let snapshot = editor.buffer().snapshot();
    let spans = Highlights::new(vec![HighlightSpan {
        range: 6..11,
        kind: HighlightKind::Keyword,
    }])
    .unwrap();
    editor.set_syntax_highlights(id, &snapshot, spans);
    keys(&mut editor, "v");
    insta::assert_snapshot!(describe(&editor));
}

#[test]
fn draws_independent_cursors_and_number_gutters_in_tabs_and_splits() {
    let mut editor = editor("甲乙\nalpha\nlast", 17, 7);
    editor
        .set_option("number", OptionValue::Bool(true))
        .unwrap();
    editor
        .execute_file_command(FileCommand::TabNew {
            position: None,
            path: None,
        })
        .unwrap();
    editor.select_tab(0).unwrap();
    editor
        .set_option("cursorline", OptionValue::Bool(true))
        .unwrap();
    editor
        .execute_file_command(FileCommand::Split {
            direction: SplitDirection::Vertical,
            size: None,
            path: None,
        })
        .unwrap();
    keys(&mut editor, "j");
    insta::assert_snapshot!(describe(&editor));
}

#[test]
fn shows_literal_command_line_and_body() {
    let mut editor = editor("alpha\nβeta", 11, 5);
    keys(&mut editor, ":set number");
    insta::assert_snapshot!(describe(&editor));
}
