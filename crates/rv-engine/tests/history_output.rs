use rv_engine::{Editor, Effect, Event, Key};
fn complete(editor: &mut Editor, mut effects: Vec<Effect>) {
    while effects.contains(&Effect::ContinueInput) {
        effects = editor.handle(Event::ContinueInput);
    }
}
fn input(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        let mut effects = editor.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
        while effects.contains(&Effect::ContinueInput) {
            effects = editor.handle(Event::ContinueInput);
        }
    }
}
fn editor() -> Editor {
    let mut editor = Editor::with_text("abcdef\nnext".into());
    editor.set_time(1000);
    editor
}
fn format(editor: &mut Editor) -> (rv_engine::RequestId, usize) {
    let Effect::FormatHistoryTimes {
        request,
        now,
        timestamps,
    } = editor.execute_undolist("").remove(0)
    else {
        panic!("history format request")
    };
    assert_eq!(now, 1000);
    assert!(timestamps.iter().all(|&time| time == 1000));
    (request, timestamps.len())
}
fn finish(editor: &mut Editor, request: rv_engine::RequestId, count: usize) {
    let effects = editor.handle(Event::HistoryTimesFormatted {
        request,
        result: Ok(vec!["0 seconds ago".into(); count]),
    });
    complete(editor, effects);
}
#[test]
fn empty_history_is_a_persistent_footer_without_an_acknowledgement() {
    let mut editor = editor();
    assert!(editor.execute_undolist("").is_empty());
    assert!(editor.history_output().is_none());
    input(&mut editor, "j");
    let echo = editor.completed_command_line_echo().unwrap();
    assert_eq!(
        echo.cells
            .iter()
            .map(|cell| cell.text.as_str())
            .collect::<String>(),
        "Nothing to undo"
    );
    assert_eq!(echo.cursor, None);
    assert_eq!(editor.cursor(), (1, 0));
}
#[test]
fn the_leaf_list_has_native_columns_and_enter_preserves_the_body_cursor() {
    let mut editor = editor();
    input(&mut editor, "xxx");
    let (request, count) = format(&mut editor);
    finish(&mut editor, request, count);
    let output = editor.history_output().unwrap();
    assert_eq!(
        output.lines(),
        [
            "number changes  when               saved",
            "     3       3  0 seconds ago"
        ]
    );
    assert_eq!(output.shown(), 2);
    assert!(!output.more());
    input(&mut editor, "\r");
    assert!(editor.history_output().is_none());
    assert_eq!(editor.buffer().text(), "def\nnext");
    assert_eq!(editor.cursor(), (0, 0));
}
#[test]
fn thirty_branches_page_at_twenty_three_lines() {
    let mut editor = editor();
    for _ in 0..30 {
        input(&mut editor, "iA\x1bu");
    }
    let (request, count) = format(&mut editor);
    assert_eq!(count, 30);
    finish(&mut editor, request, count);
    assert_eq!(editor.history_output().unwrap().shown(), 23);
    assert!(editor.history_output().unwrap().more());
    input(&mut editor, " ");
    assert_eq!(editor.history_output().unwrap().shown(), 31);
    assert!(!editor.history_output().unwrap().more());
    input(&mut editor, "\r");
    assert!(editor.history_output().is_none());
    assert_eq!(editor.buffer().text(), "abcdef\nnext");
}
#[test]
fn queued_input_waits_for_formatting_and_then_runs_after_dismissing_the_list() {
    let mut editor = editor();
    input(&mut editor, "x");
    let (request, count) = format(&mut editor);
    input(&mut editor, "x");
    assert_eq!(editor.buffer().text(), "bcdef\nnext");
    finish(&mut editor, request, count);
    assert!(editor.history_output().is_none());
    assert_eq!(editor.buffer().text(), "cdef\nnext");
}
#[test]
fn malformed_or_stale_format_results_do_not_create_a_partial_list() {
    let mut editor = editor();
    input(&mut editor, "x");
    let (request, _) = format(&mut editor);
    editor.handle(Event::HistoryTimesFormatted {
        request: rv_engine::RequestId(request.0 + 1),
        result: Ok(vec!["bad".into()]),
    });
    assert!(editor.history_output().is_none());
    editor.handle(Event::HistoryTimesFormatted {
        request,
        result: Ok(Vec::new()),
    });
    assert!(editor.history_output().is_none());
    assert!(editor.message().is_some());
    assert_eq!(editor.buffer().text(), "bcdef\nnext");
}
#[test]
fn interruption_discards_a_pending_list_and_ignores_its_late_result() {
    let mut editor = editor();
    input(&mut editor, "x");
    let (request, count) = format(&mut editor);
    input(&mut editor, "\x03");
    finish(&mut editor, request, count);
    assert!(editor.history_output().is_none());
    assert_eq!(editor.buffer().text(), "bcdef\nnext");
}
#[test]
fn an_ordinary_acknowledgement_key_reenters_normal_mapping_resolution() {
    for source in [rv_engine::KeySource::Typed, rv_engine::KeySource::Mapped] {
        let mut editor = editor();
        input(&mut editor, "iA\x1b");
        editor
            .set_mapping(
                &[rv_engine::MappingMode::Normal],
                vec![Key::Char('x')],
                vec![Key::Char('l')],
                true,
            )
            .unwrap();
        let (request, count) = format(&mut editor);
        finish(&mut editor, request, count);
        if source == rv_engine::KeySource::Typed {
            input(&mut editor, "x");
        } else {
            editor.prepend_keys(vec![rv_engine::QueuedKey {
                key: Key::Char('x'),
                source,
                remap: true,
            }]);
            let effects = editor.handle(Event::ContinueInput);
            complete(&mut editor, effects);
        }
        assert!(editor.history_output().is_none());
        assert_eq!(editor.buffer().text(), "Aabcdef\nnext", "{source:?}");
        assert_eq!(editor.cursor(), (0, 1), "{source:?}");
    }
}
#[test]
fn enter_acknowledges_the_list_before_normal_mappings() {
    let mut editor = editor();
    input(&mut editor, "iA\x1b");
    editor
        .set_mapping(
            &[rv_engine::MappingMode::Normal],
            vec![Key::Enter],
            vec![Key::Char('x')],
            true,
        )
        .unwrap();
    let (request, count) = format(&mut editor);
    finish(&mut editor, request, count);
    input(&mut editor, "\r");
    assert!(editor.history_output().is_none());
    assert_eq!(editor.buffer().text(), "Aabcdef\nnext");
    assert_eq!(editor.cursor(), (0, 0));
}
#[test]
fn more_accepts_f_and_half_a_terminal_height_for_d() {
    for (key, shown) in [('f', 46), ('d', 35)] {
        let mut editor = editor();
        for _ in 0..55 {
            input(&mut editor, "iA\x1bu");
        }
        let (request, count) = format(&mut editor);
        finish(&mut editor, request, count);
        editor.handle(Event::Key(Key::Char(key)));
        assert_eq!(editor.history_output().unwrap().shown(), shown, "{key}");
    }
}
#[test]
fn a_full_last_page_keeps_j_d_and_f_at_the_acknowledgement() {
    for key in ['j', 'd', 'f'] {
        let mut editor = editor();
        for _ in 0..55 {
            input(&mut editor, "iA\x1bu");
        }
        let (request, count) = format(&mut editor);
        finish(&mut editor, request, count);
        input(&mut editor, "G");
        input(&mut editor, &key.to_string());
        assert!(editor.history_output().is_some(), "{key}");
        assert_eq!(editor.cursor(), (0, 0));
        input(&mut editor, "\r");
        assert!(editor.history_output().is_none());
        assert_eq!(editor.cursor(), (0, 0));
    }
}
#[test]
fn backspace_at_a_short_acknowledgement_reenters_mapping_resolution() {
    let mut editor = editor();
    input(&mut editor, "iA\x1b");
    editor
        .set_mapping(
            &[rv_engine::MappingMode::Normal],
            vec![Key::Backspace],
            vec![Key::Char('l')],
            true,
        )
        .unwrap();
    let (request, count) = format(&mut editor);
    finish(&mut editor, request, count);
    let effects = editor.handle(Event::Key(Key::Backspace));
    complete(&mut editor, effects);
    assert!(editor.history_output().is_none());
    assert_eq!(editor.cursor(), (0, 1));
    assert_eq!(editor.buffer().text(), "Aabcdef\nnext");
}
struct DeleteFirstLine;
impl rv_engine::ExHandler for DeleteFirstLine {
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        assert_eq!(command, "d");
        editor.execute_line_operator(rv_engine::Operator::Delete, 0..1, None)?;
        Ok(Vec::new())
    }
}
#[test]
fn a_continuation_changes_the_body_while_the_list_keeps_its_original_background() {
    let mut editor = Editor::with_text("abcdef\nnext\nthird".into())
        .with_ex_handler(std::rc::Rc::new(DeleteFirstLine));
    editor.set_time(1000);
    input(&mut editor, "x");
    let Effect::FormatHistoryTimes { request, .. } = editor.execute_undolist("d").remove(0) else {
        panic!("format request")
    };
    finish(&mut editor, request, 1);
    assert_eq!(editor.buffer().text(), "next\nthird");
    assert_eq!(editor.presentation_buffer().text(), "bcdef\nnext\nthird");
    input(&mut editor, "\r");
    assert_eq!(editor.presentation_buffer().text(), "next\nthird");
}
struct RunNormal;
impl rv_engine::ExHandler for RunNormal {
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        assert_eq!(command, "normal x");
        editor.execute_normal("x", None, false, "")
    }
}
#[test]
fn normal_continuation_executes_without_answering_the_history_prompt() {
    let mut editor = editor().with_ex_handler(std::rc::Rc::new(RunNormal));
    input(&mut editor, "x");
    let Effect::FormatHistoryTimes { request, .. } = editor.execute_undolist("normal x").remove(0)
    else {
        panic!("format request")
    };
    finish(&mut editor, request, 1);
    input(&mut editor, "");
    assert_eq!(editor.buffer().text(), "cdef\nnext");
    assert!(editor.history_output().is_some());
    assert_eq!(editor.presentation_buffer().text(), "bcdef\nnext");
}
struct RunNormalKeys(&'static str);
impl rv_engine::ExHandler for RunNormalKeys {
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        assert_eq!(command, "normal");
        editor.execute_normal(self.0, None, false, "")
    }
}
#[test]
fn a_terminal_normal_q_redraws_but_operator_pending_q_keeps_the_list() {
    for (keys, visible, expected) in [
        ("Q", false, "bcdef\nnext"),
        ("2Q", false, "bcdef\nnext"),
        ("dQ", true, "bcdef\nnext"),
        ("rQ", true, "Qcdef\nnext"),
    ] {
        let mut editor = editor().with_ex_handler(std::rc::Rc::new(RunNormalKeys(keys)));
        input(&mut editor, "x");
        let Effect::FormatHistoryTimes { request, .. } =
            editor.execute_undolist("normal").remove(0)
        else {
            panic!("format request")
        };
        finish(&mut editor, request, 1);
        assert_eq!(editor.history_output().is_some(), visible, "{keys}");
        assert_eq!(editor.buffer().text(), expected);
    }
}
#[test]
fn a_paged_list_defers_its_bar_until_the_last_page_and_cancels_it_on_quit() {
    for response in [" ", "q", "\x1b", "\r\x1b"] {
        let mut editor = editor().with_ex_handler(std::rc::Rc::new(DeleteFirstLine));
        for _ in 0..30 {
            input(&mut editor, "iA\x1bu");
        }
        let Effect::FormatHistoryTimes { request, .. } = editor.execute_undolist("d").remove(0)
        else {
            panic!("format request")
        };
        finish(&mut editor, request, 30);
        assert!(editor.history_output().unwrap().more());
        assert_eq!(
            editor.buffer().text(),
            "abcdef\nnext",
            "before {response:?}"
        );
        input(&mut editor, response);
        assert_eq!(
            editor.buffer().text(),
            if response == " " {
                "next"
            } else {
                "abcdef\nnext"
            },
            "{response:?}"
        );
    }
}
#[test]
fn a_mapped_tail_waits_while_more_reads_only_typed_responses() {
    let mut editor = editor();
    for _ in 0..30 {
        input(&mut editor, "iA\x1bu");
    }
    let (request, count) = format(&mut editor);
    editor.prepend_keys(vec![rv_engine::QueuedKey {
        key: Key::Char('x'),
        source: rv_engine::KeySource::Mapped,
        remap: true,
    }]);
    finish(&mut editor, request, count);
    assert_eq!(editor.history_output().unwrap().prompt(), "-- More --");
    assert_eq!(editor.buffer().text(), "abcdef\nnext");
    input(&mut editor, " ");
    assert_eq!(editor.buffer().text(), "bcdef\nnext");
}

#[test]
fn nomore_shows_the_entire_output_before_acknowledgement_and_survives_resize() {
    let mut editor = editor();
    assert_eq!(
        editor.option("more"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
    editor
        .set_option("more", rv_engine::OptionValue::Bool(false))
        .unwrap();
    let lines = (0..40)
        .map(|line| format!("line {line}"))
        .collect::<Vec<_>>();
    editor.show_output(lines.clone());
    let output = editor.history_output().unwrap();
    assert!(!output.more());
    assert_eq!(output.shown(), 40);
    assert_eq!(output.lines(), lines);
    assert_eq!(output.prompt(), "Press ENTER or type command to continue");
    editor.handle(Event::Resize { cols: 80, rows: 12 });
    let output = editor.history_output().unwrap();
    assert!(!output.more());
    assert_eq!(output.shown(), 40);
    editor.handle(Event::Key(Key::Enter));
    assert!(editor.history_output().is_none());
}

#[test]
fn more_navigation_keys_move_by_a_line_or_page() {
    for (key, preadvance, expected) in [
        (Key::Down, false, 24),
        (
            Key::Special {
                name: *b"kN",
                modifiers: 0,
            },
            false,
            46,
        ),
        (Key::Up, true, 45),
        (
            Key::Special {
                name: *b"kP",
                modifiers: 0,
            },
            true,
            23,
        ),
    ] {
        let mut editor = editor();
        editor.show_output((0..60).map(|i| format!("line {i}")).collect());
        if preadvance {
            editor.handle(Event::Key(Key::Char(' ')));
        }
        editor.handle(Event::Key(key));
        assert_eq!(
            editor.history_output().unwrap().shown(),
            expected,
            "{key:?}"
        );
    }
}

#[test]
fn complete_output_accepts_back_navigation_and_holds_forward_navigation() {
    for (key, expected) in [
        (Key::Up, 59),
        (
            Key::Special {
                name: *b"kP",
                modifiers: 0,
            },
            37,
        ),
        (Key::Down, 60),
        (
            Key::Special {
                name: *b"kN",
                modifiers: 0,
            },
            60,
        ),
    ] {
        let mut editor = editor();
        editor.show_output((0..60).map(|i| format!("line {i}")).collect());
        editor.handle(Event::Key(Key::Char('G')));
        editor.handle(Event::Key(key));
        assert_eq!(
            editor.history_output().map(|o| o.shown()),
            Some(expected),
            "{key:?}"
        );
    }
}

#[test]
fn continued_message_rows_keep_the_initial_control_translation() {
    struct Messages;
    impl rv_engine::ExHandler for Messages {
        fn execute(&self, editor: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
            let mut lines = vec!["first".into(), "a\tb\nc".into()];
            editor.report_text_cursor_lines(lines.clone());
            assert!(!editor.defer_paged_ex(""));
            lines.push("last".into());
            editor.report_text_cursor_lines(lines);
            Ok(Vec::new())
        }
    }
    let mut editor = editor().with_ex_handler(std::rc::Rc::new(Messages));
    input(&mut editor, ":messages\r");
    assert_eq!(
        editor.history_output().unwrap().raw_lines(),
        ["first", "a\\tb", "c", "last"]
    );
}
