use rv_engine::{Editor, Event, ExHandler, Key};
#[test]
fn a_print_range_reports_every_line_without_editing_the_buffer() {
    let mut e = Editor::with_text("first\nsecond\nthird".into());
    rv_ex::Executor.execute(&mut e, "1,2print").unwrap();
    assert_eq!(e.history_output().unwrap().lines(), &["first", "second"]);
    assert_eq!(e.cursor(), (1, 0));
    assert_eq!(e.buffer().text(), "first\nsecond\nthird");
}
#[test]
fn a_long_print_range_pauses_the_following_command_until_the_next_page() {
    let text = (0..40)
        .map(|i| format!("L{i:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut e = Editor::with_text(text.clone()).with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    e.execute_ex("%print|normal! x");
    let out = e.history_output().unwrap();
    assert!(out.more());
    assert_eq!(out.shown(), 23);
    assert_eq!(out.lines().len(), 40);
    assert_eq!(out.lines()[0], "L00");
    assert_eq!(out.lines()[39], "L39");
    assert_eq!(e.buffer().text(), text);
    e.handle(Event::Key(Key::Char(' ')));
    assert_eq!(e.buffer().text().lines().last().unwrap(), "39");
}
#[test]
fn a_single_print_keeps_the_footer_text_and_the_text_cursor() {
    let mut e = Editor::with_text("first\nsecond".into());
    rv_ex::Executor.execute(&mut e, "2print").unwrap();
    assert_eq!(e.message(), Some("second"));
    assert!(e.history_output().is_none());
    assert!(e.message_keeps_text_cursor());
}

#[test]
fn an_exactly_full_print_row_keeps_the_empty_row_before_hit_enter() {
    let mut e = Editor::with_text(format!("first\n{}\nlast", "x".repeat(80)));
    rv_ex::Executor.execute(&mut e, "2print").unwrap();
    assert_eq!(
        e.history_output().unwrap().lines(),
        &["x".repeat(80), String::new()]
    );
}

#[test]
fn print_uses_the_native_first_nonblank_cursor_and_previous_context() {
    let mut e = Editor::with_text("first\n \tsecond".into());
    e.set_cursor(rv_core::Pos { line: 0, byte: 2 });
    rv_ex::Executor.execute(&mut e, "2print").unwrap();
    assert_eq!(e.cursor(), (1, 2));
    assert_eq!(e.mark('\''), Some(rv_core::Pos { line: 0, byte: 2 }));
}
#[test]
fn printing_the_empty_buffer_reports_e749_without_creating_output() {
    let mut e = Editor::default();
    assert_eq!(
        rv_ex::Executor.execute(&mut e, "print").unwrap_err(),
        "E749: empty buffer"
    );
    assert!(e.message_keeps_text_cursor());
    assert!(e.history_output().is_none());
}

#[test]
fn printing_a_wide_character_at_the_margin_marks_the_unused_cell() {
    let mut e = Editor::with_text(format!("first\n{}界\nlast", "x".repeat(79)));
    rv_ex::Executor.execute(&mut e, "2print").unwrap();
    assert_eq!(
        e.history_output().unwrap().lines(),
        &[format!("{}>", "x".repeat(79)), "界".into()]
    );
}

#[test]
fn a_wide_margin_marker_counts_toward_the_final_full_print_row() {
    let mut e = Editor::with_text(format!(
        "first\n{}界{}\nlast",
        "x".repeat(79),
        "x".repeat(78)
    ));
    rv_ex::Executor.execute(&mut e, "2print").unwrap();
    assert_eq!(
        e.history_output().unwrap().lines(),
        &[
            format!("{}>", "x".repeat(79)),
            format!("界{}", "x".repeat(78)),
            String::new()
        ]
    );
}

#[test]
fn print_counts_start_at_the_last_address_and_stop_at_eof() {
    for (command, lines, cursor) in [
        ("1,2p 2", vec!["        beta", " gamma"], (2, 1)),
        ("0p3", vec!["alpha", "        beta", " gamma"], (2, 1)),
        ("3p 99999999999999999999999", vec![" gamma"], (2, 1)),
    ] {
        let mut editor = Editor::with_text("alpha\n\tbeta\n gamma".into());
        rv_ex::Executor.execute(&mut editor, command).unwrap();
        let output = editor
            .history_output()
            .map(|output| output.lines().iter().map(String::as_str).collect())
            .unwrap_or_else(|| vec![editor.message().unwrap()]);
        assert_eq!(output, lines, "{command}");
        assert_eq!(editor.cursor(), cursor, "{command}");
        assert_eq!(editor.buffer().text(), "alpha\n\tbeta\n gamma");
    }
}

#[test]
fn standalone_print_combines_command_and_suffix_flags() {
    for command in ["1,2print 2 l #", "1,2l 2 #", "1,2nu 2 l", "1,2#2l"] {
        let mut editor = Editor::with_text("alpha\n\tbeta\n gamma\ndelta".into());
        rv_ex::Executor.execute(&mut editor, command).unwrap();
        assert_eq!(
            editor.history_output().unwrap().lines(),
            &["  2 ^Ibeta$", "  3  gamma$"],
            "{command}"
        );
        assert_eq!(editor.cursor(), (2, 1), "{command}");
    }
}

#[test]
fn invalid_print_arguments_keep_the_cursor_and_abort_the_command_chain() {
    for (command, want) in [
        ("p 0 x|set number", "E939: Positive count required"),
        ("p2 #3|set number", "E488: Trailing characters: 3"),
        ("p l 2", "E488: Trailing characters: 2"),
        ("99p bad", "E16: Invalid range"),
        ("99p!", "E477: No ! allowed"),
    ] {
        let mut editor = Editor::with_text("alpha\n\tbeta\n gamma\ndelta".into());
        editor.handle(Event::Key(Key::Char('h')));
        editor.set_cursor(rv_core::Pos { line: 0, byte: 3 });
        let error = rv_ex::Executor.execute(&mut editor, command).unwrap_err();
        assert_eq!(error, want, "{command}");
        assert_eq!(editor.message(), Some(want), "{command}");
        assert_eq!(editor.cursor(), (0, 3), "{command}");
        assert_eq!(
            editor.option("number"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
    }
}

#[test]
fn quoted_print_arguments_are_unquoted_before_count_and_flag_validation() {
    for command in [
        "p 2",
        "p \u{16}2",
        "p 2\\|set number",
        "p 2\u{16}\" comment",
    ] {
        let mut editor = Editor::with_text("alpha\n\tbeta\n gamma".into());
        rv_ex::Executor.execute(&mut editor, command).unwrap();
        assert_eq!(
            editor.history_output().unwrap().lines(),
            &["alpha", "        beta"],
            "{command}"
        );
        assert_eq!(
            editor.option("number"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
    }
}
