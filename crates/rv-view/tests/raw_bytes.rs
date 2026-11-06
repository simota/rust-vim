use rv_core::ByteText;
use rv_engine::{Editor, Event, Key, Register, RegisterKind, RegisterName};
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
