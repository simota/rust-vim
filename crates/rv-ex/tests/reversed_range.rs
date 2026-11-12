use rv_engine::{Editor, Event, Key};
use std::rc::Rc;

#[test]
fn typed_reversed_range_waits_before_editing() {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    for ch in ":3,1delete".chars() {
        editor.handle(Event::Key(Key::Char(ch)));
    }
    editor.handle(Event::Key(Key::Enter));
    assert_eq!(editor.buffer().text(), "first\nsecond\nlast");
    assert_eq!(
        editor.message(),
        Some("Backwards range given, OK to swap (y/n)?")
    );
    assert!(editor.command_needs_response());
    editor.handle(Event::Key(Key::Char('y')));
    assert_eq!(editor.buffer().text(), "");
    assert_eq!(
        editor.range_confirmation_bytes(),
        Some(b"Backwards range given, OK to swap (y/n)?y\n--No lines in buffer--".as_slice())
    );
}

#[test]
fn a_sourced_reversed_range_reports_e493() {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_script_ex("3,1delete");
    assert_eq!(editor.message(), Some("E493: Backwards range given"));
    assert_eq!(editor.buffer().text(), "first\nsecond\nlast");
}

fn type_command(editor: &mut Editor, command: &str) {
    for ch in format!(":{command}").chars() {
        editor.handle(Event::Key(Key::Char(ch)));
    }
    editor.handle(Event::Key(Key::Enter));
}

#[test]
fn refusing_consumes_the_answer_and_stops_the_same_line_tail() {
    for key in [Key::Char('n'), Key::Escape, Key::Char('\x03')] {
        let mut editor = Editor::with_text("first\nsecond\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        type_command(&mut editor, "3;1delete | set nu");
        assert!(editor.range_confirmation_is_pending());
        editor.handle(Event::Key(key));
        assert!(!editor.range_confirmation_is_pending());
        assert_eq!(editor.buffer().text(), "first\nsecond\nlast");
        assert_eq!(editor.cursor(), (2, 0));
        assert_eq!(
            editor.option("number"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
    }
}

#[test]
fn acceptance_reuses_lookup_results_instead_of_searching_again() {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    type_command(&mut editor, "?.?;?.?delete");
    assert!(editor.range_confirmation_is_pending());
    assert_eq!(editor.cursor(), (2, 0));
    editor.handle(Event::Key(Key::Char('y')));
    assert_eq!(editor.buffer().text(), "first");
}

#[test]
fn answers_bypass_normal_mode_mappings() {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_ex("nnoremap y n");
    type_command(&mut editor, "3,1delete");
    editor.handle(Event::Key(Key::Char('y')));
    assert_eq!(editor.buffer().text(), "");
}

#[test]
fn bounds_and_file_options_wait_for_affirmative_answer() {
    for (command, error) in [
        ("99,1read ++ff=bad missing", "E16: Invalid range"),
        ("3,1read ++ff=bad missing", "E474: Invalid argument"),
    ] {
        let mut editor = Editor::with_text("first\nsecond\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        type_command(&mut editor, command);
        assert!(editor.range_confirmation_is_pending());
        let effects = editor.handle(Event::Key(Key::Char('y')));
        assert!(effects.is_empty());
        let output = editor
            .history_output()
            .expect("question and diagnostic require Enter");
        assert_eq!(output.raw_lines().last().map(String::as_str), Some(error));
        assert!(editor.command_needs_response());
        assert_eq!(editor.buffer().text(), "first\nsecond\nlast");
    }
}

#[test]
fn uppercase_answer_repeats_the_question() {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    type_command(&mut editor, "3,1delete");
    editor.handle(Event::Key(Key::Char('Y')));
    assert!(editor.range_confirmation_is_pending());
    assert_eq!(editor.buffer().text(), "first\nsecond\nlast");
    editor.handle(Event::Key(Key::Char('n')));
    assert!(!editor.range_confirmation_is_pending());
}

#[test]
fn a_reversed_global_command_resumes_without_losing_its_output_owner() {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    type_command(&mut editor, "3,1global/^first/delete");
    editor.handle(Event::Key(Key::Char('y')));
    assert_eq!(editor.buffer().text(), "second\nlast");
    assert!(editor.range_confirmation_bytes().is_some());
}

#[test]
fn a_silent_mapping_swaps_without_a_question_or_empty_buffer_report() {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_ex("nnoremap <silent> Q :3,1delete<CR>");
    editor.handle(Event::Key(Key::Char('Q')));
    assert!(!editor.range_confirmation_is_pending());
    assert_eq!(editor.buffer().text(), "");
    assert!(editor.message().is_none());
}

#[test]
fn a_repeated_question_keeps_its_answer_history_until_acknowledged() {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    type_command(&mut editor, "3,1delete");
    editor.handle(Event::Key(Key::Char('Y')));
    editor.handle(Event::Key(Key::Char('n')));
    let output = editor
        .history_output()
        .expect("repeated questions require Enter");
    assert_eq!(
        output.raw_lines(),
        [
            "Backwards range given, OK to swap (y/n)?Y",
            "Backwards range given, OK to swap (y/n)?n"
        ]
    );
    assert!(editor.command_needs_response());
    editor.handle(Event::Key(Key::Enter));
    assert!(!editor.command_needs_response());
    assert_eq!(editor.buffer().text(), "first\nsecond\nlast");
}

#[test]
fn a_confirmed_range_error_keeps_the_question_before_the_diagnostic() {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    type_command(&mut editor, "99,1read ++ff=bad missing");
    editor.handle(Event::Key(Key::Char('y')));
    let output = editor
        .history_output()
        .expect("question and range error require Enter");
    assert_eq!(
        output.raw_lines(),
        [
            "Backwards range given, OK to swap (y/n)?y",
            "E16: Invalid range"
        ]
    );
    assert!(editor.command_needs_response());
    editor.handle(Event::Key(Key::Enter));
    assert!(!editor.command_needs_response());
}

#[test]
fn a_question_filling_the_terminal_requires_acknowledgement_after_refusal() {
    for cols in [20, 39, 40, 41] {
        let mut editor = Editor::with_text("first\nsecond\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        editor.handle(Event::Resize { cols, rows: 24 });
        type_command(&mut editor, "3,1delete");
        editor.handle(Event::Key(Key::Char('n')));
        assert!(editor.history_output().is_some(), "{cols}");
        assert!(editor.command_needs_response(), "{cols}");
        assert_eq!(editor.buffer().text(), "first\nsecond\nlast");
    }
}

#[test]
fn a_prefix_query_is_recorded_once_before_an_acceptance_error() {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    type_command(&mut editor, "set nu? | 3,1read ++ff=bad missing");
    editor.handle(Event::Key(Key::Char('y')));
    assert_eq!(
        editor.range_confirmation_bytes(),
        Some(
            b"nonumber\nBackwards range given, OK to swap (y/n)?y\nE474: Invalid argument"
                .as_slice()
        )
    );
}

#[test]
fn an_accepted_read_records_completion_instead_of_the_loading_placeholder() {
    for tail in ["", " | set nu", " | 1print"] {
        let mut editor = Editor::with_text("first\nsecond\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        type_command(&mut editor, &format!("3,1read other{tail}"));
        let effects = editor.handle(Event::Key(Key::Char('y')));
        let request = effects
            .iter()
            .find_map(|effect| match effect {
                rv_engine::Effect::LoadFile { request, .. } => Some(*request),
                _ => None,
            })
            .expect("read request");
        assert_eq!(
            editor.range_confirmation_bytes(),
            Some(b"Backwards range given, OK to swap (y/n)?y".as_slice())
        );
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(rv_core::Loaded {
                text: "added".into(),
                readonly: false,
                options: rv_core::FileOptions::default(),
                meta: Some(rv_core::FileMeta {
                    modified: None,
                    len: 6,
                }),
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        let mut expected =
            b"Backwards range given, OK to swap (y/n)?y\n\r\"other\" \r\n\"other\" 1L, 6B".to_vec();
        if tail.ends_with("1print") {
            expected.extend_from_slice(b"\nfirst");
        }
        assert_eq!(
            editor.range_confirmation_bytes(),
            Some(expected.as_slice()),
            "{tail}"
        );
        assert_eq!(editor.buffer().text(), "first\nsecond\nlast\nadded");
    }
}

#[test]
fn an_accepted_read_records_a_matching_failure_once() {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    type_command(&mut editor, "3,1read other | set nu");
    let effects = editor.handle(Event::Key(Key::Char('y')));
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            rv_engine::Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .expect("read request");
    editor.handle(Event::FileLoaded {
        request,
        result: Err(rv_core::IoError("E484: Can't open file other".into())),
    });
    assert_eq!(
        editor.range_confirmation_bytes(),
        Some(b"Backwards range given, OK to swap (y/n)?y\nE484: Can't open file other".as_slice())
    );
    assert_eq!(
        editor.option("number"),
        Some(&rv_engine::OptionValue::Bool(false))
    );
}

#[test]
fn a_missing_accepted_read_keeps_the_question_before_e484() {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    type_command(&mut editor, "3,1read other");
    let effects = editor.handle(Event::Key(Key::Char('y')));
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            rv_engine::Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .expect("read request");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            text: "".into(),
            readonly: false,
            options: rv_core::FileOptions::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert_eq!(
        editor.range_confirmation_bytes(),
        Some(b"Backwards range given, OK to swap (y/n)?y\nE484: Can't open file other".as_slice())
    );
    assert_eq!(
        editor
            .history_output()
            .expect("question and failure need Enter")
            .raw_lines(),
        &[
            "Backwards range given, OK to swap (y/n)?y",
            "E484: Can't open file other"
        ]
    );
    assert!(editor.command_needs_response());
}

fn complete_question_read(command: &str) -> Editor {
    complete_question_read_answer(command, "y")
}
fn complete_question_read_answer(command: &str, answer: &str) -> Editor {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    type_command(&mut editor, command);
    let mut effects = Vec::new();
    for ch in answer.chars() {
        effects.extend(editor.handle(Event::Key(Key::Char(ch))));
    }
    if let Some(request) = effects.iter().find_map(|effect| match effect {
        rv_engine::Effect::ExpandFilename { request, .. } => Some(*request),
        _ => None,
    }) {
        effects = editor.handle(Event::FilenameResolved {
            request,
            result: Ok("other".into()),
        });
    }
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            rv_engine::Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .expect("read request");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            text: "added".into(),
            readonly: false,
            options: rv_core::FileOptions::default(),
            meta: Some(rv_core::FileMeta {
                modified: None,
                len: 6,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    editor
}

#[test]
fn a_confirmed_midbuffer_read_records_its_report_without_a_kept_footer() {
    let editor = complete_question_read("2,1read other");
    assert_eq!(editor.buffer().text(), "first\nsecond\nadded\nlast");
    assert_eq!(
        editor.range_confirmation_bytes(),
        Some(
            b"Backwards range given, OK to swap (y/n)?y\n\r\"other\" \r\n\"other\" 1L, 6B"
                .as_slice()
        )
    );
    assert_ne!(editor.message(), Some("\"other\" 1L, 6B"));
}

#[test]
fn a_confirmed_read_keeps_its_output_owner_through_filename_expansion() {
    let editor = complete_question_read("3,1read other*");
    assert_eq!(editor.buffer().text(), "first\nsecond\nlast\nadded");
    assert_eq!(
        editor.range_confirmation_bytes(),
        Some(
            b"Backwards range given, OK to swap (y/n)?y\n\r\"other\" \r\n\"other\" 1L, 6B"
                .as_slice()
        )
    );
}

#[test]
fn a_wrap_report_precedes_the_question_and_is_not_lost_on_refusal() {
    for answer in ['y', 'n'] {
        let mut editor = Editor::with_text("first\nsecond\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        type_command(&mut editor, "?.?;?.?delete");
        editor.handle(Event::Key(Key::Char(answer)));
        let expected = format!(
            "search hit TOP, continuing at BOTTOM\nBackwards range given, OK to swap (y/n)?{answer}"
        );
        assert_eq!(editor.range_confirmation_bytes(), Some(expected.as_bytes()));
    }
}

#[test]
fn successful_reads_replace_the_last_question_and_acknowledge_prior_output() {
    for (command, answer, prefix) in [
        (
            "2,1read other",
            "Yy",
            "Backwards range given, OK to swap (y/n)?Y",
        ),
        (
            "3,1read other*",
            "Yy",
            "Backwards range given, OK to swap (y/n)?Y",
        ),
        ("set nu? | 3,1read other", "y", "nonumber"),
    ] {
        let mut editor = complete_question_read_answer(command, answer);
        let history = editor.history_output().expect("earlier output needs Enter");
        assert_eq!(
            history.raw_lines(),
            &[prefix, "\"other\" 1L, 6B"],
            "{command}"
        );
        assert!(editor.command_needs_response());
        editor.handle(Event::Key(Key::Enter));
        assert!(!editor.command_needs_response());
        assert!(editor.message().is_none());
    }
}

#[test]
fn a_search_wrap_is_recorded_without_becoming_a_question_display_line() {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    type_command(&mut editor, "?.?;?.?delete");
    assert_eq!(
        editor.range_confirmation_lines().unwrap(),
        ["Backwards range given, OK to swap (y/n)?"]
    );
    editor.handle(Event::Key(Key::Char('n')));
    assert!(!editor.command_needs_response());
    assert_eq!(
        editor.message(),
        Some("Backwards range given, OK to swap (y/n)?n")
    );
    assert!(
        editor
            .range_confirmation_bytes()
            .unwrap()
            .starts_with(b"search hit TOP, continuing at BOTTOM\n")
    );
}

#[test]
fn a_confirmed_edit_without_a_report_keeps_the_answered_question() {
    let mut editor =
        Editor::with_text("first\nsecond\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    type_command(&mut editor, "?.?;?.?delete");
    editor.handle(Event::Key(Key::Char('y')));
    assert_eq!(editor.buffer().text(), "first");
    assert!(!editor.command_needs_response());
    assert_eq!(
        editor.message(),
        Some("Backwards range given, OK to swap (y/n)?y")
    );
    assert_eq!(
        editor.range_confirmation_bytes(),
        Some(
            b"search hit TOP, continuing at BOTTOM\nBackwards range given, OK to swap (y/n)?y"
                .as_slice()
        )
    );
}

#[test]
fn confirmed_writes_report_completion_and_acknowledge_earlier_questions() {
    for (answer, new_file) in [("y", false), ("Yy", false), ("y", true), ("Yy", true)] {
        let mut editor = Editor::with_text("alpha\n beta\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        type_command(&mut editor, "3,1write! other");
        let mut effects = Vec::new();
        for ch in answer.chars() {
            effects.extend(editor.handle(Event::Key(Key::Char(ch))));
        }
        let (request, version) = effects
            .iter()
            .find_map(|effect| match effect {
                rv_engine::Effect::SaveFile {
                    request, snapshot, ..
                } => Some((*request, snapshot.version())),
                _ => None,
            })
            .expect("save");
        editor.handle(Event::FileSaved {
            request,
            result: Ok(rv_core::SavedMeta {
                report: None,
                new_file,
                meta: rv_core::FileMeta {
                    modified: None,
                    len: 17,
                },
                version,
            }),
        });
        let report = format!(
            "\"other\" {}3L, 17B written",
            if new_file { "[New] " } else { "" }
        );
        let mut expected = format!(
            "Backwards range given, OK to swap (y/n)?{}\n\r\"other\" \n{report}",
            if answer == "y" {
                "y"
            } else {
                "Y\nBackwards range given, OK to swap (y/n)?y"
            }
        );
        if answer == "y" {
            expected.push('\n');
            expected.push_str(&report);
        }
        assert_eq!(editor.range_confirmation_bytes(), Some(expected.as_bytes()));
        if answer == "Yy" {
            assert_eq!(
                editor
                    .history_output()
                    .expect("earlier question needs Enter")
                    .raw_lines(),
                &["Backwards range given, OK to swap (y/n)?Y", report.as_str()]
            );
            editor.handle(Event::Key(Key::Enter));
            assert!(editor.message().is_none());
        } else {
            assert_eq!(editor.message(), Some(report.as_str()));
            assert!(!editor.command_needs_response());
        }
    }
}
