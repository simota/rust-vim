use rv_core::{ByteText, Loaded, Pos};
use rv_engine::{Editor, Effect, Event, Key, RegisterName};

fn editor(bytes: &[u8]) -> Editor {
    let mut editor = Editor::default();
    let Effect::LoadFile { request, .. } = editor.open_file("bytes".into())[0] else {
        panic!("load");
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            text: ByteText::from_bytes(bytes),
            options: Default::default(),
            recovery: None,
            roundtrip_warning: false,
            meta: None,
        }),
    });
    editor
}

fn keys(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        editor.handle(Event::Key(if c == '\x1b' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
}

fn column(editor: &Editor) -> usize {
    let (line, byte) = editor.cursor();
    editor
        .buffer()
        .native_byte_column(Pos { line, byte })
        .unwrap()
}

#[test]
fn backward_cursor_can_delete_one_continuation_byte_and_undo() {
    let initial = b"A\x80\xcc\x81B";
    let mut editor = editor(initial);
    keys(&mut editor, "$h");
    assert_eq!(column(&editor), 3);
    keys(&mut editor, "x");
    assert_eq!(
        editor.buffer().snapshot().byte_text().to_bytes(),
        b"A\x80\xccB"
    );
    assert_eq!(column(&editor), 3);
    assert_eq!(
        editor
            .register(RegisterName::new('"').unwrap())
            .unwrap()
            .text
            .to_bytes(),
        [0x81]
    );
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), initial);
    assert_eq!(column(&editor), 3);
    keys(&mut editor, "\x12");
    assert_eq!(
        editor.buffer().snapshot().byte_text().to_bytes(),
        b"A\x80\xccB"
    );
    assert_eq!(column(&editor), 3);
}

#[test]
fn backward_word_scan_uses_directional_byte_steps() {
    for (value, expected) in [(0xc0, 1), (0xdf, 1), (0xf5, 4), (0xfd, 4)] {
        let mut editor = editor(&[b'A', value, 0xcc, 0x81, b'B']);
        keys(&mut editor, "wb");
        assert_eq!(column(&editor), expected, "{value:02x}");
    }
}

#[test]
fn operator_advance_precedes_normal_cursor_correction() {
    let mut editor = editor(b"A\xc0\xcc\x81B");
    keys(&mut editor, "ll");
    assert_eq!(column(&editor), 1);
    keys(&mut editor, "yl");
    assert_eq!(
        editor
            .register(RegisterName::new('"').unwrap())
            .unwrap()
            .text
            .to_bytes(),
        [0xc0]
    );
}

#[test]
fn partial_cursor_supports_put_replace_visual_and_marks() {
    for (command, expected, column_after) in [
        ("$hylP", b"A\x80\xcc\x81\x81B".as_slice(), 3),
        ("$hrQ", b"A\x80\xccQB".as_slice(), 3),
        ("$hi\x1b", b"A\x80\xcc\x81B".as_slice(), 2),
        ("$hma", b"A\x80\xcc\x81B".as_slice(), 3),
        ("$hma0`a", b"A\x80\xcc\x81B".as_slice(), 3),
        ("$hvx", b"A\x80\xccB".as_slice(), 3),
        ("$hvy", b"A\x80\xcc\x81B".as_slice(), 3),
        ("lclQ\x1b", b"AQ\xcc\x81B".as_slice(), 1),
    ] {
        let mut editor = editor(b"A\x80\xcc\x81B");
        keys(&mut editor, command);
        assert_eq!(
            editor.buffer().snapshot().byte_text().to_bytes(),
            expected,
            "{command:?}"
        );
        assert_eq!(column(&editor), column_after, "{command:?}");
    }
}

#[test]
fn append_before_a_mark_retains_the_insert_cursor_until_escape() {
    let mut editor = editor(b"A\xe0\xcc\x81B");
    keys(&mut editor, "$haQ\x1b");
    assert_eq!(
        editor.buffer().snapshot().byte_text().to_bytes(),
        b"A\xe0Q\xcc\x81B"
    );
    assert_eq!(column(&editor), 2);
}

#[test]
fn redo_checks_context_before_composing_head_correction() {
    let mut editor = editor(b"A\xe0\xcc\x81B");
    keys(&mut editor, "$hxu\x12");
    assert_eq!(
        editor.buffer().snapshot().byte_text().to_bytes(),
        b"A\xcc\x81B"
    );
    assert_eq!(column(&editor), 0);
    assert_eq!(editor.mark('\''), Some(Pos { line: 0, byte: 0 }));
}
