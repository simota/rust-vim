use rv_engine::{Editor, Effect, Event};
use std::rc::Rc;

#[test]
fn silent_set_preserves_preceding_output_across_hidden_option_reports() {
    for command in [
        "1p | silent set all | 2p",
        "1p | silent set termcap | 2p",
        "1p | silent set report? | 2p",
    ] {
        let mut editor =
            Editor::with_text("First\nSecond".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        assert!(editor.execute_ex(command).is_empty());
        assert_eq!(
            editor.history_output().unwrap().raw_lines(),
            ["First", "Second"],
            "{command}"
        );
    }
}

#[test]
fn silent_bang_set_keeps_partial_changes_and_continues_after_a_bad_option() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    assert!(
        editor
            .execute_ex("silent! set report=4 nosuchoption number | set report?")
            .is_empty()
    );
    assert_eq!(editor.message(), Some("  report=4"));
    assert_eq!(
        editor.option("number"),
        Some(&rv_engine::OptionValue::Bool(false))
    );
    assert!(
        editor
            .execute_ex("silent set nosuchoption | set number")
            .is_empty()
    );
    assert!(editor.message().unwrap().starts_with("E518:"));
    assert_eq!(
        editor.option("number"),
        Some(&rv_engine::OptionValue::Bool(false))
    );
}

#[test]
fn successive_print_and_set_outputs_remain_in_command_order() {
    let mut mismatches = Vec::new();
    for (command, expected) in [
        ("1p | 2p", "First\n  Second"),
        ("set report? | 2p", "  report=2\n  Second"),
        ("1p | set report?", "First\n  report=2"),
        ("1p | 2,3p", "First\n  Second\nThird"),
        ("1,2p | 3p", "First\n  Second\nThird"),
        ("1,2p | set report?", "First\n  Second\n  report=2"),
        ("1p | 2s/Second/Change/p", "First\n  Change"),
    ] {
        let mut editor = Editor::with_text("First\n  Second\nThird".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        let mut effects = editor.execute_ex(command);
        while effects == [Effect::ContinueInput] {
            effects = editor.handle(Event::ContinueInput);
        }
        assert!(effects.is_empty(), "{effects:?}");
        let printed = if let Some(output) = editor.history_output() {
            output.raw_lines().join("\n")
        } else {
            editor.message().unwrap_or("").into()
        };
        if printed != expected {
            mismatches.push((command, expected, printed));
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:#?}");
}

#[test]
fn independent_print_ranges_replace_the_previous_output() {
    let mut editor = Editor::with_text("First\n  Second\nThird".into())
        .with_ex_handler(Rc::new(rv_ex::Executor));
    assert!(editor.execute_ex("1,2p").is_empty());
    assert_eq!(
        editor.history_output().unwrap().raw_lines(),
        ["First", "  Second"]
    );
    assert!(editor.execute_ex("2,3p").is_empty());
    assert_eq!(
        editor.history_output().unwrap().raw_lines(),
        ["  Second", "Third"]
    );
}

#[test]
fn global_print_keeps_the_preceding_output_in_the_ex_command() {
    for (command, expected) in [
        ("1p | 2,3g/^/p", "First\n  Second\nThird"),
        ("set report? | g/Second/p", "  report=2\n  Second"),
        (r"1p | v/First\|Third/p", "First\n  Second"),
        ("1,2p | 2,3g/^/", "First\n  Second\n  Second\nThird"),
        ("1p | g/NoMatch/p", "First\nPattern not found: NoMatch"),
    ] {
        let mut editor = Editor::with_text("First\n  Second\nThird".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        let mut effects = editor.execute_ex(command);
        while effects == [Effect::ContinueInput] {
            effects = editor.handle(Event::ContinueInput);
        }
        assert!(effects.is_empty(), "{effects:?}");
        let printed = editor.history_output().map_or_else(
            || editor.message().unwrap_or("").to_owned(),
            |output| output.raw_lines().join("\n"),
        );
        assert_eq!(printed, expected, "{command}");
    }
}

#[test]
fn global_print_appends_at_the_current_page_after_more() {
    let lines = (1..=40).map(|i| format!("L{i:02}")).collect::<Vec<_>>();
    let mut editor = Editor::with_text(lines.join("\n")).with_ex_handler(Rc::new(rv_ex::Executor));
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    assert!(editor.execute_ex("1,39p | 40g/^/p").is_empty());
    assert!(editor.history_output().unwrap().more());
    assert!(!editor.global_is_active());
    let mut effects = editor.handle(Event::Key(rv_engine::Key::Char(' ')));
    while effects == [Effect::ContinueInput] {
        effects = editor.handle(Event::ContinueInput);
    }
    assert!(effects.is_empty(), "{effects:?}");
    let output = editor.history_output().expect("print output");
    assert!(!output.more());
    assert_eq!(output.raw_lines(), lines);
    assert_eq!(output.shown(), 40);
    assert!(!editor.global_is_active());
}

#[test]
fn middle_read_report_precedes_output_from_the_ex_continuation() {
    let mut editor = Editor::with_text("First\n  Second\nThird".into())
        .with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.execute_ex("2r other | 3p");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    let effects = editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: "Added".into(),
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
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(editor.buffer().text(), "First\n  Second\nAdded\nThird");
    let output = editor.history_output().expect("file and print output");
    assert_eq!(output.raw_lines(), ["\"other\" 1L, 6B", "Added"]);
}

#[test]
fn undolist_keeps_outputs_on_both_sides_of_the_time_request() {
    for (command, prefix, suffix) in [
        ("1p | undolist", &["irst"][..], &[][..]),
        ("set report? | undolist", &["  report=2"][..], &[][..]),
        ("undolist | 2p", &[][..], &["  Second"][..]),
        (
            "1p | undolist | set report?",
            &["irst"][..],
            &["  report=2"][..],
        ),
    ] {
        let mut editor = Editor::with_text("First\n  Second\nThird".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        assert!(
            editor
                .handle(Event::Key(rv_engine::Key::Char('x')))
                .is_empty()
        );
        let effects = editor.execute_ex(command);
        let [
            Effect::FormatHistoryTimes {
                request,
                timestamps,
                ..
            },
        ] = effects.as_slice()
        else {
            panic!("{command}: {effects:?}");
        };
        let effects = editor.handle(Event::HistoryTimesFormatted {
            request: *request,
            result: Ok(vec!["0 seconds ago".into(); timestamps.len()]),
        });
        assert!(effects.is_empty(), "{command}: {effects:?}");
        let output = editor.history_output().expect(command);
        let expected = prefix
            .iter()
            .copied()
            .chain([
                "number changes  when               saved",
                "     1       1  0 seconds ago",
            ])
            .chain(suffix.iter().copied())
            .collect::<Vec<_>>();
        assert_eq!(output.raw_lines(), expected, "{command}");
    }
}

#[test]
fn empty_undolist_participates_in_multiple_ex_messages() {
    for (command, expected) in [
        ("1p | undolist", ["First", "Nothing to undo"]),
        ("set report? | undolist", ["  report=2", "Nothing to undo"]),
        ("undolist | 2p", ["Nothing to undo", "  Second"]),
    ] {
        let mut editor = Editor::with_text("First\n  Second\nThird".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        assert!(editor.execute_ex(command).is_empty());
        let output = editor.history_output().map_or_else(
            || editor.message().unwrap_or_default().to_owned(),
            |output| output.raw_lines().join("\n"),
        );
        assert_eq!(output, expected.join("\n"), "{command}");
    }
}

#[test]
fn global_collects_option_reports_with_the_preceding_print() {
    for (command, expected) in [
        ("1p | 2,3g/^/set report?", "First\n  report=2\n  report=2"),
        (
            "1p | 2,3g/^/set report? | p",
            "First\n  report=2\n  Second\n  report=2\nThird",
        ),
        (
            "1p | 2,3g/^/p | set report?",
            "First\n  Second\n  report=2\nThird\n  report=2",
        ),
        ("set report=0 | 1p | g/Second/d", "First\n1 line less"),
    ] {
        let mut editor = Editor::with_text("First\n  Second\nThird".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        let mut effects = editor.execute_ex(command);
        while effects == [Effect::ContinueInput] {
            effects = editor.handle(Event::ContinueInput);
        }
        assert!(effects.is_empty(), "{command}: {effects:?}");
        let actual = editor.history_output().map_or_else(
            || editor.message().unwrap_or_default().to_owned(),
            |output| output.raw_lines().join("\n"),
        );
        assert_eq!(actual, expected, "{command}");
    }
}

#[test]
fn global_retains_a_short_preceding_message_until_the_line_count_changes() {
    for (command, expected) in [
        ("1p | g/^/set nonumber", Some("First")),
        ("1p | g/^/normal! 0", Some("First")),
        ("1p | g/Second/normal! x", Some("First")),
        ("1p | g/Second/y", Some("First")),
        ("1p | g/Second/d", None),
    ] {
        let mut editor = Editor::with_text("First\n  Second\nThird".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        let mut effects = editor.execute_ex(command);
        while !effects.is_empty() {
            assert!(
                effects
                    .iter()
                    .all(|effect| *effect == Effect::ContinueInput),
                "{command}: {effects:?}"
            );
            effects = editor.handle(Event::ContinueInput);
        }
        assert!(editor.history_output().is_none(), "{command}");
        assert_eq!(editor.message(), expected, "{command}");
    }
}

#[test]
fn a_global_started_by_read_continuation_uses_the_pre_read_display_background() {
    let source = "First\n  Second\nThird";
    let mut editor = Editor::with_text(source.into()).with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.execute_ex("2r other | 3,4g/^/p");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    let mut effects = editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: "Added".into(),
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
    while effects == [Effect::ContinueInput] {
        effects = editor.handle(Event::ContinueInput);
    }
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(
        editor.history_output().unwrap().raw_lines(),
        ["\"other\" 1L, 6B", "Added", "Third"]
    );
    assert_eq!(editor.presentation_buffer().text(), source);
    assert_eq!(editor.buffer().text(), "First\n  Second\nAdded\nThird");
}

#[test]
fn a_read_resumed_from_more_replaces_the_last_print_with_its_report() {
    let lines = (1..=40).map(|i| format!("L{i:02}")).collect::<Vec<_>>();
    let mut editor = Editor::with_text(lines.join("\n")).with_ex_handler(Rc::new(rv_ex::Executor));
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    assert!(editor.execute_ex("1,39p | 1r other | 2p").is_empty());
    assert!(editor.history_output().unwrap().more());
    let effects = editor.handle(Event::Key(rv_engine::Key::Char(' ')));
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    let effects = editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: "Added".into(),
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
    assert!(effects.is_empty(), "{effects:?}");
    let output = editor.history_output().expect("file and print output");
    let mut expected = lines[..38].to_vec();
    expected.extend(["\"other\" 1L, 6B".to_owned(), "Added".to_owned()]);
    assert_eq!(output.raw_lines(), expected);
    assert_eq!(output.shown(), 40);
    let mut expected = lines;
    expected.insert(1, "Added".to_owned());
    assert_eq!(editor.buffer().text(), expected.join("\n"));
}

#[test]
fn consecutive_reads_keep_the_screen_from_before_the_first_insertion() {
    let original = "First\n  Second\nThird";
    let mut editor =
        Editor::with_text(original.to_owned()).with_ex_handler(Rc::new(rv_ex::Executor));
    let mut effects = editor.execute_ex("2r first | 3r second | 3,4p");
    for body in ["Added", "Later"] {
        let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        effects = editor.handle(Event::FileLoaded {
            request: *request,
            result: Ok(rv_core::Loaded {
                text: body.into(),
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
    }
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(
        editor.buffer().text(),
        "First\n  Second\nAdded\nLater\nThird"
    );
    assert_eq!(
        editor.history_output().unwrap().raw_lines(),
        ["\"second\" 1L, 6B", "Added", "Later"]
    );
    assert_eq!(editor.presentation_buffer().text(), original);
}

#[test]
fn an_unknown_command_keeps_the_preceding_read_report() {
    let mut editor =
        Editor::with_text("First\nSecond\nThird".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.execute_ex("3r other | NoSuchCommand");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    let effects = editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: "Added".into(),
            readonly: false,
            meta: Some(rv_core::FileMeta {
                modified: None,
                len: 6,
            }),
            options: rv_core::FileOptions::default(),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(
        editor.message(),
        Some("\"other\" 1L, 6B\nE492: Not an editor command: NoSuchCommand")
    );
}
