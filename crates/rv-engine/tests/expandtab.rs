use rv_engine::{Editor, Effect, Event, Key, OptionTarget, OptionValue, RegisterName};

fn keys(editor: &mut Editor, input: &str) {
    for character in input.chars() {
        let key = if character == '\x1b' {
            Key::Escape
        } else {
            Key::Char(character)
        };
        let mut effects = editor.handle(Event::Key(key));
        while !effects.is_empty() {
            effects = effects
                .into_iter()
                .flat_map(|effect| match effect {
                    Effect::ContinueInput => editor.handle(Event::ContinueInput),
                    other => panic!("unexpected effect: {other:?}"),
                })
                .collect();
        }
    }
}

#[test]
fn insert_tab_uses_the_virtual_column_and_one_undo_group() {
    for (initial, expected) in [
        ("AB", "AB      "),
        ("日本e\u{301}", "日本e\u{301}   "),
        ("\tX", "\tX       "),
    ] {
        let mut editor = Editor::with_text(initial.into());
        assert_eq!(editor.option("et"), Some(&OptionValue::Bool(false)));
        editor
            .set_option_with_target("et", OptionValue::Bool(true), OptionTarget::Local)
            .unwrap();
        assert_eq!(
            editor.global_option("expandtab"),
            Some(&OptionValue::Bool(false))
        );
        keys(&mut editor, "A\t\x1b");
        assert_eq!(editor.buffer().text(), expected);
        assert_eq!(editor.buffer().undo_sequence(), 1);
        keys(&mut editor, "u");
        assert_eq!(editor.buffer().text(), initial);
    }
}

#[test]
fn repeating_an_expanded_tab_uses_the_current_column_and_setting() {
    let mut editor = Editor::with_text("AB".into());
    editor.set_option("et", OptionValue::Bool(true)).unwrap();
    keys(&mut editor, "i\t\x1b");
    assert_eq!(editor.buffer().text(), "        AB");
    assert_eq!(
        editor
            .register(RegisterName::new('.').unwrap())
            .unwrap()
            .text
            .to_bytes(),
        b"\t"
    );
    keys(&mut editor, ".");
    assert_eq!(editor.buffer().text(), "         AB");
    editor.set_option("et", OptionValue::Bool(false)).unwrap();
    keys(&mut editor, ".");
    assert_eq!(editor.buffer().text(), "       \t  AB");
}

#[test]
fn binary_saves_expandtab_on_entry_and_restores_it_on_exit() {
    let mut editor = Editor::with_text("AB".into());
    editor.set_option("et", OptionValue::Bool(true)).unwrap();
    editor.set_option("bin", OptionValue::Bool(true)).unwrap();
    assert_eq!(editor.option("et"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.global_option("et"), Some(&OptionValue::Bool(false)));

    editor.set_option("et", OptionValue::Bool(true)).unwrap();
    editor.set_option("bin", OptionValue::Bool(true)).unwrap();
    assert_eq!(editor.option("et"), Some(&OptionValue::Bool(false)));
    editor.set_option("bin", OptionValue::Bool(false)).unwrap();
    assert_eq!(editor.option("et"), Some(&OptionValue::Bool(true)));
    assert_eq!(editor.global_option("et"), Some(&OptionValue::Bool(true)));
}

#[test]
fn global_binary_does_not_change_expandtab_and_new_buffers_own_their_restore_value() {
    let mut editor = Editor::with_text("AB".into());
    editor.set_option("et", OptionValue::Bool(true)).unwrap();
    editor
        .set_option_with_target("bin", OptionValue::Bool(true), OptionTarget::Global)
        .unwrap();
    assert_eq!(editor.option("et"), Some(&OptionValue::Bool(true)));
    assert_eq!(editor.global_option("et"), Some(&OptionValue::Bool(true)));

    editor.execute_empty_file(true).unwrap();
    assert!(editor.binary());
    assert_eq!(editor.option("et"), Some(&OptionValue::Bool(true)));
    editor
        .set_option_with_target("bin", OptionValue::Bool(false), OptionTarget::Local)
        .unwrap();
    assert_eq!(editor.option("et"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.global_option("et"), Some(&OptionValue::Bool(true)));
}

#[test]
fn leaving_local_binary_via_set_restores_the_previous_global_saved_value() {
    let mut editor = Editor::default();
    editor.set_option("et", OptionValue::Bool(true)).unwrap();
    editor.set_option("bin", OptionValue::Bool(true)).unwrap();
    editor.set_option("bin", OptionValue::Bool(false)).unwrap();
    editor.set_option("et", OptionValue::Bool(false)).unwrap();
    editor
        .set_option_with_target("bin", OptionValue::Bool(true), OptionTarget::Local)
        .unwrap();
    editor.set_option("bin", OptionValue::Bool(false)).unwrap();
    assert_eq!(editor.option("et"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.global_option("et"), Some(&OptionValue::Bool(true)));
}

#[test]
fn quoted_tab_stays_literal_during_insert_and_replay() {
    for quotation in ["\x16\t", "\x11\t", "\x16009", "\x16x09"] {
        let mut editor = Editor::with_text("AB".into());
        editor.set_option("et", OptionValue::Bool(true)).unwrap();
        keys(&mut editor, &format!("i{quotation}\x1b"));
        assert_eq!(editor.buffer().text(), "\tAB", "{quotation:?}");
        assert_eq!(
            editor
                .register(RegisterName::new('.').unwrap())
                .unwrap()
                .text
                .to_bytes(),
            b"\x16\t"
        );
        keys(&mut editor, ".");
        assert_eq!(editor.buffer().text(), "\t\tAB");
    }
}

#[test]
fn quoted_decimal_returns_the_first_non_digit_to_insert() {
    let mut editor = Editor::default();
    editor.set_option("et", OptionValue::Bool(true)).unwrap();
    keys(&mut editor, "i\x169z\x1b");
    assert_eq!(editor.buffer().text(), "\tz");
    assert_eq!(
        editor
            .register(RegisterName::new('.').unwrap())
            .unwrap()
            .text
            .to_bytes(),
        b"\x16\tz"
    );
}

#[test]
fn quoted_digits_keep_decimal_encoding_in_the_insert_register() {
    let mut editor = Editor::default();
    keys(&mut editor, "i\x16u0031\x1b");
    assert_eq!(editor.buffer().text(), "1");
    assert_eq!(
        editor
            .register(RegisterName::new('.').unwrap())
            .unwrap()
            .text
            .to_bytes(),
        b"\x16049"
    );
    keys(&mut editor, ".");
    assert_eq!(editor.buffer().text(), "11");
}

#[test]
fn insert_quotation_keeps_received_terminal_bytes_and_repeats_them() {
    let mut editor = Editor::with_text("AB".into());
    keys(&mut editor, "i\x16");
    let effects = editor.handle(Event::TerminalInput {
        raw: vec![Key::Escape, Key::Char('['), Key::Char('A')],
        key: Key::Up,
    });
    assert!(effects.is_empty(), "{effects:?}");
    keys(&mut editor, "X\x1b");
    assert_eq!(editor.buffer().text(), "\x1b[AXAB");
    keys(&mut editor, ".");
    assert_eq!(editor.buffer().text(), "\x1b[A\x1b[AXXAB");
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "\x1b[AXAB");
}

#[test]
fn insert_quotation_reduces_buffered_protocol_unless_shifted() {
    for (prefix, expected, repeated) in [
        (Key::Char('\x16'), "\x01", "\x01\x01XXAB"),
        (
            Key::Modified {
                character: 'V',
                modifiers: 6,
            },
            "\x1b[97;5u",
            "\x1b[97;5u\x1b[97;5uXXAB",
        ),
    ] {
        let mut editor = Editor::with_text("AB".into());
        keys(&mut editor, "i");
        assert!(editor.handle(Event::Key(prefix)).is_empty());
        let raw = std::iter::once(Key::Escape)
            .chain("[97;5u".chars().map(Key::Char))
            .collect();
        let effects = editor.handle(Event::TerminalInput {
            raw,
            key: Key::Char('\x01'),
        });
        assert!(effects.is_empty(), "{effects:?}");
        keys(&mut editor, "X\x1b");
        assert_eq!(editor.buffer().text(), format!("{expected}XAB"));
        keys(&mut editor, ".");
        assert_eq!(editor.buffer().text(), repeated);
    }
}
