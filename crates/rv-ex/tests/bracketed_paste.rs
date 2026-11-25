use rv_engine::{Editor, Event, Key, Mode, OptionValue};
use rv_ex::Executor;
use std::rc::Rc;

fn editor() -> Editor {
    Editor::with_text("alpha\n  beta\ngamma".into()).with_ex_handler(Rc::new(Executor))
}

fn keys(editor: &mut Editor, input: &str) {
    for c in input.chars() {
        editor.handle(Event::Key(if c == '\x1b' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
}

#[test]
fn normal_paste_appends_literal_text_and_undo_and_dot_repeat_treat_it_as_one_change() {
    let mut editor = editor();
    keys(&mut editor, "l");
    editor.handle(Event::Paste("X\x1b\r\nY".into()));
    assert_eq!(editor.mode(), Mode::Normal);
    assert_eq!(editor.buffer().text(), "alX\x1b\n\nYpha\n  beta\ngamma");
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "alpha\n  beta\ngamma");

    keys(&mut editor, "gg0l");
    editor.handle(Event::Paste("XY".into()));
    keys(&mut editor, ".");
    assert_eq!(editor.buffer().text(), "alXYXYpha\n  beta\ngamma");
}

#[test]
fn insert_paste_stays_in_insert_and_keeps_tabs_literal() {
    let mut editor = editor();
    editor
        .set_option("expandtab", OptionValue::Bool(true))
        .unwrap();
    keys(&mut editor, "2G$i");
    editor.handle(Event::Paste("A\n\tB".into()));
    assert_eq!(editor.mode(), Mode::Insert);
    keys(&mut editor, "C\x1b");
    assert_eq!(editor.buffer().text(), "alpha\n  betA\n\tBCa\ngamma");
}

#[test]
fn visual_line_paste_replaces_the_selection_and_pending_operator_discards_payload() {
    let mut visual = editor();
    keys(&mut visual, "Vj");
    visual.handle(Event::Paste("X\nY".into()));
    assert_eq!(visual.mode(), Mode::Normal);
    assert_eq!(visual.buffer().text(), "X\nYgamma");
    keys(&mut visual, "u");
    assert_eq!(visual.buffer().text(), "alpha\n  beta\ngamma");

    let mut pending = editor();
    keys(&mut pending, "d");
    pending.handle(Event::Paste("XYZ".into()));
    assert_eq!(pending.buffer().text(), "alpha\n  beta\ngamma");
}

#[test]
fn the_command_line_paste_waits_for_typed_enter() {
    let mut editor = editor();
    keys(&mut editor, ":");
    editor.handle(Event::Paste("s/alpha/ALPHA/".into()));
    assert_eq!(editor.buffer().text(), "alpha\n  beta\ngamma");
    assert_eq!(editor.command_line(), Some("s/alpha/ALPHA/"));
    editor.handle(Event::Key(Key::Enter));
    assert_eq!(editor.buffer().text(), "ALPHA\n  beta\ngamma");
}

#[test]
fn first_column_paste_inserts_but_dot_appends_and_replace_consumes_one_character() {
    let mut editor = editor();
    editor.handle(Event::Paste("XY".into()));
    assert_eq!(editor.buffer().text(), "XYalpha\n  beta\ngamma");
    keys(&mut editor, ".");
    assert_eq!(editor.buffer().text(), "XYXYalpha\n  beta\ngamma");
    keys(&mut editor, "l0r");
    editor.handle(Event::Paste("abcd".into()));
    assert_eq!(editor.buffer().text(), "aYXYalpha\n  beta\ngamma");
}
