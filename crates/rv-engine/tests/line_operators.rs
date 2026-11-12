use rv_core::Pos;
use rv_engine::{Editor, Event, Key, Mode};
fn keys(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        editor.handle(Event::Key(if c == '\u{1b}' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
}
#[test]
fn line_deletion_uses_one_transaction_and_invalidates_deleted_marks() {
    let mut editor = Editor::with_text("abc\ndef\n  ghi".into());
    editor.set_mark('a', Pos { line: 0, byte: 1 });
    editor.set_mark('b', Pos { line: 2, byte: 3 });
    keys(&mut editor, "2dd");
    assert_eq!(editor.buffer().text(), "  ghi");
    assert_eq!(editor.cursor(), (0, 2));
    assert_eq!(editor.buffer().version(), 1);
    assert_eq!(editor.buffer().mark('a'), None);
    assert_eq!(editor.buffer().mark('b'), Some(Pos { line: 0, byte: 3 }));
    assert_eq!(
        editor.registers()["1"],
        ["abc\ndef\n".to_owned(), "V".to_owned()]
    );
}
#[test]
fn change_keeps_one_line_and_enters_insert_at_its_beginning() {
    let mut editor = Editor::with_text("abc\ndef\nghi".into());
    keys(&mut editor, "2cc");
    assert_eq!(editor.buffer().text(), "\nghi");
    assert_eq!(editor.cursor(), (0, 0));
    assert_eq!(editor.mode(), Mode::Insert);
    keys(&mut editor, "X\u{1b}");
    assert_eq!(editor.buffer().text(), "X\nghi");
    assert_eq!(
        editor.registers()["1"],
        ["abc\ndef\n".to_owned(), "V".to_owned()]
    );
}
#[test]
fn yank_does_not_change_cursor_or_buffer_and_put_uses_the_first_inserted_line() {
    let mut editor = Editor::with_text("  日本\ntail".into());
    keys(&mut editor, "l2yy");
    assert_eq!(editor.cursor(), (0, 1));
    assert_eq!(editor.buffer().version(), 0);
    keys(&mut editor, "G2p");
    assert_eq!(
        editor.buffer().text(),
        "  日本\ntail\n  日本\ntail\n  日本\ntail"
    );
    assert_eq!(editor.cursor(), (2, 2));
    assert_eq!(editor.buffer().version(), 1);
}
#[test]
fn deletion_and_change_at_end_keep_the_required_empty_placeholder() {
    for (text, keys_, expected) in [
        ("a\nb", "Gdd", "a"),
        ("a\nb", "99dd", ""),
        ("a\n", "Gdd", "a"),
        ("", "dd", ""),
        ("a\nb", "GccX\u{1b}", "a\nX"),
    ] {
        let mut editor = Editor::with_text(text.into());
        keys(&mut editor, keys_);
        assert_eq!(editor.buffer().text(), expected);
    }
    let mut editor = Editor::default();
    keys(&mut editor, "dd");
    assert_eq!(editor.buffer().version(), 0);
    assert_eq!(editor.registers()["1"], [String::new(), String::new()]);
}
#[test]
fn p_and_p_before_support_named_character_registers_and_counts() {
    let mut editor = Editor::with_text("日本abc".into());
    keys(&mut editor, "\"ax\"a2p");
    assert_eq!(editor.buffer().text(), "本日日abc");
    assert_eq!(editor.cursor(), (0, 6));
    keys(&mut editor, "\"aP");
    assert_eq!(editor.buffer().text(), "本日日日abc");
}
#[test]
fn counted_line_operator_fails_when_already_on_the_last_line() {
    for text in ["", "abc", "a\nb"] {
        for op in ["2dd", "2cc", "2yy"] {
            let mut editor = Editor::with_text(text.into());
            keys(&mut editor, "G");
            keys(&mut editor, op);
            assert_eq!(editor.buffer().text(), text);
            assert_eq!(editor.buffer().version(), 0);
            assert_eq!(editor.mode(), Mode::Normal);
            assert_eq!(editor.registers()["\""], [String::new(), String::new()]);
        }
    }
}
#[test]
fn putting_a_characterwise_leading_newline_keeps_the_cursor_on_a_normal_character() {
    use rv_engine::{Register, RegisterKind, RegisterName};
    let mut editor = Editor::with_text("abc".into());
    keys(&mut editor, "$");
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: "\nX".into(),
            kind: RegisterKind::Charwise,
        },
    );
    keys(&mut editor, "\"ap");
    assert_eq!(editor.buffer().text(), "abc\nX");
    assert_eq!(editor.cursor(), (0, 2));
}

#[test]
fn line_deletion_reports_the_actual_delta_above_the_report_threshold() {
    for (count, report, expected) in [
        (1, 0, Some("1 line less")),
        (1, 1, None),
        (2, 0, Some("2 fewer lines")),
        (3, 2, Some("3 fewer lines")),
        (3, 3, None),
    ] {
        let mut editor = Editor::with_text("a\nb\nc\nd".into());
        editor
            .set_option("report", rv_engine::OptionValue::Int(report))
            .unwrap();
        keys(&mut editor, &format!("{count}dd"));
        assert_eq!(editor.message(), expected, "{count}/{report}");
        assert_eq!(editor.message_keeps_text_cursor(), expected.is_some());
    }
}
