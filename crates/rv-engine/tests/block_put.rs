use rv_core::Pos;
use rv_engine::{Editor, Event, Key, Register, RegisterKind, RegisterName};
fn keys(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
}
fn block(editor: &mut Editor, text: &str, width: usize) {
    assert!(editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: text.into(),
            kind: RegisterKind::Blockwise { width }
        }
    ));
}
#[test]
fn block_put_pads_between_copies_and_before_existing_text_but_not_at_eol() {
    let mut editor = Editor::with_text("abc\nx".into());
    block(&mut editor, "X\nY", 3);
    keys(&mut editor, "l\"a2p");
    assert_eq!(editor.buffer().text(), "abX  X  c\nx Y  Y");
    assert_eq!(editor.cursor(), (0, 2));
    assert_eq!(editor.buffer().version(), 1);
}
#[test]
fn tabs_are_split_into_spaces_while_wide_characters_move_after_the_block() {
    for (text, expected) in [
        ("abc\n\tx", "aXbc\n Y       x"),
        ("abc\n日本", "aXbc\n Y日本"),
    ] {
        let mut editor = Editor::with_text(text.into());
        block(&mut editor, "X\nY", 1);
        keys(&mut editor, "l\"aP");
        assert_eq!(editor.buffer().text(), expected);
        assert_eq!(editor.cursor(), (0, 1));
    }
}
#[test]
fn short_lines_and_new_lines_keep_marks_and_one_transaction() {
    let mut editor = Editor::with_text("abc\nx".into());
    editor.set_mark('a', Pos { line: 1, byte: 0 });
    block(&mut editor, "X\nY\nZ", 2);
    keys(&mut editor, "l\"ap");
    assert_eq!(editor.buffer().text(), "abX c\nx Y\n  Z");
    assert_eq!(editor.buffer().version(), 1);
    assert_eq!(editor.buffer().mark('a'), Some(Pos { line: 1, byte: 0 }));
    let mut editor = Editor::default();
    block(&mut editor, "X\nY", 2);
    keys(&mut editor, "\"ap");
    assert_eq!(editor.buffer().text(), "X\nY");
    assert_eq!(editor.cursor(), (0, 0));
}
#[test]
fn block_rows_keep_a_final_empty_row_and_vims_non_ascii_padding_rule() {
    let mut editor = Editor::with_text("abc".into());
    block(&mut editor, "X\n", 3);
    keys(&mut editor, "\"ap");
    assert_eq!(editor.buffer().text(), "aX  bc\n ");
    for value in ["日\nx", "e\u{301}\nx"] {
        let mut editor = Editor::with_text("abc\nx".into());
        block(&mut editor, value, 4);
        keys(&mut editor, "\"ap");
        assert_eq!(
            editor.buffer().text(),
            format!("a{}bc\nxx", value.split('\n').next().unwrap())
        );
    }
}
#[test]
fn legacy_padding_counts_a_combining_scalar_as_one_cell_before_its_continuation_bytes() {
    let mut editor = Editor::with_text("abc\nx".into());
    block(&mut editor, "e\u{301}\nx", 10);
    keys(&mut editor, "\"ap");
    assert_eq!(editor.buffer().text(), "ae\u{301}    bc\nxx");
}
#[test]
fn a_wide_character_at_the_wrap_boundary_adds_its_marker_cell_to_the_target_column() {
    let mut editor = Editor::with_text(format!("{}日x\nabc", "a".repeat(79)));
    block(&mut editor, "X\nY", 1);
    keys(&mut editor, "79l\"aP");
    assert_eq!(
        editor.buffer().text(),
        format!("{} X日x\nabc{}Y", "a".repeat(79), " ".repeat(77))
    );
    assert_eq!(editor.cursor(), (0, 80));
}
#[test]
fn oversized_block_put_preserves_text_and_matches_vims_cursor_and_modified_state() {
    let mut editor = Editor::with_text("abc".into());
    block(&mut editor, "X", 3);
    keys(&mut editor, "\"a999999999p");
    assert_eq!(editor.buffer().text(), "abc");
    assert_eq!(editor.cursor(), (0, 1));
    assert_eq!(editor.buffer().version(), 1);
    assert!(
        editor
            .message()
            .is_some_and(|message| message.contains("長すぎ"))
    );
}

#[test]
fn block_put_uses_full_width_after_the_numbered_row_when_cpo_contains_n() {
    let original = format!("{}界end\n012345678901234567890123456789", "a".repeat(19));
    for (flag, second_line) in [
        (false, "012345678901234567890Y123456789"),
        (true, "0123456789012345678901Y23456789"),
    ] {
        let mut editor = Editor::with_text(original.clone());
        editor.handle(Event::Resize { cols: 12, rows: 24 });
        editor
            .set_option("number", rv_engine::OptionValue::Bool(true))
            .unwrap();
        if flag {
            editor
                .set_option("cpoptions", rv_engine::OptionValue::Str("n".into()))
                .unwrap();
        }
        block(&mut editor, "X\nY", 1);
        keys(&mut editor, "19l\"ap");
        assert_eq!(
            editor.buffer().text(),
            format!("{}界Xend\n{second_line}", "a".repeat(19))
        );
        assert_eq!(editor.cursor(), (0, 22));
        keys(&mut editor, "u");
        assert_eq!(editor.buffer().text(), original);
    }
}
