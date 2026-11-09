use rv_core::ByteText;
use rv_engine::{Editor, Event, Key, SubstituteOptions};

fn keys(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
}
fn with_bytes(bytes: &[u8]) -> Editor {
    let mut editor = Editor::default();
    let effects = editor.open_file("bytes".into());
    let rv_engine::Effect::LoadFile { request, .. } = effects[0] else {
        panic!("load");
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: ByteText::from_bytes(bytes),
            options: Default::default(),
            recovery: None,
            roundtrip_warning: false,
            meta: None,
        }),
    });
    assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), bytes);
    editor
}

#[test]
fn raw_single_byte_captures_are_reencoded_even_without_case_controls() {
    for byte in 128u8..=255 {
        let initial = [b'A', byte, b'B'];
        let mut editor = with_bytes(&initial);
        editor
            .substitute(
                0..1,
                Some("."),
                Some("[&]"),
                SubstituteOptions {
                    global: true,
                    ..Default::default()
                },
            )
            .unwrap();
        let expected = format!("[A][{}][B]", char::from(byte));
        assert_eq!(
            editor.buffer().snapshot().byte_text().to_bytes(),
            expected.as_bytes(),
            "{byte:x}"
        );
        keys(&mut editor, "u");
        assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), initial);
    }
}

#[test]
fn visual_lowercase_rewrites_only_the_leading_byte_of_overlong_ascii() {
    for unit in [
        b"\xe0\x81\x81".as_slice(),
        b"\xf0\x80\x81\x81",
        b"\xf8\x80\x80\x81\x81",
        b"\xfc\x80\x80\x80\x81\x81",
    ] {
        let mut initial = b"A".to_vec();
        initial.extend_from_slice(unit);
        initial.push(b'B');
        let mut editor = with_bytes(&initial);
        keys(&mut editor, "Vu");
        let mut expected = b"aa".to_vec();
        expected.extend_from_slice(&unit[1..]);
        expected.push(b'B');
        assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), expected);
        keys(&mut editor, "u");
        assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), initial);
    }
}
