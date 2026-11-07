use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use rv_view::{Frame, Style};

fn editor(text: &str, pattern: &str, cols: u16) -> Editor {
    let mut editor = Editor::with_text(text.into());
    editor.set_option("hls", OptionValue::Bool(true)).unwrap();
    editor.set_search_pattern(pattern.into());
    for effect in editor.handle(Event::Resize { cols, rows: 8 }) {
        if let Effect::SearchHighlights(request) = effect {
            editor.handle(Event::SearchHighlighted {
                request: request.id,
                result: request.run(|| false).map(|map| map.unwrap()),
            });
        }
    }
    editor
}
fn frame(editor: &Editor) -> Frame {
    let mut frame = Frame::new(0, 0);
    rv_view::render(editor, &mut frame);
    frame
}

#[test]
fn search_colors_wide_characters_tabs_and_wrapped_cells() {
    let editor = editor("日\tx", r"日\t", 4);
    let frame = frame(&editor);
    for row in 0..2 {
        for col in 0..4 {
            assert_eq!(frame.cell(col, row).unwrap().style, Style::Search);
        }
    }
    assert_eq!(frame.cell(0, 2).unwrap().style, Style::Normal);
}

#[test]
fn empty_line_matches_color_one_virtual_space() {
    let editor = editor("ab\n\n日", "$", 12);
    let frame = frame(&editor);
    for (col, row) in [(2, 0), (0, 1), (2, 2)] {
        assert_eq!(frame.cell(col, row).unwrap().style, Style::Search);
        assert_eq!(frame.cell(col + 1, row).unwrap().style, Style::Normal);
    }
}

#[test]
fn a_matching_combining_mark_colors_its_whole_grapheme() {
    let editor = editor("a\u{301}b", "\u{301}", 12);
    let frame = frame(&editor);
    assert_eq!(frame.cell(0, 0).unwrap().style, Style::Search);
    assert_eq!(frame.cell(1, 0).unwrap().style, Style::Normal);
}

#[test]
fn visual_selection_takes_priority_and_editing_clears_stale_color() {
    let mut editor = editor("foo foo", "foo", 12);
    editor.handle(Event::Key(Key::Char('v')));
    let selected = frame(&editor);
    assert_eq!(selected.cell(0, 0).unwrap().style, Style::Visual);
    assert_eq!(selected.cell(1, 0).unwrap().style, Style::Search);
    editor.handle(Event::Key(Key::Escape));
    editor.handle(Event::Key(Key::Char('x')));
    let stale = frame(&editor);
    assert!((0..12).all(|col| stale.cell(col, 0).unwrap().style != Style::Search));
}

#[test]
fn incsearch_paints_the_current_wide_match_and_cancel_restores_saved_search() {
    let mut editor = editor("日本 x 日本", "x", 20);
    editor.set_option("is", OptionValue::Bool(true)).unwrap();
    for c in "/日本".chars() {
        for effect in editor.handle(Event::Key(Key::Char(c))) {
            if let Effect::SearchHighlights(request) = effect {
                editor.handle(Event::SearchHighlighted {
                    request: request.id,
                    result: request.run(|| false).map(|result| result.unwrap()),
                });
            }
        }
    }
    let preview = frame(&editor);
    for col in 7..11 {
        assert_eq!(preview.cell(col, 0).unwrap().style, Style::IncSearch);
    }
    for col in 0..4 {
        assert_eq!(preview.cell(col, 0).unwrap().style, Style::Search);
    }
    for effect in editor.handle(Event::Key(Key::Escape)) {
        if let Effect::SearchHighlights(request) = effect {
            editor.handle(Event::SearchHighlighted {
                request: request.id,
                result: request.run(|| false).map(|result| result.unwrap()),
            });
        }
    }
    let restored = frame(&editor);
    assert_eq!(restored.cell(5, 0).unwrap().style, Style::Search);
    assert!((0..20).all(|col| restored.cell(col, 0).unwrap().style != Style::IncSearch));
}

#[test]
fn indexed_preview_scrolls_to_the_grapheme_containing_a_native_byte_end() {
    let text = format!("z\n{}ẞ{}", "a".repeat(9), "b".repeat(5000));
    let mut editor = editor(&text, "missing", 10);
    editor.set_option("is", OptionValue::Bool(true)).unwrap();
    editor.handle(Event::Resize { cols: 10, rows: 2 });
    for c in r"/ß\c".chars() {
        for effect in editor.handle(Event::Key(Key::Char(c))) {
            if let Effect::SearchHighlights(request) = effect {
                editor.handle(Event::SearchHighlighted {
                    request: request.id,
                    result: request.run(|| false).map(|result| result.unwrap()),
                });
            }
        }
    }
    assert_eq!(editor.cursor(), (1, 11));
    let mut renderer = rv_view::Renderer::default();
    renderer.prepare(&mut editor);
    let window = editor.window(editor.active_window_id()).unwrap();
    assert_eq!((window.topline(), window.top_screen_row()), (1, 0));
    let mut frame = Frame::new(0, 0);
    renderer.render(&editor, &mut frame);
    assert_eq!(frame.cell(9, 0).unwrap().style, Style::IncSearch);
}
