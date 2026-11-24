use rv_engine::{Editor, Event, Key};
use std::rc::Rc;
fn editor() -> Editor {
    let mut editor =
        Editor::with_text("abcdef\nnext".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    editor.set_time(1000);
    for _ in 0..3 {
        editor.handle(Event::Key(Key::Char('x')));
    }
    editor
}
#[test]
fn ex_bar_history_messages_wait_together_for_acknowledgement() {
    let mut editor = editor();
    editor.execute_ex("undo|undo");
    let output = editor.history_output().expect("two message lines");
    assert_eq!(
        output.lines(),
        [
            "1 change; before #3  0 seconds ago",
            "1 change; before #2  0 seconds ago"
        ]
    );
    assert_eq!(editor.buffer().text(), "bcdef\nnext");
    editor.handle(Event::Key(Key::Enter));
    assert!(editor.history_output().is_none());
    assert!(!editor.command_is_pending());
    assert!(editor.message().is_none());
}
#[test]
fn normal_from_ex_preserves_only_the_last_history_message() {
    let mut editor = editor();
    let effects = editor.execute_ex("normal! uu");
    for effect in effects {
        if effect == rv_engine::Effect::ContinueInput {
            editor.handle(Event::ContinueInput);
        }
    }
    assert_eq!(editor.message(), Some("1 change; before #2  0 seconds ago"));
    assert!(editor.history_output().is_none());
    assert!(editor.message_keeps_text_cursor());
}

#[test]
fn dated_bar_reports_resume_in_order_and_keep_both_messages() {
    let mut editor = editor();
    editor.set_time(2000);
    let mut effects = editor.execute_ex("undo|undo");
    for _ in 0..2 {
        let request = effects
            .into_iter()
            .find_map(|effect| match effect {
                rv_engine::Effect::FormatHistoryTimes {
                    request,
                    now,
                    timestamps,
                } => {
                    assert_eq!(now, 2000);
                    assert_eq!(timestamps, [1000]);
                    Some(request)
                }
                _ => None,
            })
            .expect("date request");
        effects = editor.handle(Event::HistoryTimesFormatted {
            request,
            result: Ok(vec!["00:16:40".into()]),
        });
    }
    assert_eq!(editor.buffer().text(), "bcdef\nnext");
    assert_eq!(
        editor.history_output().expect("both reports").lines(),
        [
            "1 change; before #3  00:16:40",
            "1 change; before #2  00:16:40"
        ]
    );
}

#[test]
fn absolute_undo_reaches_an_exact_header_and_reports_missing_numbers() {
    let mut editor = editor();
    editor.execute_ex("undo 0");
    assert_eq!(editor.buffer().text(), "abcdef\nnext");
    assert_eq!(
        editor.message(),
        Some("3 changes; before #1  0 seconds ago")
    );
    editor.execute_ex("undo 2");
    assert_eq!(editor.buffer().text(), "cdef\nnext");
    assert_eq!(editor.message(), Some("2 changes; after #2  0 seconds ago"));
    editor.execute_ex("undo 1");
    assert_eq!(editor.buffer().text(), "bcdef\nnext");
    assert_eq!(editor.message(), Some("1 change; after #1  0 seconds ago"));
    editor.execute_ex("undo 9");
    assert_eq!(editor.buffer().text(), "bcdef\nnext");
    assert_eq!(editor.message(), Some("E830: Undo number 9 not found"));
}

#[test]
fn absolute_undo_at_the_current_header_uses_native_direction() {
    let mut editor = editor();
    editor.execute_ex("undo 3");
    assert_eq!(
        editor.message(),
        Some("0 changes; before #3  0 seconds ago")
    );
    editor.execute_ex("undo 2");
    assert_eq!(editor.message(), Some("1 change; after #2  0 seconds ago"));
    editor.execute_ex("undo 2");
    assert_eq!(editor.message(), Some("0 changes; after #2  0 seconds ago"));
}

#[test]
fn silent_history_operations_keep_the_changes_without_requesting_display_times() {
    let mut editor = editor();
    editor.set_time(2000);
    assert!(editor.execute_ex("silent earlier 1").is_empty());
    assert_eq!(editor.buffer().text(), "cdef\nnext");
    assert_eq!(editor.message(), None);
    assert!(editor.execute_ex("silent! later 1").is_empty());
    assert_eq!(editor.buffer().text(), "def\nnext");
    assert_eq!(editor.message(), None);
    assert!(editor.execute_ex("silent undo 0").is_empty());
    assert_eq!(editor.buffer().text(), "abcdef\nnext");
    assert_eq!(editor.message(), None);
    assert!(
        editor
            .execute_ex("silent undo|silent undolist|set number")
            .is_empty()
    );
    assert_eq!(
        editor.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
    assert_eq!(editor.message(), None);
    assert!(editor.history_output().is_none());
}

#[test]
fn silent_bang_history_errors_allow_the_next_command() {
    for (command, message) in [
        ("undo 99", "E830: Undo number 99 not found"),
        ("undo 0x", "E488: Trailing characters: x"),
    ] {
        let mut editor = editor();
        editor.execute_ex(&format!("silent {command}|set number"));
        assert!(
            editor
                .message()
                .is_some_and(|actual| actual.starts_with(message))
        );
        assert_eq!(
            editor.option("number"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
        editor.execute_ex(&format!("silent! {command}|set number"));
        assert_eq!(
            editor.option("number"),
            Some(&rv_engine::OptionValue::Bool(true))
        );
        assert_eq!(editor.buffer().text(), "def\nnext");
        assert_eq!(editor.message(), None);
    }
}

#[test]
fn missing_absolute_number_cancels_the_bar_without_replacing_colon() {
    let mut editor = Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    for key in ":set noro\r:undo 1|normal! x\r".chars() {
        editor.handle(Event::Key(if key == '\r' {
            Key::Enter
        } else {
            Key::Char(key)
        }));
    }
    assert_eq!(editor.message(), Some("E830: Undo number 1 not found"));
    assert_eq!(editor.buffer().text(), "abcdef");
    assert_eq!(
        editor
            .register(rv_engine::RegisterName::new(':').unwrap())
            .unwrap()
            .text
            .as_str(),
        "set noro"
    );
}
