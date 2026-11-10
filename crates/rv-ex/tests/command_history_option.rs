use rv_engine::{Editor, Event, Key, OptionValue};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::default().with_ex_handler(Rc::new(rv_ex::Executor))
}
fn input(e: &mut Editor, s: &str) {
    for c in s.chars() {
        e.handle(Event::Key(if c == '\r' {
            Key::Enter
        } else {
            Key::Char(c)
        }));
    }
}
#[test]
fn querying_history_keeps_the_text_cursor() {
    let mut e = editor();
    input(&mut e, ":set hi?\r");
    assert_eq!(e.message(), Some("  history=50"));
    assert!(e.message_keeps_text_cursor());
}
#[test]
fn history_limits_report_the_native_error_after_clamping() {
    for (text, value, message) in [
        ("hi=-1", 0, "E487: Argument must be positive: hi=-1"),
        ("hi=10001", 10000, "E474: Invalid argument: hi=10001"),
    ] {
        let mut e = editor();
        input(&mut e, &format!(":set {text}\r"));
        assert_eq!(e.option("history"), Some(&OptionValue::Int(value)));
        assert_eq!(e.message(), Some(message));
        assert!(e.message_keeps_text_cursor());
    }
}
#[test]
fn history_vi_and_vim_resets_have_distinct_defaults() {
    let mut e = editor();
    input(&mut e, ":set hi&vi\r");
    assert_eq!(e.option("hi"), Some(&OptionValue::Int(0)));
    input(&mut e, ":set hi&vim\r");
    assert_eq!(e.option("history"), Some(&OptionValue::Int(50)));
}
