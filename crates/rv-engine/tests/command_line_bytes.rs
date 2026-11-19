use rv_core::ByteText;
use rv_engine::{
    CommandLineCompletion, Editor, Effect, Event, ExHandler, Key, Register, RegisterKind,
    RegisterName,
};
use std::{cell::RefCell, rc::Rc};
struct Handler(Rc<RefCell<Vec<ByteText>>>);
impl ExHandler for Handler {
    fn execute(&self, _: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        panic!("byte entry must be used")
    }
    fn execute_text(&self, _: &mut Editor, command: &ByteText) -> Result<Vec<Effect>, String> {
        self.0.borrow_mut().push(command.clone());
        Ok(Vec::new())
    }
    fn complete_command_line(&self, _: &Editor, _: &str) -> CommandLineCompletion {
        CommandLineCompletion::Matches {
            start: 0,
            matches: vec![ByteText::from_bytes(b"x\xffY"), "xÿY".into()],
        }
    }
}
fn input(e: &mut Editor, text: &str) {
    for c in text.chars() {
        e.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
    }
}
fn editor() -> (Editor, Rc<RefCell<Vec<ByteText>>>) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    (
        Editor::default().with_ex_handler(Rc::new(Handler(seen.clone()))),
        seen,
    )
}
#[test]
fn completion_cycle_distinguishes_raw_bytes_from_identical_proxy_characters() {
    let (mut e, _) = editor();
    input(&mut e, ":raw\t");
    assert_eq!(e.command_line_text().unwrap().to_bytes(), b"x\xffY");
    assert_eq!(e.command_line_cursor_column(), 7);
    input(&mut e, "\t");
    assert_eq!(e.command_line_text().unwrap().to_bytes(), "xÿY".as_bytes());
    input(&mut e, "\t");
    assert_eq!(e.command_line(), Some("raw"));
}
#[test]
fn editing_a_completed_raw_value_shifts_its_provenance_and_removes_only_the_selected_character() {
    let (mut e, _) = editor();
    input(&mut e, ":raw\t");
    e.handle(Event::Key(Key::Left));
    input(&mut e, "日");
    assert_eq!(
        e.command_line_text().unwrap().to_bytes(),
        [b"x\xff".as_slice(), "日Y".as_bytes()].concat()
    );
    e.handle(Event::Key(Key::Backspace));
    e.handle(Event::Key(Key::Backspace));
    assert_eq!(e.command_line_text().unwrap().to_bytes(), b"xY");
}
#[test]
fn cancelled_history_entries_keep_raw_and_literal_unicode_commands_distinct() {
    let (mut e, _) = editor();
    input(&mut e, ":raw\t\x1b:raw\t\t\x1b:");
    e.handle(Event::Key(Key::Up));
    assert_eq!(e.command_line_text().unwrap().to_bytes(), "xÿY".as_bytes());
    e.handle(Event::Key(Key::Up));
    assert_eq!(e.command_line_text().unwrap().to_bytes(), b"x\xffY");
}
#[test]
fn handler_and_colon_register_receive_the_original_bytes() {
    let (mut e, seen) = editor();
    input(&mut e, ":raw\t\r");
    assert_eq!(seen.borrow().as_slice(), [ByteText::from_bytes(b"x\xffY")]);
    assert_eq!(
        e.register(RegisterName::new(':').unwrap())
            .unwrap()
            .text
            .to_bytes(),
        b"x\xffY"
    );
}
#[test]
fn register_paste_normalizes_invalid_bytes_as_native_characters() {
    let (mut e, _) = editor();
    e.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: ByteText::from_bytes(b"\xff\xc0\xaf"),
            kind: RegisterKind::Charwise,
        },
    );
    input(&mut e, ":\x12a");
    assert_eq!(e.command_line_text().unwrap().to_bytes(), "ÿ/".as_bytes());
    assert!(!e.command_line_text().unwrap().has_raw_bytes());
}

#[test]
fn ordinary_register_paste_replays_command_line_keys_and_respects_quotes() {
    for (bytes, edited) in [
        (b"X\x08Y".as_slice(), b"file pre YZ".as_slice()),
        (b"X\x7fY", b"file pre X\x7fYZ"),
        (b"X\x02Y", b"Yfile pre XZ"),
        (b"X\x05Y", b"file pre XZY"),
        (b"X\x15Y", b"YZ"),
        (b"X\x17Y", b"file pre YZ"),
        (b"X\x16\x08Y", b"file pre X\x08YZ"),
        (b"X\x16120Y", b"file pre XxYZ"),
        (b"X\x1bY", b"file pre X\x1bYZ"),
        (b"X\x03Y", b"file pre X\x03YZ"),
        (b"X\rY", b"file pre X\rYZ"),
        (b"X\tY", b"file pre X\tYZ"),
        (b"XYZ", b"file pre XYZZ"),
        (b"X\x12bY", b"file pre XBBYZ"),
    ] {
        for (keys, expected) in [
            ("\x12a", edited.to_vec()),
            ("\x12\x12a", [b"file pre ".as_slice(), bytes, b"Z"].concat()),
        ] {
            let (mut e, _) = editor();
            for (name, text) in [('a', bytes), ('b', b"BB")] {
                e.set_register(
                    RegisterName::new(name).unwrap(),
                    Register {
                        text: ByteText::from_bytes(text),
                        kind: RegisterKind::Charwise,
                    },
                );
            }
            input(&mut e, ":file pre Z");
            e.handle(Event::Key(Key::Left));
            input(&mut e, keys);
            assert_eq!(
                e.command_line_text().unwrap().to_bytes(),
                expected,
                "{bytes:?} {keys:?}"
            );
        }
    }
}

#[test]
fn backspace_closes_empty_ex_without_executing_or_recording_it() {
    for keys in [":\x08", ":\x7f", ":x\x08\x08", ":\x12a"] {
        let (mut e, seen) = editor();
        let name = RegisterName::new('a').unwrap();
        e.set_register(
            name,
            Register {
                text: ByteText::from_bytes(b"\x08"),
                kind: RegisterKind::Charwise,
            },
        );
        input(&mut e, ":previous\r");
        input(&mut e, keys);
        assert!(e.command_line_text().is_none(), "{keys:?}");
        assert_eq!(seen.borrow().as_slice(), [ByteText::from("previous")]);
        assert_eq!(
            e.register(RegisterName::new(':').unwrap())
                .unwrap()
                .text
                .to_bytes(),
            b"previous"
        );
    }
}

#[test]
fn literal_register_paste_keeps_original_bytes_and_line_separators() {
    for prefix in ["\x12\x12", "\x12\x0f"] {
        for (kind, bytes, expected) in [
            (
                RegisterKind::Charwise,
                b"raw\xff".as_slice(),
                b"raw\xff".as_slice(),
            ),
            (RegisterKind::Linewise, b"one\xff\n\n", b"one\xff\r\r"),
            (
                RegisterKind::Blockwise { width: 3 },
                b"one\n\xff",
                b"one\r\xff",
            ),
        ] {
            let (mut e, seen) = editor();
            e.set_register(
                RegisterName::new('a').unwrap(),
                Register {
                    text: ByteText::from_bytes(bytes),
                    kind,
                },
            );
            input(&mut e, ":xZ");
            e.handle(Event::Key(Key::Left));
            input(&mut e, prefix);
            input(&mut e, "a");
            let expected = [b"x".as_slice(), expected, b"Z"].concat();
            assert_eq!(e.command_line_text().unwrap().to_bytes(), expected);
            input(&mut e, "\r");
            assert_eq!(seen.borrow().last().unwrap().to_bytes(), expected);
        }
    }
}
#[test]
fn backspace_removes_a_complete_raw_utf8_alias_but_keeps_an_invalid_byte_before_a_composing_mark() {
    struct Candidate(ByteText);
    impl ExHandler for Candidate {
        fn execute(&self, _: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
            unreachable!()
        }
        fn complete_command_line(&self, _: &Editor, _: &str) -> CommandLineCompletion {
            CommandLineCompletion::Matches {
                start: 0,
                matches: vec![self.0.clone()],
            }
        }
    }
    for (bytes, expected) in [
        (b"x\xc0\xaf".as_slice(), b"x".as_slice()),
        (b"x\xff\xcc\x81", b"x\xff"),
    ] {
        let mut e =
            Editor::default().with_ex_handler(Rc::new(Candidate(ByteText::from_bytes(bytes))));
        input(&mut e, ":raw\t");
        e.handle(Event::Key(Key::Backspace));
        assert_eq!(e.command_line_text().unwrap().to_bytes(), expected);
    }
}

#[test]
fn register_paste_keeps_nonscalar_native_units_in_append_and_middle_positions() {
    for unit in [b"\xed\xa0\x80".as_slice(), b"\xf8\x88\x80\x80\x80"] {
        for middle in [false, true] {
            let (mut e, seen) = editor();
            e.set_register(
                RegisterName::new('a').unwrap(),
                Register {
                    text: ByteText::from_bytes(&[b"A".as_slice(), unit, b"\xff\n\n"].concat()),
                    kind: RegisterKind::Charwise,
                },
            );
            input(&mut e, ":echo ");
            if middle {
                input(&mut e, "Z");
                e.handle(Event::Key(Key::Left));
            }
            input(&mut e, "\x12a");
            let expected = [
                b"echo A".as_slice(),
                unit,
                "ÿ".as_bytes(),
                b"\r\r",
                if middle { b"Z" } else { b"" },
            ]
            .concat();
            assert_eq!(e.command_line_text().unwrap().to_bytes(), expected);
            input(&mut e, "\r");
            assert_eq!(seen.borrow().last().unwrap().to_bytes(), expected);
        }
    }
}
