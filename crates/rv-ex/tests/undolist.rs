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
fn timed_input(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        let key = match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        };
        let mut pending = std::collections::VecDeque::from(editor.handle(Event::Key(key)));
        while let Some(effect) = pending.pop_front() {
            let event = match effect {
                Effect::ContinueInput => Event::ContinueInput,
                Effect::FormatHistoryTimes {
                    request,
                    timestamps,
                    ..
                } => Event::HistoryTimesFormatted {
                    request,
                    result: Ok(vec!["0 seconds ago".into(); timestamps.len()]),
                },
                effect => panic!("unexpected history effect {effect:?}"),
            };
            pending.extend(editor.handle(event));
        }
    }
}
#[test]
fn quitting_more_restores_the_previous_colon_register_before_a_normal_tail() {
    let mut editor =
        Editor::with_text("abcdef\nnext".into()).with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    editor.set_time(1000);
    timed_input(&mut editor, ":y\r");
    for _ in 0..30 {
        timed_input(&mut editor, "iA\x1bu");
    }
    timed_input(&mut editor, ":undolist|normal! x\rq");
    assert_eq!(editor.buffer().text(), "abcdef\nnext");
    assert_eq!(
        editor
            .register(rv_engine::RegisterName::new(':').unwrap())
            .unwrap()
            .text
            .as_str(),
        "y"
    );
}
#[test]
fn interrupting_history_formatting_cancels_the_tail_and_restores_the_colon_register() {
    let mut editor =
        Editor::with_text("abcdef\nnext".into()).with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    editor.set_time(1000);
    timed_input(&mut editor, ":y\rx");
    let mut held = None;
    for c in ":undolist|d\r".chars() {
        let key = if c == '\r' { Key::Enter } else { Key::Char(c) };
        for effect in editor.handle(Event::Key(key)) {
            if let Effect::FormatHistoryTimes { request, .. } = effect {
                held = Some(request);
            }
        }
    }
    let request = held.expect("held formatter");
    editor.handle(Event::Key(Key::Char('\x03')));
    assert_eq!(
        editor
            .register(rv_engine::RegisterName::new(':').unwrap())
            .unwrap()
            .text
            .as_str(),
        "y"
    );
    editor.handle(Event::HistoryTimesFormatted {
        request,
        result: Ok(vec!["0 seconds ago".into()]),
    });
    assert_eq!(editor.buffer().text(), "bcdef\nnext");
    assert!(editor.history_output().is_none());
}
#[test]
fn more_answers_do_not_split_a_global_commands_undo_group() {
    let mut editor =
        Editor::with_text("abcdef\nnext".into()).with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    editor.set_time(1000);
    for _ in 0..30 {
        timed_input(&mut editor, "iA\x1bu");
    }
    timed_input(&mut editor, ":g/^/d|undolist\r  \ru");
    assert_eq!(editor.buffer().text(), "abcdef\nnext");
    assert_eq!(editor.buffer().latest_undo_sequence(), 31);
}
