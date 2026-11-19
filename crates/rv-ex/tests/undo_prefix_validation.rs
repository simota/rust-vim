use rv_engine::{Editor, Effect, Event, OptionValue, RegisterName};
use std::rc::Rc;

fn run(editor: &mut Editor, command: &str) {
    let mut effects = editor.execute_ex(command);
    while !effects.is_empty() {
        effects = effects
            .into_iter()
            .flat_map(|effect| match effect {
                Effect::ContinueInput => editor.handle(Event::ContinueInput),
                other => panic!("unexpected effect: {other:?}"),
            })
            .collect();
    }
}

fn changed_editor() -> Editor {
    let mut editor = Editor::with_text("AB".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    editor.set_time(1000);
    for number in 1..=4 {
        run(&mut editor, &format!("normal! A{number}\x1b"));
    }
    assert_eq!(editor.buffer().text(), "AB1234");
    assert_eq!(editor.buffer().undo_sequence(), 4);
    editor
}

#[test]
fn undo_rejects_mark_and_search_addresses_without_looking_them_up() {
    for address in ["'a", "/AB/", "?AB?", "/absent/"] {
        for modifiable in [true, false] {
            let mut editor = changed_editor();
            editor
                .set_option("ma", OptionValue::Bool(modifiable))
                .unwrap();
            let cursor = editor.cursor();
            run(&mut editor, &format!("{address}undo | set nu"));
            assert_eq!(
                editor.message(),
                Some("E16: Invalid range"),
                "{address}/{modifiable}"
            );
            assert_eq!(editor.buffer().text(), "AB1234");
            assert_eq!(editor.buffer().undo_sequence(), 4);
            assert_eq!(editor.cursor(), cursor);
            assert!(
                editor
                    .register(RegisterName::new('/').unwrap())
                    .is_none_or(|r| r.text.is_empty())
            );
            assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
        }
    }
}

#[test]
fn numeric_undo_prefixes_can_exceed_the_buffer_line_count() {
    for (command, expected) in [
        ("2undo", "AB12"),
        ("4undo", "AB1234"),
        ("0undo", "AB"),
        ("1undo 3", "AB123"),
    ] {
        let mut editor = changed_editor();
        run(&mut editor, command);
        assert_eq!(editor.buffer().text(), expected, "{command}");
    }
}

#[test]
fn multiple_undo_addresses_keep_ordinary_undo_even_with_a_count_argument() {
    for command in ["%undo 2", "1,2undo 1", "1,99undo 0"] {
        for modifiable in [true, false] {
            let mut editor = changed_editor();
            editor
                .set_option("ma", OptionValue::Bool(modifiable))
                .unwrap();
            run(&mut editor, command);
            assert_eq!(
                editor.buffer().text(),
                if modifiable { "AB123" } else { "AB1234" },
                "{command}"
            );
            assert_eq!(
                editor.buffer().undo_sequence(),
                if modifiable { 3 } else { 4 }
            );
            if !modifiable {
                assert_eq!(
                    editor.message(),
                    Some("E21: Cannot make changes, 'modifiable' is off")
                );
            }
        }
    }
}

#[test]
fn sourced_reversed_undo_addresses_report_the_complete_command() {
    for command in ["2,1undo", "99,1undo 2", "2,1undo | set nu"] {
        let mut editor = changed_editor();
        run(&mut editor, command);
        assert_eq!(
            editor.message(),
            Some(format!("E493: Backwards range given: {command}").as_str())
        );
        assert_eq!(editor.buffer().text(), "AB1234");
        assert_eq!(editor.buffer().undo_sequence(), 4);
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    }
}

#[test]
fn a_typed_reversed_undo_range_waits_for_an_answer_before_the_tail() {
    for answer in ['y', 'n'] {
        let mut editor = changed_editor();
        for c in ":2,1undo | set nu".chars() {
            editor.handle(Event::Key(rv_engine::Key::Char(c)));
        }
        editor.handle(Event::Key(rv_engine::Key::Enter));
        assert!(editor.range_confirmation_is_pending());
        assert_eq!(editor.buffer().text(), "AB1234");
        editor.handle(Event::Key(rv_engine::Key::Char(answer)));
        assert!(!editor.range_confirmation_is_pending());
        assert_eq!(
            editor.buffer().text(),
            if answer == 'y' { "AB123" } else { "AB1234" }
        );
        assert_eq!(
            editor.option("number"),
            Some(&OptionValue::Bool(answer == 'y'))
        );
    }
}

#[test]
fn negative_undo_addresses_fail_before_the_explicit_count_is_used() {
    for command in ["-2undo", "-2undo 3"] {
        let mut editor = changed_editor();
        run(&mut editor, command);
        assert_eq!(
            editor.message(),
            Some(format!("E16: Invalid range: {command}").as_str())
        );
        assert_eq!(editor.buffer().text(), "AB1234");
    }
}

#[test]
fn undo_count_syntax_is_checked_before_changing_history_or_modifiable() {
    for (command, tail) in [
        ("undo +1", "+1"),
        ("undo -1", "-1"),
        ("undo 1 2", "2"),
        ("undo 2x", "x"),
        ("undo 2 x", "x"),
        ("undo 0x2", "x2"),
        ("1,2undo bad", "bad"),
    ] {
        for modifiable in [true, false] {
            let mut editor = changed_editor();
            editor
                .set_option("ma", OptionValue::Bool(modifiable))
                .unwrap();
            run(&mut editor, command);
            assert_eq!(
                editor.message(),
                Some(format!("E488: Trailing characters: {tail}: {command}").as_str())
            );
            assert_eq!(editor.buffer().text(), "AB1234");
            assert_eq!(editor.buffer().undo_sequence(), 4);
        }
    }
}

#[test]
fn undo_count_errors_preserve_raw_argument_and_command_bytes() {
    for (command, tail, report_command) in [
        (&b"undo 2\xff"[..], &b"\xff"[..], &b"undo 2\xff"[..]),
        (
            &b"undo 2\xff | set nu"[..],
            &b"\xff"[..],
            &b"undo 2\xff"[..],
        ),
        (
            &b"undo \xc0\xb1"[..],
            &b"\xc0\xb1"[..],
            &b"undo \xc0\xb1"[..],
        ),
        (
            &b"undo 2\xc0\xa0x"[..],
            &b"\xc0\xa0x"[..],
            &b"undo 2\xc0\xa0x"[..],
        ),
        (
            &b"undo 2\xe0\x80\xb1"[..],
            &b"\xe0\x80\xb1"[..],
            &b"undo 2\xe0\x80\xb1"[..],
        ),
        (
            &b"undo 2\t\xff \" comment"[..],
            &b"\xff"[..],
            &b"undo 2\t\xff"[..],
        ),
    ] {
        for modifiable in [true, false] {
            let mut editor = changed_editor();
            editor
                .set_option("ma", OptionValue::Bool(modifiable))
                .unwrap();
            assert!(
                editor
                    .execute_ex_text(&rv_engine::ByteText::from_bytes(command))
                    .is_empty()
            );
            let mut expected = b"E488: Trailing characters: ".to_vec();
            expected.extend(tail);
            expected.extend(b": ");
            expected.extend(report_command);
            assert_eq!(editor.message_bytes(), Some(expected.as_slice()));
            assert_eq!(editor.buffer().text(), "AB1234");
            assert_eq!(editor.buffer().undo_sequence(), 4);
            assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
        }
    }
}

#[test]
fn an_accepted_reversed_undo_keeps_its_question_and_report_until_enter() {
    let mut editor = changed_editor();
    for c in ":2,1undo | set nu".chars() {
        editor.handle(Event::Key(rv_engine::Key::Char(c)));
    }
    editor.handle(Event::Key(rv_engine::Key::Enter));
    editor.handle(Event::Key(rv_engine::Key::Char('y')));
    assert!(editor.command_needs_response());
    assert_eq!(editor.buffer().text(), "AB123");
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
    let output = editor.history_output().unwrap();
    assert_eq!(
        output.raw_lines()[0],
        "Backwards range given, OK to swap (y/n)?y"
    );
    assert_eq!(output.raw_lines()[1], "1 change; before #4  0 seconds ago");
    editor.handle(Event::Key(rv_engine::Key::Enter));
    assert!(!editor.command_needs_response());
}

#[test]
fn a_reversed_undo_question_survives_delayed_history_time_success_and_failure() {
    for success in [true, false] {
        let mut editor = changed_editor();
        editor.set_time(1200);
        for c in ":2,1undo | set nu".chars() {
            editor.handle(Event::Key(rv_engine::Key::Char(c)));
        }
        editor.handle(Event::Key(rv_engine::Key::Enter));
        let effects = editor.handle(Event::Key(rv_engine::Key::Char('y')));
        let request = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::FormatHistoryTimes { request, .. } => Some(*request),
                _ => None,
            })
            .expect("old history needs formatting");
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
        editor.handle(Event::HistoryTimesFormatted {
            request,
            result: if success {
                Ok(vec!["200 seconds ago".into()])
            } else {
                Err(rv_core::IoError("injected clock failure".into()))
            },
        });
        assert!(editor.command_needs_response(), "success={success}");
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(success)));
        let output = editor.history_output().unwrap();
        assert_eq!(
            output.raw_lines()[0],
            "Backwards range given, OK to swap (y/n)?y"
        );
        assert_eq!(
            output.raw_lines()[1],
            if success {
                "1 change; before #4  200 seconds ago"
            } else {
                "injected clock failure"
            }
        );
        editor.handle(Event::Key(rv_engine::Key::Enter));
        assert!(!editor.command_needs_response());
    }
}
