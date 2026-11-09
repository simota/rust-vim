use rv_core::{ByteText, FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key};
use std::{path::PathBuf, rc::Rc};

fn editor(bytes: &[u8]) -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let Effect::LoadFile { request, .. } = editor.open_file(PathBuf::from("source"))[0] else {
        panic!()
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            text: ByteText::from_bytes(bytes),
            options: FileOptions::default(),
            recovery: None,
            roundtrip_warning: false,
            meta: Some(FileMeta {
                modified: None,
                len: bytes.len() as u64 + 1,
            }),
        }),
    });
    editor
}

#[test]
fn every_overlong_capture_is_canonicalized_only_in_replacement_output() {
    for value in 0u8..=127 {
        let bytes = [b'A', 0xc0 | (value >> 6), 0x80 | (value & 63), b'B'];
        let mut e = editor(&bytes);
        e.execute_ex(r"%s/./[&]/g");
        let expected = match value {
            0 => [b"[A]".as_slice(), &bytes[1..]].concat(),
            10 => b"[A][\0][B]".to_vec(),
            13 => b"[A][\n][B]".to_vec(),
            92 => b"[A][][B]".to_vec(),
            _ => [b"[A][".as_slice(), &[value], b"][B]"].concat(),
        };
        assert_eq!(
            e.buffer().snapshot().byte_text().to_bytes(),
            expected,
            "value={value}: {:?}",
            e.message()
        );
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().snapshot().byte_text().to_bytes(), bytes);
        e.handle(Event::Key(Key::Char('\x12')));
        assert_eq!(e.buffer().snapshot().byte_text().to_bytes(), expected);
    }
}

#[test]
fn overlong_backslash_consumes_case_control_and_quotes_the_next_output_unit() {
    for (source, command, expected) in [
        (b"\xc1\x9c".as_slice(), r"s/\(.\)/\u\1a/", b"a".as_slice()),
        (b"\xc1\x9c", r"s/\(.\)/\u\1\r/", b"\r"),
        (b"\xc1\x9c", r"s/\(.\)/[\1]/", b"[]"),
        (b"\xc1\xbc", r"s/\(.\)/\u\1a/", b"|a"),
        (b"\xc1\xbc", r"s/\(.\)/\u\1\r/", b"|\n"),
        (b"\xc1\xbc", r"s/\(.\)/[\1]/", b"[|]"),
    ] {
        let mut e = editor(source);
        e.execute_ex(command);
        assert_eq!(
            e.buffer().snapshot().byte_text().to_bytes(),
            expected,
            "{command}"
        );
    }
}
