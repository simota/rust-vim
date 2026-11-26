use rv_core::{ByteText, Loaded};
use rv_engine::{Editor, Effect, Event, Key, Register, RegisterKind, RegisterName};
use rv_view::{Frame, Renderer};
#[test]
fn raw_bytes_and_unicode_use_the_widths_observed_in_vim() {
    for (bytes, expected, column) in [
        (vec![0x80], "a<80>bc", 6),
        (vec![0xfe], "a<fe>bc", 6),
        (vec![0xff], "a<ff>bc", 6),
        ("\u{80}".as_bytes().to_vec(), "a<80>bc", 6),
        ("þ".as_bytes().to_vec(), "aþbc", 3),
    ] {
        let mut editor = Editor::with_text("abc".into());
        editor.handle(Event::Resize { cols: 20, rows: 3 });
        editor.set_register(
            RegisterName::new('a').unwrap(),
            Register {
                text: ByteText::from_bytes(&bytes),
                kind: RegisterKind::Charwise,
            },
        );
        for c in "\"ap$".chars() {
            editor.handle(Event::Key(Key::Char(c)));
        }
        let mut renderer = Renderer::default();
        let mut frame = Frame::new(20, 3);
        renderer.prepare(&mut editor);
        renderer.render(&editor, &mut frame);
        let row = (0..20)
            .map(|col| frame.cell(col, 0).unwrap().text.as_str())
            .collect::<String>();
        assert_eq!(row.trim_end(), expected);
        assert_eq!(frame.cursor(), Some((column, 0)));
    }
}
#[test]
fn the_line_index_accounts_for_raw_bytes_beyond_a_checkpoint() {
    let mut editor = Editor::with_text(format!("{}abc", "x".repeat(2048)));
    editor.handle(Event::Resize { cols: 80, rows: 10 });
    editor.set_cursor(rv_core::Pos {
        line: 0,
        byte: 2048,
    });
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: ByteText::from_bytes(&[0xfe]),
            kind: RegisterKind::Charwise,
        },
    );
    for c in "\"ap$".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 10);
    renderer.prepare(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(frame.cursor().unwrap().0, 54);
    assert!((0..10).any(|row| (0..80).any(|col| frame.cell(col, row).unwrap().text == "<fe>")));
}

#[test]
fn overlong_ascii_screen_and_cursor_use_the_distinct_native_widths() {
    // Fixed Vim 8.2.3995: /tmp/rust-vim-overlong-screen.json, all 128 pairs.
    for value in 0u8..=127 {
        let pair = [0xc0 | (value >> 6), 0x80 | (value & 0x3f)];
        let mut editor = Editor::with_text("AB".into());
        editor.handle(Event::Resize { cols: 20, rows: 4 });
        editor.set_register(
            RegisterName::new('a').unwrap(),
            Register {
                text: ByteText::from_bytes(&pair),
                kind: RegisterKind::Charwise,
            },
        );
        for c in "\"ap$".chars() {
            editor.handle(Event::Key(Key::Char(c)));
        }
        let mut renderer = Renderer::default();
        let mut frame = Frame::new(20, 4);
        renderer.prepare(&mut editor);
        renderer.render(&editor, &mut frame);
        let rendered = (0..20)
            .map(|col| frame.cell(col, 0).unwrap().text.as_str())
            .collect::<String>();
        let glyph = if value.is_ascii_control() {
            format!("<{value:02x}>")
        } else {
            char::from(value).to_string()
        };
        assert_eq!(rendered.trim_end(), format!("A{glyph}B"), "{value}");
        let column = match value {
            0 => 5,
            1..=31 | 127 => 3,
            _ => 2,
        };
        assert_eq!(frame.cursor(), Some((column, 0)), "{value}");
    }
}

#[test]
fn cursor_on_the_following_line_uses_the_native_height_of_an_overlong_wrap() {
    let mut bytes = vec![b'A'; 17];
    bytes.extend_from_slice(b"\xc0\x81B\n012345678901234567890123456789");
    let mut editor = Editor::default();
    editor.handle(Event::Resize { cols: 20, rows: 12 });
    let effects = editor.open_file("bytes".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            text: ByteText::from_bytes(&bytes),
            readonly: false,
            recovery: None,
            meta: None,
            options: Default::default(),
            roundtrip_warning: false,
        }),
    });
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(20, 12);
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    for c in "$hlj".chars() {
        editor.handle(Event::Key(Key::Char(c)));
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
    }
    assert_eq!(editor.cursor(), (1, 19));
    assert_eq!(frame.cell(0, 1).unwrap().text, ">");
    assert_eq!(frame.cell(0, 2).unwrap().text, "0");
    assert_eq!(frame.cursor(), Some((19, 1)));
}
