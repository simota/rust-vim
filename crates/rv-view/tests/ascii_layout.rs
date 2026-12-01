use rv_core::ByteText;
use rv_engine::{Editor, Event, Key, Register, RegisterKind, RegisterName};
use rv_view::{Frame, Renderer, ensure_cursor_visible, render};

fn keys(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        editor.handle(Event::Key(match c {
            '\u{1b}' => Key::Escape,
            '\n' => Key::Enter,
            c => Key::Char(c),
        }));
    }
}

/// An editor whose last line ends with `tail`, put from a register so that a
/// raw byte stays raw. The text is far below the first screen.
fn editor(text: &str, tail: &[u8], cols: u16, rows: u16) -> Editor {
    let mut editor = Editor::with_text(format!("{text}\n{}end", "filler\n".repeat(40)));
    editor.handle(Event::Resize { cols, rows });
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: ByteText::from_bytes(tail),
            kind: RegisterKind::Charwise,
        },
    );
    keys(&mut editor, "G\"apgg");
    editor
}

fn frames(editor: &mut Editor) -> (Frame, Frame) {
    let mut renderer = Renderer::default();
    let mut indexed = Frame::new(0, 0);
    renderer.prepare(editor);
    renderer.render(editor, &mut indexed);
    ensure_cursor_visible(editor);
    let mut scanned = Frame::new(0, 0);
    render(editor, &mut scanned);
    (indexed, scanned)
}

fn text_rows(frame: &Frame) -> Vec<String> {
    let (cols, rows) = frame.dimensions();
    (0..rows.saturating_sub(1))
        .map(|row| {
            (0..cols)
                .map(|col| {
                    let cell = frame.cell(col, row).unwrap();
                    format!(
                        "{}{}{:?}{:?}",
                        cell.text, cell.width, cell.style, cell.native_codepoint
                    )
                })
                .collect()
        })
        .collect()
}

/// Printable ASCII takes a shortcut in layout only while the buffer has no
/// raw bytes. A raw byte elsewhere in the buffer forces the general path, so
/// both must draw the visible text identically.
#[test]
fn printable_ascii_draws_the_same_with_and_without_raw_bytes_in_the_buffer() {
    for text in [
        "ab ~cd  efg~~ hij".repeat(3),
        "ab ~\tc日d\u{301}e\u{1}f\u{200b}g\u{7f}é ~".repeat(4),
        "x y~".repeat(400),
        "abc\tdef 日 ".repeat(150),
    ] {
        for cols in [1, 2, 3, 7, 17, 80] {
            for motion in ["", "$", "5l", "40l", "$i", "A", "v8l", "V", "w3li"] {
                let mut plain = editor(&text, b"Z", cols, 8);
                let mut raw = editor(&text, &[0xfe], cols, 8);
                keys(&mut plain, motion);
                keys(&mut raw, motion);
                let (plain_indexed, plain_scanned) = frames(&mut plain);
                let (raw_indexed, raw_scanned) = frames(&mut raw);
                let context = format!("{text:?} cols={cols} motion={motion:?}");
                assert_eq!(
                    text_rows(&plain_indexed),
                    text_rows(&raw_indexed),
                    "{context}"
                );
                assert_eq!(
                    text_rows(&plain_scanned),
                    text_rows(&raw_scanned),
                    "{context}"
                );
                assert_eq!(
                    text_rows(&plain_indexed),
                    text_rows(&plain_scanned),
                    "{context}"
                );
                assert_eq!(plain_indexed.cursor(), raw_indexed.cursor(), "{context}");
                assert_eq!(plain_scanned.cursor(), raw_scanned.cursor(), "{context}");
            }
        }
    }
}
