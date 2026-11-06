use rv_engine::{Editor, Event, Key, RegisterName};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::with_text("A\n  B\nC\nD".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
#[test]
fn delete_range_records_linewise_text_and_undo_cursor() {
    let mut e = editor();
    e.execute_ex("2,3delete");
    assert_eq!(e.buffer().text(), "A\nD");
    assert_eq!(e.cursor(), (1, 0));
    assert_eq!(
        e.register(RegisterName::new('1').unwrap())
            .unwrap()
            .text
            .as_str(),
        "  B\nC\n"
    );
    assert_eq!(e.mark('['), Some(rv_core::Pos { line: 1, byte: 0 }));
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.buffer().text(), "A\n  B\nC\nD");
    assert_eq!(e.cursor(), (1, 2));
}
#[test]
fn yank_preserves_cursor_and_uses_explicit_register() {
    let mut e = editor();
    e.set_cursor(rv_core::Pos { line: 3, byte: 0 });
    e.execute_ex("2,3y a");
    assert_eq!(e.cursor(), (3, 0));
    assert_eq!(
        e.register(RegisterName::new('a').unwrap())
            .unwrap()
            .text
            .as_str(),
        "  B\nC\n"
    );
    assert!(!e.is_modified());
    assert_eq!(e.mark('['), Some(rv_core::Pos { line: 1, byte: 0 }));
}
#[test]
fn count_begins_at_last_address_and_clamps_at_the_end() {
    let mut e = editor();
    e.execute_ex("1,3d a 100");
    assert_eq!(e.buffer().text(), "A\n  B");
    assert_eq!(
        e.register(RegisterName::new('a').unwrap())
            .unwrap()
            .text
            .as_str(),
        "C\nD\n"
    );
}
#[test]
fn black_hole_and_invalid_arguments_do_not_change_registers() {
    let mut e = editor();
    for command in ["d!", "d 0", "y 2 a", "d %", "y :"] {
        e.execute_ex(command);
        assert_eq!(e.buffer().text(), "A\n  B\nC\nD", "{command}");
        assert!(e.message().is_some(), "{command}");
    }
    e.execute_ex("2d _");
    assert_eq!(e.buffer().text(), "A\nC\nD");
    assert!(e.register(RegisterName::new('1').unwrap()).is_none());
}
#[test]
fn synchronous_ex_tail_reuses_the_edited_buffer() {
    let mut e = editor();
    e.execute_ex("2d | 2y a");
    assert_eq!(e.buffer().text(), "A\nC\nD");
    assert_eq!(
        e.register(RegisterName::new('a').unwrap())
            .unwrap()
            .text
            .as_str(),
        "C\n"
    );
}

#[test]
fn clipboard_writes_keep_order_even_if_the_later_ex_command_fails() {
    let mut e = editor();
    let effects = e.execute_ex("1y + | 2y + | set unknown=x");
    assert_eq!(effects.len(), 2);
    for (effect, expected) in effects.iter().zip(["A\n", "  B\n"]) {
        let rv_engine::Effect::SetClipboard { value, .. } = effect else {
            panic!("{effects:?}")
        };
        assert_eq!(value.text.as_str(), expected);
    }
    assert!(e.message().is_some());
}

#[test]
fn line_yank_after_option_expansion_emits_its_clipboard_effect() {
    let mut e = editor();
    let effects = e.execute_ex("set sh=$SHELL | 1y +");
    let [rv_engine::Effect::ExpandOption { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let effects = e.handle(Event::OptionExpanded {
        request: *request,
        result: Ok("/bin/sh".into()),
    });
    assert!(
        matches!(effects.as_slice(),[rv_engine::Effect::SetClipboard { value,.. }] if value.text.as_str()=="A\n")
    );
}

#[test]
fn semicolon_current_line_survives_later_validation_errors() {
    for command in ["2;9y", "2;3y :", "2;3d 0", "2;3d!"] {
        let mut e = editor();
        e.execute_ex(command);
        assert_eq!(e.cursor(), (1, 0), "{command}");
        assert_eq!(e.buffer().text(), "A\n  B\nC\nD");
        assert!(e.message().is_some());
    }
}

#[test]
fn overflowing_line_count_is_rejected_before_editing_or_register_writes() {
    let mut e = editor();
    e.execute_ex("2d 9223372036854775807");
    assert!(e.message().is_some());
    assert_eq!(e.buffer().text(), "A\n  B\nC\nD");
    assert!(e.register(RegisterName::new('1').unwrap()).is_none());
}

#[test]
fn semicolon_cursor_is_clamped_to_a_character_before_success_or_error() {
    for (command, expected) in [("1;2y", (0, 4)), ("2;8y", (1, 5)), ("2;3y :", (1, 5))] {
        let mut e = Editor::with_text("alpha\n  beta\nend column".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        e.set_cursor(rv_core::Pos { line: 2, byte: 9 });
        e.execute_ex(command);
        assert_eq!(e.cursor(), expected, "{command}");
    }
}

#[test]
fn clipboard_write_is_emitted_before_a_later_quit() {
    let mut e = editor();
    let effects = e.execute_ex("1y + | quit!");
    assert!(
        matches!(effects.as_slice(),[rv_engine::Effect::SetClipboard { value,.. },rv_engine::Effect::Quit] if value.text.as_str()=="A\n"),
        "{effects:?}"
    );
}
