use rv_engine::{Editor, Event, Key, QueuedKey};
fn input(e: &mut Editor, text: &str) {
    let keys = text
        .chars()
        .map(|c| {
            QueuedKey::typed(match c {
                '\x1b' => Key::Escape,
                '\x7f' => Key::Backspace,
                c => Key::Char(c),
            })
        })
        .collect();
    e.handle(Event::Input(keys));
}
#[test]
fn a_recorded_backspace_keeps_its_raw_bytes_when_put_in_the_buffer() {
    let mut e = Editor::with_text("abc".into());
    input(&mut e, "qaix\x7fY\x1bq\"ap");
    assert_eq!(
        e.buffer().snapshot().byte_text().to_bytes(),
        b"Yix\x80kbY\x1babc"
    );
    let (line, byte) = e.cursor();
    assert_eq!(
        e.buffer().native_byte_column(rv_core::Pos { line, byte }),
        Some(7)
    );
}
#[test]
fn put_yank_and_execute_recovers_recorded_key_codes() {
    let mut e = Editor::with_text("abc".into());
    input(&mut e, "qaix\x7fY\x1bq\"apyy@0\x1b");
    assert_eq!(
        e.buffer().snapshot().byte_text().to_bytes(),
        b"Yix\x80kbYYbc\n\x1babc"
    );
}
#[test]
fn putting_literal_unicode_does_not_convert_it_to_an_invalid_byte() {
    let mut e = Editor::with_text("abc".into());
    input(&mut e, "qai\u{80}kb\x1bq\"ap");
    assert_eq!(
        e.buffer().snapshot().byte_text().to_bytes(),
        "\u{80}kbi\u{80}kb\x1babc".as_bytes()
    );
}

#[test]
fn vertical_motion_uses_raw_byte_and_c1_display_widths() {
    use rv_core::ByteText;
    use rv_engine::{Register, RegisterKind, RegisterName};
    for (bytes, column) in [
        (vec![0x80], 5),
        (vec![0xfe], 5),
        (vec![0xff], 5),
        ("\u{80}".as_bytes().to_vec(), 5),
        ("þ".as_bytes().to_vec(), 2),
    ] {
        let mut editor = Editor::with_text("abc\n0123456789".into());
        editor.set_register(
            RegisterName::new('a').unwrap(),
            Register {
                text: ByteText::from_bytes(&bytes),
                kind: RegisterKind::Charwise,
            },
        );
        input(&mut editor, "\"aplj");
        assert_eq!(editor.cursor(), (1, column));
    }
}

#[test]
fn every_overlong_ascii_moves_deletes_and_yanks_as_one_character() {
    // Fixed Vim 8.2.3995: overlong-semantics / combining / search probes.
    for first in [0xc0, 0xc1] {
        for second in 0x80..=0xbf {
            let mut e = Editor::default();
            let rv_engine::Effect::LoadFile { request, .. } = e.open_file("bytes".into())[0] else {
                panic!()
            };
            e.handle(Event::FileLoaded {
                request,
                result: Ok(rv_core::Loaded {
                    readonly: false,
                    text: rv_core::ByteText::from_bytes(&[b'A', first, second, b'B']),
                    recovery: None,
                    meta: None,
                    options: Default::default(),
                    roundtrip_warning: false,
                }),
            });
            for c in "ll".chars() {
                e.handle(Event::Key(Key::Char(c)));
            }
            assert_eq!(e.cursor(), (0, 5));
            e.handle(Event::Key(Key::Char('h')));
            assert_eq!(e.cursor(), (0, 1));
            for c in "yl".chars() {
                e.handle(Event::Key(Key::Char(c)));
            }
            assert_eq!(
                e.register(rv_engine::RegisterName::new('"').unwrap())
                    .unwrap()
                    .text
                    .to_bytes(),
                [first, second]
            );
            e.handle(Event::Key(Key::Char('x')));
            assert_eq!(e.buffer().snapshot().byte_text().to_bytes(), b"AB");
            e.handle(Event::Key(Key::Char('u')));
            assert_eq!(
                e.buffer().snapshot().byte_text().to_bytes(),
                [b'A', first, second, b'B']
            );
            assert_eq!(e.cursor(), (0, 1));
            e.handle(Event::Key(Key::Char('\x12')));
            assert_eq!(e.buffer().snapshot().byte_text().to_bytes(), b"AB");
        }
    }
}

#[test]
fn word_motion_classifies_the_decoded_overlong_letter() {
    let mut e = Editor::with_text("xy Z".into());
    e.set_register(
        rv_engine::RegisterName::new('a').unwrap(),
        rv_engine::Register {
            text: rv_core::ByteText::from_bytes(b"\xc1\xa1"),
            kind: rv_engine::RegisterKind::Charwise,
        },
    );
    input(&mut e, "\"ap0w");
    assert_eq!(e.cursor(), (0, 7));
    input(&mut e, "b");
    assert_eq!(e.cursor(), (0, 0));
}

#[test]
fn overlong_vertical_motion_uses_native_width_and_wrap_padding() {
    // Fixed Vim 8.2.3995 terminal geometry, including the 20-column boundary.
    for (value, prefix, expected) in [
        (0, 1, 5),
        (1, 1, 3),
        (9, 1, 3),
        (32, 1, 2),
        (1, 17, 19),
        (1, 18, 20),
        (1, 19, 22),
        (0, 19, 23),
    ] {
        let mut e = Editor::with_text(format!(
            "{}B\n012345678901234567890123456789",
            "A".repeat(prefix)
        ));
        e.handle(Event::Resize { cols: 20, rows: 12 });
        e.set_register(
            rv_engine::RegisterName::new('a').unwrap(),
            rv_engine::Register {
                text: rv_core::ByteText::from_bytes(&[0xc0 | (value >> 6), 0x80 | (value & 63)]),
                kind: rv_engine::RegisterKind::Charwise,
            },
        );
        input(&mut e, "$h\"ap$hlj");
        assert_eq!(e.cursor(), (1, expected), "{value}/{prefix}");
    }
}
