use rv_core::{ByteText, NativeCodepoint};
use rv_engine::{Editor, Effect, Event, Key, Register, RegisterKind, RegisterName};

fn native(value: u32) -> Key {
    Key::from_native(NativeCodepoint::new(value).unwrap())
}

fn text(editor: &Editor) -> Vec<u8> {
    editor.buffer().snapshot().byte_text().to_bytes()
}

fn key(editor: &mut Editor, key: Key) {
    let mut effects = editor.handle(Event::Key(key));
    for _ in 0..100 {
        if !effects.contains(&Effect::ContinueInput) {
            return;
        }
        effects = editor.handle(Event::ContinueInput);
    }
    panic!("input did not finish");
}

#[test]
fn a_native_character_survives_macro_recording_and_text_replay() {
    for value in [0xff, 0xd800, 0x110000, 0x200000, 0x7fffffff] {
        let encoded = ByteText::from_native_codepoint(value).unwrap().to_bytes();
        let mut editor = Editor::with_text("one\nlast".into());
        for c in "qai".chars() {
            key(&mut editor, Key::Char(c));
        }
        key(&mut editor, native(value));
        key(&mut editor, Key::Escape);
        key(&mut editor, Key::Char('q'));
        let tape = [b"i", encoded.as_slice(), b"\x1b"].concat();
        assert_eq!(
            editor
                .register(RegisterName::new('a').unwrap())
                .unwrap()
                .text
                .to_bytes(),
            tape
        );
        let mut replay = Editor::with_text("one\nlast".into());
        assert!(replay.set_register(
            RegisterName::new('a').unwrap(),
            Register {
                text: ByteText::from_bytes(&tape),
                kind: RegisterKind::Charwise
            }
        ));
        key(&mut replay, Key::Char('@'));
        key(&mut replay, Key::Char('a'));
        assert_eq!(
            text(&replay),
            [encoded.as_slice(), b"one\nlast"].concat(),
            "{value:x}"
        );
    }
}

#[test]
fn native_insert_values_survive_undo_and_redo() {
    for value in [0xff, 0x2f, 0xd800, 0x110000, 0x200000, 0x7fffffff] {
        let mut editor = Editor::with_text("one\nlast".into());
        key(&mut editor, Key::Char('i'));
        key(&mut editor, native(value));
        key(&mut editor, Key::Escape);
        let mut expected = ByteText::from_native_codepoint(value).unwrap().to_bytes();
        expected.extend_from_slice(b"one\nlast");
        assert_eq!(text(&editor), expected, "{value:x}");
        key(&mut editor, Key::Char('u'));
        assert_eq!(text(&editor), b"one\nlast");
        key(&mut editor, Key::Char('\x12'));
        assert_eq!(text(&editor), expected, "redo {value:x}");
    }
}

#[test]
fn native_replacement_repeats_as_a_character_instead_of_lossy_text() {
    for value in [0xff, 0x2f, 0xd800, 0x110000, 0x200000, 0x7fffffff] {
        let mut editor = Editor::with_text("one\nlast".into());
        key(&mut editor, Key::Char('r'));
        key(&mut editor, native(value));
        for c in "j0.".chars() {
            key(&mut editor, Key::Char(c));
        }
        let encoded = ByteText::from_native_codepoint(value).unwrap().to_bytes();
        let expected = [encoded.as_slice(), b"ne\n", encoded.as_slice(), b"ast"].concat();
        assert_eq!(text(&editor), expected, "{value:x}");
        key(&mut editor, Key::Char('u'));
        assert_eq!(text(&editor), [encoded.as_slice(), b"ne\nlast"].concat());
    }
}
