use rv_engine::{Editor, Event, Key, OptionValue};
use std::rc::Rc;

fn command(editor: &mut Editor, command: &str) {
    editor.handle(Event::Key(Key::Char(':')));
    for character in command.chars() {
        editor.handle(Event::Key(Key::Char(character)));
    }
    editor.handle(Event::Key(Key::Enter));
}

#[test]
fn negative_textwidth_reports_e487_for_local_updates() {
    for (scope, local, global, message) in [
        ("set", 0, 0, Some("E487: Argument must be positive: tw=-1")),
        (
            "setlocal",
            0,
            8,
            Some("E487: Argument must be positive: tw=-1"),
        ),
        ("setglobal", 8, -1, None),
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        command(&mut editor, "set tw=8");
        command(&mut editor, &format!("{scope} tw=-1"));
        assert_eq!(editor.option("textwidth"), Some(&OptionValue::Int(local)));
        assert_eq!(editor.global_option("tw"), Some(&OptionValue::Int(global)));
        assert_eq!(editor.message(), message);
    }
}

#[test]
fn wrapmargin_accepts_negative_values_and_local_reset_uses_the_global_value() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    command(&mut editor, "setglobal wm=-1");
    assert_eq!(editor.option("wm"), Some(&OptionValue::Int(0)));
    command(&mut editor, "setlocal wrapmargin<");
    assert_eq!(editor.option("wrapmargin"), Some(&OptionValue::Int(-1)));
    assert_eq!(editor.global_option("wm"), Some(&OptionValue::Int(-1)));
    assert_eq!(editor.message(), None);
}
