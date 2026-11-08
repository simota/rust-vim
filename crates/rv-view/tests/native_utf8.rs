use rv_core::ByteText;
use rv_engine::{Editor, Event, Key, Register, RegisterKind, RegisterName};
use rv_view::{Frame, Renderer};

#[test]
fn native_utf8_values_drive_cells_and_cursor_without_normalizing_the_register() {
    for (bytes, glyph, column, native) in [
        (b"\xe0\x80\x80".as_slice(), "<00>", 5, None),
        (b"\xe0\x81\x81", "A", 2, None),
        (b"\xe0\x82\x80", "<80>", 5, None),
        (b"\xed\xa0\x80", "<d800>", 7, None),
        (b"\xef\xbf\xbf", "<ffff>", 7, None),
        (b"\xf4\x90\x80\x80", "\u{fffd}", 2, Some(0x110000)),
        (b"\xf8\x88\x80\x80\x80", "\u{fffd}", 2, Some(0x200000)),
        (b"\xfc\x84\x80\x80\x80\x80", "\u{fffd}", 2, Some(0x4000000)),
    ] {
        let mut editor = Editor::with_text("AB".into());
        editor.handle(Event::Resize { cols: 20, rows: 4 });
        editor.set_register(
            RegisterName::new('a').unwrap(),
            Register {
                text: ByteText::from_bytes(bytes),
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
        let text = (0..20)
            .map(|col| frame.cell(col, 0).unwrap().text.as_str())
            .collect::<String>();
        assert_eq!(text.trim_end(), format!("A{glyph}B"), "{bytes:?}");
        assert_eq!(frame.cursor(), Some((column, 0)), "{bytes:?}");
        assert_eq!(frame.cell(1, 0).unwrap().native_codepoint, native);
        assert_eq!(
            editor
                .register(RegisterName::new('a').unwrap())
                .unwrap()
                .text
                .to_bytes(),
            bytes
        );
    }
}
