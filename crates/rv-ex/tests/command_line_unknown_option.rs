use rv_engine::{Editor, ExHandler};
#[test]
fn unknown_set_options_report_native_e518_with_the_original_argument() {
    for word in ["zzz", "zzz=1", "nozzz?", "invzzz", "zzz&"] {
        let mut e = Editor::default();
        assert_eq!(
            rv_ex::Executor
                .execute(&mut e, &format!("set {word}"))
                .unwrap_err(),
            format!("E518: Unknown option: {word}")
        );
        assert!(e.message_keeps_text_cursor());
    }
}

#[test]
fn unknown_ex_commands_report_native_e492_with_the_original_input() {
    for input in ["zzz", "zzz foo", "zzz   ", "   zzz foo"] {
        let mut e = Editor::default();
        assert_eq!(
            rv_ex::Executor.execute(&mut e, input).unwrap_err(),
            format!("E492: Not an editor command: {input}")
        );
    }
}

#[test]
fn typed_leading_spaces_are_omitted_from_the_unknown_command_diagnostic() {
    use rv_engine::{Event, Key};
    let mut e = Editor::default().with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    for c in format!(":{}zzz", " ".repeat(170)).chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
    e.handle(Event::Key(Key::Enter));
    assert_eq!(
        e.history_output().unwrap().lines(),
        &["E492: Not an editor command: zzz"]
    );
}
