use rv_core::{ByteText, Loaded, Pos};
use rv_engine::{Editor, Effect, Event, Key, Register, RegisterKind, RegisterName};

fn check(register: &[u8], keys: &str, expected: &[u8], column: usize) {
    let mut editor = Editor::default();
    let Effect::LoadFile { request, .. } = editor.open_file("bytes".into())[0] else {
        panic!("load");
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            text: ByteText::from_bytes(b"A\x80\xcc\x81B"),
            options: Default::default(),
            recovery: None,
            meta: None,
            roundtrip_warning: false,
        }),
    });
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: ByteText::from_bytes(register),
            kind: RegisterKind::Charwise,
        },
    );
    for c in keys.chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), expected);
    let (line, byte) = editor.cursor();
    assert_eq!(
        editor.buffer().native_byte_column(Pos { line, byte }),
        Some(column)
    );
}

#[test]
fn put_before_a_partial_scalar_adjusts_an_overlong_nul_cursor() {
    check(b"\xc0\x80", "$h\"aP", b"A\x80\xcc\xc0\x80\x81B", 2);
}

#[test]
fn putting_a_mark_before_a_partial_scalar_retains_its_last_byte() {
    check(b"\xcc\x81", "$h\"aP", b"A\x80\xcc\xcc\x81\x81B", 4);
}

#[test]
fn putting_a_mark_after_a_partial_scalar_retains_its_last_byte() {
    check(b"\xcc\x81", "$h\"ap", b"A\x80\xcc\x81\xcc\x81B", 5);
}
