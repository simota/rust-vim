use rv_engine::{Editor, Event, Key, Register, RegisterKind, RegisterName};
fn keys(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        editor.handle(Event::Key(if c == '\u{1b}' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
}
fn name(c: char) -> RegisterName {
    RegisterName::new(c).unwrap()
}
#[test]
fn typed_registers_and_projection_distinguish_absent_from_empty() {
    let mut editor = Editor::default();
    assert_eq!(editor.register(name('a')).as_deref(), None);
    editor.set_register(
        name('a'),
        Register {
            text: String::new().into(),
            kind: RegisterKind::Charwise,
        },
    );
    assert_eq!(editor.registers()["a"], [String::new(), "v".to_owned()]);
    assert_eq!(editor.registers()["b"], [String::new(), String::new()]);
}
#[test]
fn named_small_delete_and_black_hole_do_not_overwrite_default_history() {
    let mut editor = Editor::with_text("abcdef".into());
    keys(&mut editor, "x\"ax\"_x");
    assert_eq!(editor.buffer().text(), "def");
    assert_eq!(editor.register(name('a')).unwrap().text.as_str(), "b");
    assert_eq!(editor.register(name('-')).unwrap().text.as_str(), "a");
    assert_eq!(editor.register(name('"')).unwrap().text.as_str(), "b");
    assert!(editor.register(name('1')).is_none());
}
#[test]
fn numbered_deletes_rotate_and_named_yanks_leave_zero_unchanged() {
    let mut editor = Editor::with_text("a\nb\nc\nd".into());
    keys(&mut editor, "yy\"ayy\"bdddd");
    assert_eq!(editor.register(name('0')).unwrap().text.as_str(), "a\n");
    assert_eq!(editor.register(name('a')).unwrap().text.as_str(), "a\n");
    assert_eq!(editor.register(name('b')).unwrap().text.as_str(), "a\n");
    assert_eq!(editor.register(name('1')).unwrap().text.as_str(), "b\n");
    assert_eq!(editor.register(name('2')).unwrap().text.as_str(), "a\n");
    assert_eq!(
        editor.register(name('"')).unwrap().kind,
        RegisterKind::Linewise
    );
}
#[test]
fn uppercase_appends_follow_vim_line_and_character_combinations() {
    for (text, keys_, expected, kind) in [
        ("abcd", "\"ax\"Ax", "ab", RegisterKind::Charwise),
        ("ab\ncd", "\"axj\"Ayy", "a\ncd\n", RegisterKind::Linewise),
        ("ab\ncd", "\"ayyj\"Ax", "ab\nc\n", RegisterKind::Linewise),
    ] {
        let mut editor = Editor::with_text(text.into());
        keys(&mut editor, keys_);
        assert_eq!(
            editor.register(name('a')).as_deref(),
            Some(&Register {
                text: expected.into(),
                kind
            })
        );
        assert_eq!(
            editor.register(name('"')).as_deref(),
            editor.register(name('a')).as_deref()
        );
    }
}
#[test]
fn register_destination_permissions_match_vim() {
    for reg in ['.', ':', '%', '#', '/'] {
        let mut editor = Editor::with_text("abc\ndef".into());
        keys(&mut editor, &format!("\"{reg}dd"));
        if reg == '#' {
            assert_eq!(editor.buffer().text(), "def");
            assert_eq!(editor.buffer().version(), 1);
            assert_eq!(editor.register(name('0')).unwrap().text.as_str(), "abc\n");
            assert_eq!(
                editor.register(name('0')).unwrap().kind,
                RegisterKind::Linewise
            );
            assert!(editor.message().is_none());
        } else {
            assert_eq!(editor.buffer().text(), "abc\ndef");
            assert_eq!(editor.buffer().version(), 0);
            assert!(editor.message().is_some());
        }
    }
}
#[test]
fn preparing_register_values_preserves_the_unnamed_alias_and_normalizes_linewise_text() {
    let mut editor = Editor::with_text("abc".into());
    keys(&mut editor, "\"ax");
    editor.set_register(
        name('b'),
        Register {
            text: "line".into(),
            kind: RegisterKind::Linewise,
        },
    );
    assert_eq!(editor.register(name('"')).unwrap().text.as_str(), "a");
    assert_eq!(editor.register(name('b')).unwrap().text.as_str(), "line\n");
    editor.set_register(
        name('a'),
        Register {
            text: "Z".into(),
            kind: RegisterKind::Charwise,
        },
    );
    assert_eq!(editor.register(name('"')).unwrap().text.as_str(), "Z");
}
#[test]
fn the_entire_numbered_delete_history_rotates_without_touching_yank_zero() {
    let mut editor = Editor::with_text(
        (0..11)
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    );
    keys(&mut editor, "yy");
    for _ in 0..10 {
        keys(&mut editor, "dd");
    }
    assert_eq!(editor.register(name('0')).unwrap().text.as_str(), "0\n");
    for digit in 1..=9 {
        assert_eq!(
            editor
                .register(name(char::from_digit(digit, 10).unwrap()))
                .unwrap()
                .text
                .as_str(),
            format!("{}\n", 10 - digit)
        );
    }
}
