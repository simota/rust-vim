use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use rv_view::{Frame, Style};

fn editor(text: &str, columns: u16) -> Editor {
    let mut editor = Editor::with_text(text.into());
    editor.handle(Event::Resize {
        cols: columns,
        rows: 8,
    });
    editor.set_option("cul", OptionValue::Bool(true)).unwrap();
    editor
}

fn frame(editor: &Editor) -> Frame {
    let mut frame = Frame::new(0, 0);
    rv_view::render(editor, &mut frame);
    frame
}

#[test]
fn cursorline_extends_across_wrapped_cells_and_padding() {
    let editor = editor("abcd日x\ny", 5);
    let frame = frame(&editor);
    for row in 0..=1 {
        for col in 0..5 {
            assert_eq!(
                frame.cell(col, row).unwrap().style,
                Style::CursorLine,
                "{col},{row}"
            );
        }
    }
    assert_eq!(frame.cell(0, 2).unwrap().style, Style::Normal);
}

#[test]
fn visual_overrides_search_and_search_overrides_cursorline() {
    let mut editor = editor("foo bar", 12);
    editor.set_option("hls", OptionValue::Bool(true)).unwrap();
    editor.set_search_pattern("foo".into());
    for effect in editor.handle(Event::Resize { cols: 12, rows: 8 }) {
        if let Effect::SearchHighlights(request) = effect {
            editor.handle(Event::SearchHighlighted {
                request: request.id,
                result: request.run(|| false).map(Option::unwrap),
            });
        }
    }
    editor.handle(Event::Key(Key::Char('v')));
    let frame = frame(&editor);
    assert_eq!(frame.cell(0, 0).unwrap().style, Style::Visual);
    assert_eq!(frame.cell(1, 0).unwrap().style, Style::Search);
    assert_eq!(frame.cell(4, 0).unwrap().style, Style::CursorLine);
    assert_eq!(frame.cell(11, 0).unwrap().style, Style::CursorLine);
}

#[test]
fn syntax_is_painted_beneath_cursorline_and_search() {
    use rv_core::{HighlightKind, HighlightSpan, Highlights};
    let mut editor = editor("foo bar\nfoo baz", 12);
    editor.set_option("hls", OptionValue::Bool(true)).unwrap();
    editor.set_search_pattern("foo".into());
    for effect in editor.handle(Event::Resize { cols: 12, rows: 8 }) {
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
    editor.set_syntax_highlights(
        id,
        &snapshot,
        Highlights::new(vec![
            HighlightSpan {
                range: 0..7,
                kind: HighlightKind::Keyword,
            },
            HighlightSpan {
                range: 8..15,
                kind: HighlightKind::String,
            },
        ])
        .unwrap(),
    );
    let styled = frame(&editor);
    assert_eq!(styled.cell(0, 0).unwrap().style, Style::Search);
    assert_eq!(styled.cell(4, 0).unwrap().style, Style::CursorLine);
    assert_eq!(styled.cell(0, 1).unwrap().style, Style::Search);
    assert_eq!(
        styled.cell(4, 1).unwrap().style,
        Style::Syntax(HighlightKind::String)
    );
    editor.handle(Event::Key(Key::Char('x')));
    assert_eq!(frame(&editor).cell(4, 1).unwrap().style, Style::Normal);
}

#[test]
fn number_gutter_and_body_follow_each_windows_cursorline_option() {
    use rv_engine::{FileCommand, OptionTarget, SplitDirection, WindowFocus};

    let mut editor = editor("alpha\nbeta\ngamma\ndelta", 40);
    editor
        .set_option("number", OptionValue::Bool(true))
        .unwrap();
    editor.handle(Event::Key(Key::Char('j')));
    editor
        .execute_file_command(FileCommand::Split {
            direction: SplitDirection::Vertical,
            size: None,
            path: None,
        })
        .unwrap();
    let first = editor.active_window_id();
    editor.handle(Event::Key(Key::Char('j')));
    let styled = frame(&editor);
    for area in editor.window_areas() {
        let line = if area.window == first { 2 } else { 1 };
        assert_eq!(
            styled.cell(area.col + 2, area.row).unwrap().style,
            Style::LineNumber
        );
        assert_eq!(
            styled.cell(area.col + 2, area.row + line).unwrap().style,
            Style::CursorLineNumber
        );
        assert_eq!(
            styled.cell(area.col + 4, area.row + line).unwrap().style,
            Style::CursorLine
        );
    }

    editor
        .set_option_with_target("cul", OptionValue::Bool(false), OptionTarget::Local)
        .unwrap();
    assert!(editor.focus_window(WindowFocus::Previous, None));
    let restyled = frame(&editor);
    for area in editor.window_areas() {
        let (line, style) = if area.window == first {
            (2, Style::LineNumber)
        } else {
            (1, Style::CursorLineNumber)
        };
        assert_eq!(
            restyled.cell(area.col + 2, area.row + line).unwrap().style,
            style
        );
    }
}
