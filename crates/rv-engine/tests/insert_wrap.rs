use rv_engine::{Editor, Effect, Event, Key, OptionTarget, OptionValue, RegisterName};

fn keys(editor: &mut Editor, input: &str) {
    for character in input.chars() {
        let key = match character {
            '\x1b' => Key::Escape,
            '\x08' => Key::Backspace,
            _ => Key::Char(character),
        };
        let mut effects = editor.handle(Event::Key(key));
        while !effects.is_empty() {
            assert_eq!(effects, [Effect::ContinueInput]);
            effects = editor.handle(Event::ContinueInput);
        }
    }
}

#[test]
fn wrap_uses_whitespace_and_preserves_the_unedited_suffix() {
    for (initial, input, expected) in [
        ("", "Ared blue green yellow", "red blue\ngreen\nyellow"),
        ("", "Aab-cd-ef-gh", "ab-cd-ef-gh"),
        ("", "A no trailing ", " no\ntrailing "),
        ("", "A a 日本語 本 末", " a\n日本語\n本 末"),
        ("", "A aa bb cc\x08d", " aa bb\ncd"),
        (
            " prefilled line",
            "Iaa bb cc dd",
            " aa bb\ncc ddprefilled line",
        ),
        (
            "日本e\u{301}\t中",
            "Ared blue green yellow",
            "日本e\u{301}\n中red\nblue\ngreen\nyellow",
        ),
    ] {
        let mut editor = Editor::with_text(initial.into());
        editor.set_option("tw", OptionValue::Int(8)).unwrap();
        keys(&mut editor, input);
        keys(&mut editor, "\x1b");
        assert_eq!(editor.buffer().text(), expected, "{input:?}");
        assert_eq!(editor.buffer().undo_sequence(), 1);
        keys(&mut editor, "u.");
        assert_eq!(editor.buffer().text(), expected, "{input:?}");
    }
}

#[test]
fn textwidth_overrides_wrapmargin_and_wrapmargin_accounts_for_numbers() {
    for (width, number, expected) in [
        (8, false, "red blue\ngreen\nyellow"),
        (0, false, "red blue\ngreen yellow"),
        (0, true, "red\nblue\ngreen\nyellow"),
    ] {
        let mut editor = Editor::default();
        editor.set_option("tw", OptionValue::Int(width)).unwrap();
        editor.set_option("wm", OptionValue::Int(68)).unwrap();
        editor
            .set_option("number", OptionValue::Bool(number))
            .unwrap();
        keys(&mut editor, "Ared blue green yellow\x1b");
        assert_eq!(editor.buffer().text(), expected);
        assert_eq!(
            editor
                .register(RegisterName::new('.').unwrap())
                .unwrap()
                .text
                .to_bytes(),
            b"red blue green yellow"
        );
    }
}

#[test]
fn binary_saves_width_options_and_new_buffers_inherit_the_saved_widths() {
    let mut editor = Editor::default();
    for (name, value) in [("tw", 8), ("wm", 6)] {
        editor.set_option(name, OptionValue::Int(value)).unwrap();
    }
    editor
        .set_option("binary", OptionValue::Bool(true))
        .unwrap();
    for name in ["tw", "wm"] {
        assert_eq!(editor.option(name), Some(&OptionValue::Int(0)));
        assert_eq!(editor.global_option(name), Some(&OptionValue::Int(0)));
    }
    editor.execute_empty_file(true).unwrap();
    editor
        .set_option_with_target("binary", OptionValue::Bool(false), OptionTarget::Local)
        .unwrap();
    for (name, value) in [("tw", 8), ("wm", 6)] {
        assert_eq!(editor.option(name), Some(&OptionValue::Int(value)));
        assert_eq!(editor.global_option(name), Some(&OptionValue::Int(0)));
    }
}

#[test]
fn automatic_wrap_continues_default_comment_leaders() {
    for (initial, expected) in [
        ("// hello", "// hellored\n// blue\n// green"),
        ("# hello", "# hellored\n# blue\n# green"),
        ("/* hello", "/* hellored\n * blue\n * green"),
        (" * hello", " * hellored\n * blue\n * green"),
        ("*/ hello", "*/ hellored\nblue\ngreen"),
        ("> hello", "> hellored\n> blue\n> green"),
        ("- hello", "- hellored\n  blue\ngreen"),
    ] {
        let mut editor = Editor::with_text(initial.into());
        editor.set_option("tw", OptionValue::Int(8)).unwrap();
        keys(&mut editor, "Ared blue green\x1b");
        assert_eq!(editor.buffer().text(), expected, "{initial:?}");
        keys(&mut editor, "u");
        assert_eq!(editor.buffer().text(), initial);
    }
}

#[test]
fn wrapping_moves_named_marks_with_text_and_allows_backspace_to_the_new_line_start() {
    let mut editor = Editor::with_text("aa bb cc dd".into());
    editor.set_option("tw", OptionValue::Int(6)).unwrap();
    keys(&mut editor, "0wmawmbwmcAx\x1b");
    assert_eq!(editor.buffer().text(), "aa bb\ncc ddx");
    let marks = |editor: &Editor| {
        ['a', 'b', 'c', '['].map(|name| {
            let pos = editor.mark(name).unwrap();
            (pos.line, pos.byte)
        })
    };
    assert_eq!(marks(&editor), [(0, 3), (1, 0), (1, 3), (0, 11)]);
    keys(&mut editor, "u\x12");
    assert_eq!(marks(&editor)[..3], [(0, 3), (1, 0), (1, 3)]);

    let mut editor = Editor::with_text("aa bb cc dd".into());
    editor.set_option("tw", OptionValue::Int(6)).unwrap();
    keys(&mut editor, "Axy\x08\x08\x08\x08\x1b");
    assert_eq!(editor.buffer().text(), "aa bb\ncc\n");
}
