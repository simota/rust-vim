use rv_engine::{Editor, Effect, Event, ExHandler, Key};
#[test]
fn undolist_requests_formatting_for_the_current_leaf() {
    let mut editor = Editor::with_text("abcdef".into());
    editor.set_time(1000);
    for _ in 0..3 {
        editor.handle(Event::Key(Key::Char('x')));
    }
    let effects = rv_ex::Executor.execute(&mut editor, "undolist").unwrap();
    let Effect::FormatHistoryTimes {
        now, timestamps, ..
    } = &effects[0]
    else {
        panic!("format request")
    };
    assert_eq!(*now, 1000);
    assert_eq!(timestamps, &[1000]);
    assert_eq!(editor.buffer().text(), "def");
}
#[test]
fn undolist_without_history_leaves_a_body_cursor_footer() {
    let mut editor = Editor::with_text("abcdef".into());
    assert!(
        rv_ex::Executor
            .execute(&mut editor, "undolist")
            .unwrap()
            .is_empty()
    );
    let echo = editor.completed_command_line_echo().unwrap();
    assert_eq!(
        echo.cells
            .iter()
            .map(|cell| cell.text.as_str())
            .collect::<String>(),
        "Nothing to undo"
    );
    assert_eq!(echo.cursor, None);
}
#[test]
fn undolist_rejects_force_range_and_trailing_arguments() {
    for command in ["undolist!", "1undolist", "undolist 1", "undolist junk"] {
        let mut editor = Editor::with_text("abcdef".into());
        assert!(
            rv_ex::Executor.execute(&mut editor, command).is_err(),
            "{command}"
        );
        assert_eq!(editor.buffer().text(), "abcdef");
    }
}
#[test]
fn two_empty_reports_in_one_command_wait_for_acknowledgement() {
    let mut editor =
        Editor::with_text("abcdef\nnext".into()).with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    assert!(editor.execute_ex("undolist|undolist").is_empty());
    let output = editor.history_output().expect("two lines wait for Enter");
    assert_eq!(output.lines(), ["Nothing to undo", "Nothing to undo"]);
    editor.handle(Event::Key(Key::Enter));
    assert!(editor.history_output().is_none());
    assert_eq!(editor.cursor(), (0, 0));
}
