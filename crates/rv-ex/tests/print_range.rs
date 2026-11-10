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
