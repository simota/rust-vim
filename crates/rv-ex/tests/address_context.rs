use rv_engine::{Editor, Event, ExHandler, Key};

fn invalid_context() -> Editor {
    let mut editor = Editor::with_text("abcdef\n \tsecond\nthird\nfourth\nlast".into());
    assert_eq!(
        rv_ex::Executor.execute(&mut editor, "-3;.+5").unwrap_err(),
        "E1247: Line number out of range"
    );
    assert_eq!(editor.cursor(), (0, 0));
    editor
}
fn keys(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
}
#[test]
fn print_after_a_semicolon_error_uses_the_retained_invalid_line() {
    let mut editor = invalid_context();
    assert_eq!(
        rv_ex::Executor.execute(&mut editor, "print").unwrap_err(),
        "E16: Invalid range"
    );
    assert_eq!(editor.message(), Some("E16: Invalid range"));
    assert!(editor.message_keeps_text_cursor());
    assert_eq!(editor.cursor(), (0, 0));
}
#[test]
fn down_from_a_negative_line_does_not_move_the_projected_cursor_prematurely() {
    let mut editor = invalid_context();
    keys(&mut editor, "j");
    assert_eq!(editor.cursor(), (0, 0));
    assert!(rv_ex::Executor.execute(&mut editor, "print").is_err());
}
#[test]
fn horizontal_and_cancel_keys_keep_the_invalid_ex_context() {
    for key in ['h', 'l', 'k', '\x1b', '\x0c'] {
        let mut editor = invalid_context();
        keys(&mut editor, &key.to_string());
        assert_eq!(
            rv_ex::Executor.execute(&mut editor, "print").unwrap_err(),
            "E16: Invalid range",
            "{key:?}"
        );
    }
}
#[test]
fn counted_down_motion_counts_from_the_signed_line() {
    let mut editor = invalid_context();
    keys(&mut editor, "4j");
    assert_eq!(editor.cursor(), (1, 0));
    rv_ex::Executor.execute(&mut editor, "print").unwrap();
    assert_eq!(editor.message(), Some("        second"));
}
#[test]
fn relative_addresses_after_the_error_use_the_signed_origin() {
    let mut editor = invalid_context();
    assert_eq!(
        rv_ex::Executor.execute(&mut editor, ".+3").unwrap_err(),
        "E1247: Line number out of range"
    );
    assert_eq!(editor.cursor(), (0, 0));
}
#[test]
fn an_absolute_address_restores_a_valid_current_line() {
    let mut editor = invalid_context();
    rv_ex::Executor.execute(&mut editor, "1").unwrap();
    rv_ex::Executor.execute(&mut editor, "print").unwrap();
    assert_eq!(editor.message(), Some("abcdef"));
}

#[test]
fn an_explicit_whole_buffer_range_recovers_from_an_invalid_current_line() {
    let mut editor = invalid_context();
    rv_ex::Executor.execute(&mut editor, "%print").unwrap();
    assert_eq!(editor.cursor(), (4, 0));
    assert!(editor.history_output().is_some());
}

#[test]
fn a_search_from_the_invalid_line_reports_wrapping_before_restoring_the_cursor() {
    let mut editor = invalid_context();
    keys(&mut editor, "/third");
    editor.handle(Event::Key(Key::Enter));
    assert_eq!(editor.cursor(), (2, 0));
    assert_eq!(
        editor.message(),
        Some("search hit BOTTOM, continuing at TOP")
    );
    rv_ex::Executor.execute(&mut editor, "print").unwrap();
    assert_eq!(editor.message(), Some("third"));
}
#[test]
fn normal_undo_restores_a_valid_current_line_even_on_the_same_projected_row() {
    let mut editor = Editor::with_text("abcdef\nlast".into());
    keys(&mut editor, "x");
    assert!(rv_ex::Executor.execute(&mut editor, "-3;.+5").is_err());
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "abcdef\nlast");
    rv_ex::Executor.execute(&mut editor, "print").unwrap();
    assert_eq!(editor.message(), Some("abcdef"));
}
#[test]
fn ex_undo_rejects_an_invalid_default_address_before_changing_the_buffer() {
    let mut editor = Editor::with_text("abcdef\nlast".into());
    keys(&mut editor, "x");
    assert!(rv_ex::Executor.execute(&mut editor, "-3;.+5").is_err());
    assert_eq!(
        rv_ex::Executor.execute(&mut editor, "undo").unwrap_err(),
        "E16: Invalid range"
    );
    assert_eq!(editor.buffer().text(), "bcdef\nlast");
}

#[test]
fn an_empty_buffer_command_discards_the_previous_buffers_invalid_context() {
    let mut editor = invalid_context();
    rv_ex::Executor.execute(&mut editor, "enew!").unwrap();
    assert_eq!(
        rv_ex::Executor.execute(&mut editor, "print").unwrap_err(),
        "E749: empty buffer"
    );
    assert!(editor.buffer().is_empty_buffer());
    assert_eq!(editor.cursor(), (0, 0));
}

#[test]
fn bare_ex_search_reports_wrapping_from_the_retained_signed_origin() {
    for (command, expected) in [
        ("/third/", "search hit BOTTOM, continuing at TOP"),
        ("?third?", "search hit TOP, continuing at BOTTOM"),
    ] {
        let mut editor = invalid_context();
        rv_ex::Executor.execute(&mut editor, command).unwrap();
        assert_eq!(editor.cursor(), (2, 0));
        assert_eq!(editor.message(), Some(expected));
        assert!(editor.message_keeps_text_cursor());
    }
}
#[test]
fn bare_ex_search_reports_wrapping_from_an_ordinary_origin() {
    for (line, command, expected) in [
        (4, "/third/", "search hit BOTTOM, continuing at TOP"),
        (0, "?third?", "search hit TOP, continuing at BOTTOM"),
    ] {
        let mut editor = Editor::with_text("abcdef\n \tsecond\nthird\nfourth\nlast".into());
        editor.set_cursor(rv_core::Pos { line, byte: 0 });
        rv_ex::Executor.execute(&mut editor, command).unwrap();
        assert_eq!(editor.cursor(), (2, 0));
        assert_eq!(editor.message(), Some(expected));
        assert!(editor.message_keeps_text_cursor());
    }
}
