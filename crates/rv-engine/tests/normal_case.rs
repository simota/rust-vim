use rv_engine::{Editor, Effect, Event, Key, OptionValue};
fn keys(editor: &mut Editor, keys: &str) -> Vec<Effect> {
    keys.chars()
        .flat_map(|key| editor.handle(Event::Key(Key::Char(key))))
        .collect()
}
#[test]
fn case_operators_keep_registers_and_undo_as_one_change() {
    for (command, expected) in [
        ("guw", "mixed rest"),
        ("gUw", "MIXED rest"),
        ("g~~", "mIxEd REST"),
    ] {
        let mut editor = Editor::with_text("MiXeD rest".into());
        let registers = editor.registers();
        keys(&mut editor, command);
        assert_eq!(editor.buffer().text(), expected, "{command}");
        assert_eq!(editor.registers(), registers);
        assert_eq!(editor.cursor(), (0, 0));
        keys(&mut editor, "u");
        assert_eq!(editor.buffer().text(), "MiXeD rest");
    }
}
#[test]
fn tilde_moves_forward_and_repeats_without_recording_a_register() {
    let mut editor = Editor::with_text("abCD".into());
    keys(&mut editor, "~");
    assert_eq!(editor.buffer().text(), "AbCD");
    assert_eq!(editor.cursor(), (0, 1));
    keys(&mut editor, ".");
    assert_eq!(editor.buffer().text(), "ABCD");
    assert_eq!(editor.cursor(), (0, 2));
}
#[test]
fn readonly_case_operators_wait_before_saving_and_leave_empty_headers_on_interrupt() {
    for command in ["~", "guw", "gUw", "g~~"] {
        let mut editor = Editor::with_text("abcdef\nnext".into());
        editor.set_option("ro", OptionValue::Bool(true)).unwrap();
        let request = keys(&mut editor, command)
            .into_iter()
            .find_map(|effect| match effect {
                Effect::WarnReadonly { request } => Some(request),
                _ => None,
            })
            .expect("case operator must pause");
        assert_eq!(editor.buffer().text(), "abcdef\nnext");
        assert_eq!(editor.buffer().undo_sequence(), 0);
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: true,
        });
        assert_eq!(editor.buffer().text(), "abcdef\nnext");
        assert_eq!(editor.buffer().undo_sequence(), 1);
        assert!(!editor.is_modified());
    }
}

#[test]
fn case_search_operator_repeats_its_prefix_and_search() {
    let mut editor = Editor::with_text("abc END\nabc END".into());
    for key in "gU/END\r".chars() {
        editor.handle(Event::Key(if key == '\r' {
            Key::Enter
        } else {
            Key::Char(key)
        }));
    }
    assert_eq!(editor.buffer().text(), "ABC END\nabc END");
    keys(&mut editor, "j.");
    assert_eq!(editor.buffer().text(), "ABC END\nABC END");
}

#[test]
fn uppercase_expands_sharp_s_and_exclusive_marks_use_the_previous_character_head() {
    let mut editor = Editor::with_text("ÄİſǅßKAb\nÉx".into());
    keys(&mut editor, "gUw");
    assert_eq!(editor.buffer().text(), "ÄİSǄSSKAb\nÉx");
    assert_eq!(
        editor.buffer().mark(']').unwrap(),
        rv_core::Pos { line: 0, byte: 8 }
    );
}
#[test]
fn line_case_operator_leaves_the_cursor_at_column_zero() {
    let mut editor = Editor::with_text("  Ab cD\n   Ef".into());
    keys(&mut editor, "gUU");
    assert_eq!(editor.buffer().text(), "  AB CD\n   Ef");
    assert_eq!(editor.cursor(), (0, 0));
}
