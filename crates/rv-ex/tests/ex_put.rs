use rv_core::Pos;
use rv_engine::{Editor, Effect, Event, Key, OptionValue, Register, RegisterKind, RegisterName};
use std::rc::Rc;

fn editor(text: &str) -> Editor {
    Editor::with_text(text.into()).with_ex_handler(Rc::new(rv_ex::Executor))
}

fn register(editor: &mut Editor, name: char, text: &str, kind: RegisterKind) {
    assert!(editor.set_register(
        RegisterName::new(name).unwrap(),
        Register {
            text: text.into(),
            kind,
        },
    ));
}

#[test]
fn put_uses_last_address_and_places_cursor_on_last_inserted_line() {
    for (command, expected, start) in [
        ("1,2pu a", "A\n  B\nXY\n ZZ\nC", 2),
        ("2put! a", "A\nXY\n ZZ\n  B\nC", 1),
        ("0put a", "XY\n ZZ\nA\n  B\nC", 0),
        ("0put! a", "XY\n ZZ\nA\n  B\nC", 0),
        ("$put a", "A\n  B\nC\nXY\n ZZ", 3),
    ] {
        for (kind, text) in [
            (RegisterKind::Charwise, "XY\n ZZ"),
            (RegisterKind::Linewise, "XY\n ZZ\n"),
            (RegisterKind::Blockwise { width: 4 }, "XY\n ZZ"),
        ] {
            let mut e = editor("A\n  B\nC");
            register(&mut e, 'a', text, kind);
            e.execute_ex(command);
            assert_eq!(e.buffer().text(), expected, "{command} {kind:?}");
            assert_eq!(e.cursor(), (start + 1, 1), "{command}");
            assert_eq!(
                e.mark('['),
                Some(Pos {
                    line: start,
                    byte: 0
                })
            );
            assert_eq!(
                e.mark(']'),
                Some(Pos {
                    line: start + 1,
                    byte: 2
                })
            );
            e.handle(Event::Key(Key::Char('u')));
            assert_eq!(e.buffer().text(), "A\n  B\nC", "{command}");
        }
    }
}

#[test]
fn put_keeps_the_existing_empty_line_and_inserts_empty_register_lines() {
    for (original, command, expected, cursor) in [
        ("", "put a", "\nX\nZ", (2, 0)),
        ("", "0put a", "X\nZ\n", (1, 0)),
        ("", "put _", "\n", (1, 0)),
        ("A\nB", "1put b", "A\nX\n\nB", (2, 0)),
        ("A\nB", "1put c", "A\n\nB", (1, 0)),
        ("A\nB", "1put d", "A\nX\n  \nB", (2, 1)),
    ] {
        let mut e = editor(original);
        register(&mut e, 'a', "X\nZ\n", RegisterKind::Linewise);
        register(&mut e, 'b', "X\n", RegisterKind::Charwise);
        register(&mut e, 'c', "", RegisterKind::Charwise);
        register(&mut e, 'd', "X\n  ", RegisterKind::Charwise);
        e.execute_ex(command);
        assert_eq!(e.buffer().text(), expected, "{command}");
        assert_eq!(e.cursor(), cursor, "{command}");
        assert!(e.is_modified(), "{command}");
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), original, "{command}");
    }
}

#[test]
fn put_distinguishes_numbered_registers_and_explicit_unnamed_from_comments() {
    let mut e = editor("A\nB\nC");
    register(&mut e, '"', "captured\n", RegisterKind::Linewise);
    assert_eq!(rv_ex::parse_line("2put \" | 1y a").unwrap().len(), 2);
    e.execute_ex("2put \" | 1y a");
    assert_eq!(e.buffer().text(), "A\nB\ncaptured\nC");
    e.execute_ex("0put a \" comment");
    assert_eq!(e.buffer().text(), "A\nA\nB\ncaptured\nC");
    register(&mut e, '2', "numbered", RegisterKind::Charwise);
    e.execute_ex("$put 2");
    assert!(e.buffer().text().ends_with("C\nnumbered"));
}

#[test]
fn put_errors_stop_the_tail_until_suppressed() {
    let mut e = editor("A\n  B\nC");
    e.execute_ex("2put z | delete");
    assert_eq!(e.buffer().text(), "A\n  B\nC");
    assert_eq!(e.cursor(), (1, 0));
    assert_eq!(e.message(), Some("E353: Nothing in register z"));
    e.execute_ex("silent! 2put z | delete");
    assert_eq!(e.buffer().text(), "A\nC");
    e.execute_ex("99put z | delete");
    assert_eq!(e.buffer().text(), "A\nC");
    assert!(e.message().unwrap().contains("E16:"));
}

#[test]
fn readonly_put_finishes_the_edit_and_runs_the_tail_only_without_interrupt() {
    for interrupted in [false, true] {
        let mut e = editor("A\nB\nC");
        e.set_option("ro", OptionValue::Bool(true)).unwrap();
        register(&mut e, 'a', "x\ny", RegisterKind::Charwise);
        let effects = e.execute_ex("2put a | 1delete");
        let [Effect::WarnReadonly { request }] = effects.as_slice() else {
            panic!("expected readonly warning, got {effects:?}");
        };
        assert_eq!(e.buffer().text(), "A\nB\nC");
        e.handle(Event::ReadonlyWarningDone {
            request: *request,
            interrupted,
        });
        assert_eq!(
            e.buffer().text(),
            if interrupted {
                "A\nB\nx\ny\nC"
            } else {
                "B\nx\ny\nC"
            }
        );
    }
}

#[test]
fn last_insert_replays_at_the_cursor_left_by_the_ex_tail() {
    let mut e = editor("first\nsecond\nthird");
    for key in [
        Key::Char('i'),
        Key::Char('X'),
        Key::Char('Y'),
        Key::Char('Z'),
        Key::Escape,
    ] {
        e.handle(Event::Key(key));
    }
    for key in ":2put . | 1p".chars() {
        e.handle(Event::Key(Key::Char(key)));
    }
    e.handle(Event::Key(Key::Enter));
    assert_eq!(e.buffer().text(), "XXYZYZfirst\nsecond\nthird");
    assert_eq!(e.cursor(), (0, 3));
}

#[test]
fn indented_put_rebases_register_lines_at_the_address_and_can_undo() {
    let original = " a\n  b\ntail";
    for (cmd, expected, cursor) in [
        ("2ip a", " a\n  b\n  α\n    β\n\nγ\ntail", (5, 0)),
        ("0iput a", " α\n   β\n\nγ\n a\n  b\ntail", (3, 0)),
        ("1,2iput! a", " a\n  α\n    β\n\nγ\n  b\ntail", (4, 0)),
    ] {
        let mut e = editor(original);
        e.execute_ex("set expandtab tabstop=4");
        register(
            &mut e,
            'a',
            "    α\n      β\n\n  γ\n",
            RegisterKind::Linewise,
        );
        e.execute_ex(cmd);
        assert_eq!(e.buffer().text(), expected, "{cmd}");
        assert_eq!(e.cursor(), cursor, "{cmd}");
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), original, "{cmd}");
    }
}

#[test]
fn advancing_put_leaves_the_cursor_after_inserted_text() {
    for (cmd, original, col, text, kind, expected, cursor) in [
        ("gp", "abc", 0, "X", RegisterKind::Charwise, "aXbc", (0, 2)),
        (
            "gP",
            "abc",
            1,
            "界",
            RegisterKind::Charwise,
            "a界bc",
            (0, 4),
        ),
        (
            "2gp",
            "abc",
            0,
            "X\n Y",
            RegisterKind::Charwise,
            "aX\n YX\n Ybc",
            (2, 2),
        ),
        (
            "gP",
            "abc",
            1,
            "\n",
            RegisterKind::Charwise,
            "a\nbc",
            (1, 0),
        ),
        (
            "gp",
            "abc\n  next",
            0,
            " X\n  Y\n",
            RegisterKind::Linewise,
            "abc\n X\n  Y\n  next",
            (3, 0),
        ),
        (
            "gp",
            "abc",
            0,
            " X\n  Y\n",
            RegisterKind::Linewise,
            "abc\n X\n  Y",
            (2, 0),
        ),
        (
            "gp",
            "abc\ndef",
            0,
            "X\nY",
            RegisterKind::Blockwise { width: 2 },
            "aX bc\ndY ef",
            (1, 3),
        ),
    ] {
        let mut e = editor(original);
        e.set_cursor(Pos { line: 0, byte: col });
        register(&mut e, '"', text, kind);
        for c in cmd.chars() {
            e.handle(Event::Key(Key::Char(c)));
        }
        assert_eq!(e.buffer().text(), expected, "{cmd} {kind:?}");
        assert_eq!(e.cursor(), cursor, "{cmd} {kind:?}");
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), original, "{cmd} {kind:?}");
    }
}

#[test]
fn indented_put_preserves_blank_lines_and_reuses_the_register() {
    let mut e = editor("\tdst\ntail");
    e.execute_ex("set noexpandtab tabstop=4");
    let name = RegisterName::new('a').unwrap();
    let original = rv_core::ByteText::from_bytes(b"\n  \xff\n    y");
    e.set_register(
        name,
        Register {
            text: original.clone(),
            kind: RegisterKind::Charwise,
        },
    );
    e.execute_ex("1iput a");
    assert_eq!(
        e.buffer().snapshot().byte_text().to_bytes(),
        b"\tdst\n\n\t\xff\n\t  y\ntail"
    );
    assert_eq!(e.register(name).unwrap().text, original);
}

#[test]
fn indented_put_keeps_the_mode_after_a_readonly_warning() {
    let mut e = editor("head\n  dest\ntail");
    e.execute_ex("set readonly expandtab");
    register(&mut e, 'a', "x\n  y\n", RegisterKind::Linewise);
    let effects = e.execute_ex("2iput a | 1delete");
    let [Effect::WarnReadonly { request }] = effects.as_slice() else {
        panic!("expected readonly warning, got {effects:?}");
    };
    assert_eq!(e.buffer().text(), "head\n  dest\ntail");
    e.handle(Event::ReadonlyWarningDone {
        request: *request,
        interrupted: false,
    });
    assert_eq!(e.buffer().text(), "  dest\n  x\n    y\ntail");
}

#[test]
fn advancing_put_preserves_dot_repeat_and_visual_replacement() {
    let mut e = editor("abc\ndef");
    register(&mut e, 'a', "X", RegisterKind::Charwise);
    for c in "\"agp.".chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
    assert_eq!(e.buffer().text(), "aXbXc\ndef");
    assert_eq!(e.cursor(), (0, 4));
    for c in "j0vl\"agP".chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
    assert_eq!(e.buffer().text(), "aXbXc\nXf");
    assert_eq!(e.cursor(), (1, 1));
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.buffer().text(), "aXbXc\ndef");
}

#[test]
fn paste_variants_respect_unmodifiable_and_missing_register_errors() {
    let mut e = editor("one\n  two");
    e.execute_ex("2iput z | delete");
    assert_eq!(e.message(), Some("E353: Nothing in register z"));
    assert_eq!(e.buffer().text(), "one\n  two");
    register(&mut e, '"', "X", RegisterKind::Charwise);
    e.execute_ex("set nomodifiable");
    for c in "gp".chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
    assert!(e.message().is_some_and(|message| message.contains("E21:")));
    e.execute_ex("2iput");
    assert!(e.message().is_some_and(|message| message.contains("E21:")));
    assert_eq!(e.buffer().text(), "one\n  two");
}
