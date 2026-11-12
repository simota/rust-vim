use rv_engine::{Editor, Event, Key, OptionValue};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn input(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(if c == '\r' {
            Key::Enter
        } else {
            Key::Char(c)
        }));
    }
}
#[test]
fn multiple_queries_keep_logical_capture_and_publish_interactive_rows() {
    let mut editor = editor();
    editor.execute_ex("set sw? nu?");
    assert_eq!(editor.message(), Some("  shiftwidth=8\nnonumber"));
    assert!(editor.history_output().is_none());
    input(&mut editor, ":set sw? nu?\r");
    assert_eq!(
        editor.history_output().unwrap().raw_lines(),
        ["  shiftwidth=8", "nonumber"]
    );
    assert!(editor.message().is_none());
    input(&mut editor, "\r");
    assert!(editor.history_output().is_none());
    assert_eq!(editor.cursor(), (0, 0));
}
#[test]
fn more_cancels_the_bar_tail_but_keeps_same_command_option_updates() {
    for (tail, number) in [("nu", true), ("| set nu", false)] {
        let mut editor = editor();
        input(&mut editor, &format!(":set {}{tail}\r", "sw? ".repeat(30)));
        assert!(editor.history_output().unwrap().more());
        input(&mut editor, "q");
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(number)));
        assert_eq!(editor.buffer().text(), "abcdef\nnext\nlast");
    }
}
#[test]
fn completing_more_resumes_the_bar_tail() {
    let mut editor = editor();
    input(
        &mut editor,
        &format!(":set {}| set nu\r", "sw? ".repeat(30)),
    );
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    input(&mut editor, "G");
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
    assert_eq!(editor.buffer().text(), "abcdef\nnext\nlast");
}
