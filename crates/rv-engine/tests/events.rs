use rv_engine::{Editor, Effect, Event, Key, TimerId};

#[test]
fn quit_requests_an_effect() {
    let mut editor = Editor::default();
    editor.handle(Event::Key(Key::Char(':')));
    editor.handle(Event::Key(Key::Char('q')));
    assert_eq!(editor.handle(Event::Key(Key::Enter)), vec![Effect::Quit]);
}

#[test]
fn resize_updates_dimensions_without_effects() {
    let mut editor = Editor::default();
    assert!(
        editor
            .handle(Event::Resize {
                cols: 120,
                rows: 40
            })
            .is_empty()
    );
    assert_eq!(editor.dimensions(), (120, 40));
}

#[test]
fn unknown_timer_does_not_change_editor() {
    let mut editor = Editor::default();
    assert!(editor.handle(Event::Timer(TimerId(7))).is_empty());
    assert_eq!(editor.dimensions(), (80, 24));
}

#[test]
fn command_input_can_be_cancelled_and_corrected() {
    let mut editor = Editor::default();
    editor.handle(Event::Key(Key::Char(':')));
    editor.handle(Event::Key(Key::Char('x')));
    assert_eq!(editor.command_line(), Some("x"));
    editor.handle(Event::Key(Key::Backspace));
    assert_eq!(editor.command_line(), Some(""));
    editor.handle(Event::Key(Key::Escape));
    assert_eq!(editor.command_line(), None);
}

#[test]
fn cursor_is_stored_as_line_and_byte_at_grapheme_boundaries() {
    let mut editor = Editor::with_text("日\ne\u{301}x".into());
    editor.set_cursor(rv_core::Pos { line: 1, byte: 2 });
    assert_eq!(editor.cursor(), (1, 0));
    editor.set_cursor(rv_core::Pos { line: 1, byte: 3 });
    assert_eq!(editor.cursor(), (1, 3));
    editor.set_cursor(rv_core::Pos { line: 99, byte: 99 });
    assert_eq!(editor.cursor(), (1, 4));
}

#[test]
fn active_window_references_its_buffer_in_the_arenas() {
    let mut editor = Editor::with_text("日本語".into());
    let id = editor.active_window_id();
    let window = editor.window(id).unwrap();
    assert_eq!(window.topline(), 0);
    assert_eq!(
        editor.buffer_by_id(window.buffer_id()).unwrap().text(),
        "日本語"
    );
    editor.set_cursor(rv_core::Pos { line: 0, byte: 3 });
    assert_eq!(
        editor.window(id).unwrap().cursor(),
        rv_core::Pos { line: 0, byte: 3 }
    );
}
