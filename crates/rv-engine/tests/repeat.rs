use rv_engine::{Editor, Event, Key, Register, RegisterKind, RegisterName};
fn keys(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(match c {
            '\x1b' => Key::Escape,
            '\r' | '\n' => Key::Enter,
            '\x7f' => Key::Backspace,
            c => Key::Char(c),
        }));
    }
}
fn reg(editor: &Editor, c: char) -> Option<String> {
    editor
        .register(RegisterName::new(c).unwrap())
        .map(|r| r.text.as_str().to_owned())
}
#[test]
fn counted_insert_replays_the_unit_but_keeps_only_one_unit_in_the_dot_register() {
    let mut editor = Editor::with_text("abcdef".into());
    keys(&mut editor, "3iXY\x1b");
    assert_eq!(editor.buffer().text(), "XYXYXYabcdef");
    assert_eq!(editor.cursor(), (0, 5));
    assert_eq!(reg(&editor, '.'), Some("XY".into()));
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "abcdef");
    keys(&mut editor, "\x12");
    assert_eq!(editor.buffer().text(), "XYXYXYabcdef");
}
#[test]
fn counted_open_lines_repeat_empty_and_nonempty_units_below_the_first_opened_line() {
    for (entry, expected) in [('o', "abcdef\nXY\nXY\nXY"), ('O', "XY\nXY\nXY\nabcdef")] {
        let mut editor = Editor::with_text("abcdef".into());
        keys(&mut editor, &format!("3{entry}XY\x1b"));
        assert_eq!(editor.buffer().text(), expected);
        assert_eq!(reg(&editor, '.'), Some("XY".into()));
    }
    let mut editor = Editor::with_text("abcdef".into());
    keys(&mut editor, "2O\x1b.");
    assert_eq!(editor.buffer().text(), "\n\n\n\nabcdef");
}
#[test]
fn insertion_counts_keep_raw_backspace_keys_and_repeat_newlines() {
    let mut editor = Editor::with_text("tail".into());
    keys(&mut editor, "2iabc\x7f\x1b");
    assert_eq!(editor.buffer().text(), "ababtail");
    assert_eq!(reg(&editor, '.'), Some("abc\u{80}kb".into()));
    keys(&mut editor, "u3iX\rY\x1b");
    assert_eq!(editor.buffer().text(), "X\nYX\nYX\nYtail");
}
#[test]
fn dot_replaces_the_count_and_keeps_the_new_count_for_the_next_repeat() {
    let mut editor = Editor::with_text("abcdefghijkl".into());
    keys(&mut editor, "2x3..");
    assert_eq!(editor.buffer().text(), "ijkl");
    let mut editor = Editor::with_text("abcdef".into());
    keys(&mut editor, "2iXY\x1b3.");
    assert_eq!(editor.buffer().text(), "XYXXYXYXYYabcdef");
    assert_eq!(reg(&editor, '.'), Some("XY".into()));
}
#[test]
fn combined_operator_counts_are_replaced_as_one_count() {
    let mut editor=Editor::with_text("one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen".into());
    keys(&mut editor, "2d3w3.");
    assert_eq!(
        editor.buffer().text(),
        "ten eleven twelve thirteen fourteen fifteen sixteen"
    );
}
#[test]
fn undo_does_not_replace_the_last_change_and_each_typed_dot_is_one_undo_group() {
    let mut editor = Editor::with_text("abcdef".into());
    keys(&mut editor, "iXY\x1bu.");
    assert_eq!(editor.buffer().text(), "XYabcdef");
    keys(&mut editor, ".u");
    assert_eq!(editor.buffer().text(), "XYabcdef");
}
#[test]
fn yanks_and_failed_objects_preserve_the_last_change_but_empty_insert_replaces_it() {
    for between in ["yy", "di\""] {
        let mut editor = Editor::with_text("abcdef".into());
        keys(&mut editor, &format!("iX\x1b{between}."));
        assert_eq!(editor.buffer().text(), "XXabcdef");
    }
    let mut editor = Editor::with_text("abcdef".into());
    keys(&mut editor, "iX\x1bi\x1b.");
    assert_eq!(editor.buffer().text(), "Xabcdef");
    assert_eq!(reg(&editor, '.'), Some("".into()));
}
#[test]
fn failed_x_and_rejected_register_destinations_do_not_replay_an_older_insert() {
    let mut editor = Editor::with_text("one\n".into());
    keys(&mut editor, "iX\x1bGx.");
    assert_eq!(editor.buffer().text(), "Xone\n");
    let mut editor = Editor::with_text("abcdef".into());
    keys(&mut editor, "iX\x1b\"%x.");
    assert_eq!(editor.buffer().text(), "Xabcdef");
}
#[test]
fn numbered_put_registers_advance_during_dot_replay() {
    let mut editor = Editor::with_text("abcdef".into());
    for (name, text) in [('1', "A"), ('2', "B"), ('3', "C")] {
        editor.set_register(
            RegisterName::new(name).unwrap(),
            Register {
                text: text.into(),
                kind: RegisterKind::Charwise,
            },
        );
    }
    keys(&mut editor, "\"1p..");
    assert_eq!(editor.buffer().text(), "aABCbcdef");
}
#[test]
fn putting_the_insert_register_records_the_expanded_insert_instead_of_another_put() {
    let mut editor = Editor::with_text("abcdef".into());
    keys(&mut editor, "iXY\x1b\".2p.");
    assert_eq!(editor.buffer().text(), "XYXYXYXYXYabcdef");
    assert_eq!(reg(&editor, '.'), Some("XYXY".into()));
}

#[test]
fn failed_change_replay_discards_the_insert_tail_and_preserves_typed_input() {
    for (initial, input, expected) in [
        ("abcdef", "c$XY\x1b2.", "XY"),
        ("(one) tail", "ci(XY\x1b2.", "(XY) tail"),
        ("one () tail", "ca(XY\x1b.", "one XY tail"),
    ] {
        let mut editor = Editor::with_text(initial.into());
        keys(&mut editor, input);
        assert_eq!(editor.buffer().text(), expected, "{input:?}");
        assert!(reg(&editor, '0').is_none());
    }
    let mut editor = Editor::with_text("abcdef".into());
    keys(&mut editor, "lcbXY\x1bu");
    editor.handle(Event::Input(vec![
        rv_engine::QueuedKey::typed(Key::Char('.')),
        rv_engine::QueuedKey::typed(Key::Char('l')),
    ]));
    assert_eq!(editor.buffer().text(), "abcdef");
    assert_eq!(editor.cursor(), (0, 1));
    assert_eq!(reg(&editor, '-'), Some("a".into()));
    assert!(reg(&editor, '0').is_none());
}

#[test]
fn rejected_operator_registers_still_resolve_the_start_before_repeating() {
    let mut editor = Editor::with_text("abcdef\nsecond".into());
    keys(&mut editor, "iXY\x1b\"%dd.");
    assert_eq!(editor.buffer().text(), "XYabcdef\nsecond");
    assert_eq!(editor.cursor(), (0, 0));
    keys(&mut editor, "ll\"%db");
    assert_eq!(editor.cursor(), (0, 0));
    keys(&mut editor, "\"%cc");
    assert_eq!(editor.mode(), rv_engine::Mode::Insert);
    keys(&mut editor, "Z\x1b.\x1b");
    assert_eq!(editor.buffer().text(), "ZXYabcdef\nsecond");
    assert_eq!(editor.mode(), rv_engine::Mode::Normal);
}

#[test]
fn repeating_a_clipboard_put_reads_it_again_and_keeps_the_count_override() {
    use rv_engine::{Clipboard, Effect};
    let mut editor = Editor::with_text("abc".into());
    keys(&mut editor, "\"+2");
    let first = editor.handle(Event::Key(Key::Char('p')));
    let [
        Effect::ReadClipboard {
            request,
            clipboard: Clipboard::Clipboard,
        },
    ] = first.as_slice()
    else {
        panic!("{first:?}")
    };
    editor.handle(Event::ClipboardRead {
        request: *request,
        result: Ok(Register {
            text: "X".into(),
            kind: RegisterKind::Charwise,
        }),
    });
    assert_eq!(editor.buffer().text(), "aXXbc");
    keys(&mut editor, "3");
    let repeated = editor.handle(Event::Key(Key::Char('.')));
    let [
        Effect::ReadClipboard {
            request,
            clipboard: Clipboard::Clipboard,
        },
    ] = repeated.as_slice()
    else {
        panic!("{repeated:?}")
    };
    editor.handle(Event::ClipboardRead {
        request: *request,
        result: Ok(Register {
            text: "Y".into(),
            kind: RegisterKind::Charwise,
        }),
    });
    assert_eq!(editor.buffer().text(), "aXXYYYbc");
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "aXXbc");
    let repeated = editor.handle(Event::Key(Key::Char('.')));
    let [Effect::ReadClipboard { request, .. }] = repeated.as_slice() else {
        panic!("{repeated:?}")
    };
    editor.handle(Event::ClipboardRead {
        request: *request,
        result: Ok(Register {
            text: "Z".into(),
            kind: RegisterKind::Charwise,
        }),
    });
    assert_eq!(editor.buffer().text(), "aXXZZZbc");
}

#[test]
fn rejected_line_yanks_preserve_the_original_column() {
    let mut editor = Editor::with_text("abcdef\nsecond".into());
    keys(&mut editor, "ll\"%yy");
    assert_eq!(editor.cursor(), (0, 2));
    assert_eq!(editor.buffer().text(), "abcdef\nsecond");
}

#[test]
fn empty_character_changes_replay_the_insert_tail_even_with_a_readonly_register() {
    let mut editor = Editor::with_text("()".into());
    keys(&mut editor, "\"%ci(ab\x7f\x7f\x1b.x\x1b");
    assert_eq!(editor.buffer().text(), ")");
    assert_eq!(editor.mode(), rv_engine::Mode::Normal);
}
