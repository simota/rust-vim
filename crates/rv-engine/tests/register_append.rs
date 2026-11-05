use rv_engine::{Editor, Event, Key, Register, RegisterKind, RegisterName};
fn name(c: char) -> RegisterName {
    RegisterName::new(c).unwrap()
}
fn keys(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
}
#[test]
fn operator_append_retains_block_width_until_a_linewise_yank_overrides_it() {
    let mut editor = Editor::with_text("XYZ".into());
    editor.set_register(
        name('a'),
        Register {
            text: "aa\nb".into(),
            kind: RegisterKind::Blockwise { width: 2 },
        },
    );
    keys(&mut editor, "\"Ax");
    assert_eq!(
        editor.register(name('a')).as_deref(),
        Some(&Register {
            text: "aa\nb\nX".into(),
            kind: RegisterKind::Blockwise { width: 2 }
        })
    );
    keys(&mut editor, "\"Ayy");
    assert_eq!(
        editor.register(name('a')).as_deref(),
        Some(&Register {
            text: "aa\nb\nX\nYZ\n".into(),
            kind: RegisterKind::Linewise
        })
    );
}
#[test]
fn preparing_an_uppercase_register_uses_setreg_rules_rather_than_operator_rules() {
    let mut editor = Editor::default();
    editor.set_register(
        name('a'),
        Register {
            text: "a".into(),
            kind: RegisterKind::Charwise,
        },
    );
    editor.set_register(
        name('A'),
        Register {
            text: "b\n".into(),
            kind: RegisterKind::Linewise,
        },
    );
    assert_eq!(
        editor.register(name('a')).as_deref(),
        Some(&Register {
            text: "ab\n".into(),
            kind: RegisterKind::Linewise
        })
    );
    editor.set_register(
        name('A'),
        Register {
            text: "c\nd".into(),
            kind: RegisterKind::Blockwise { width: 4 },
        },
    );
    assert_eq!(
        editor.register(name('a')).as_deref(),
        Some(&Register {
            text: "ab\nc\nd".into(),
            kind: RegisterKind::Blockwise { width: 4 }
        })
    );
}
