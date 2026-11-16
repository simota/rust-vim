use rv_core::{ByteText, FileOptions, Loaded, NativeCodepoint, Pos};
use rv_engine::{Editor, Effect, Event, Key, OptionValue, Register, RegisterKind, RegisterName};

const SOURCE: &[u8] = b"start\n\xc3\xbf\n\xed\xa0\x80\n\xf4\x90\x80\x80\n\xf8\x88\x80\x80\x80\n\xfd\xbf\xbf\xbf\xbf\xbf";
const CASES: &[(&[u8], usize)] = &[
    (b"\xff", 1),
    (b"\xc3\xbf", 1),
    (b"\xed\xa0\x80", 2),
    (b"\xf4\x90\x80\x80", 3),
    (b"\xf8\x88\x80\x80\x80", 4),
    (b"\xfd\xbf\xbf\xbf\xbf\xbf", 5),
];

fn editor(bytes: &[u8]) -> Editor {
    let mut editor = Editor::default();
    let effects = editor.open_file("input".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            text: ByteText::from_bytes(bytes),
            options: FileOptions::default(),
            meta: None,
            readonly: false,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    editor.set_cursor(Pos::default());
    editor
}
fn register(editor: &Editor) -> Vec<u8> {
    editor
        .register(RegisterName::new('/').unwrap())
        .unwrap()
        .text
        .to_bytes()
}
fn set_pattern(editor: &mut Editor, pattern: &[u8]) {
    assert!(editor.set_register(
        RegisterName::new('/').unwrap(),
        Register {
            text: ByteText::from_bytes(pattern),
            kind: RegisterKind::Charwise,
        }
    ));
}
fn key(editor: &mut Editor, key: Key) -> Vec<Effect> {
    let mut effects = editor.handle(Event::Key(key));
    for _ in 0..100 {
        if !effects.contains(&Effect::ContinueInput) {
            return effects;
        }
        effects = editor.handle(Event::ContinueInput);
    }
    panic!("input did not finish")
}
fn scan(effects: Vec<Effect>) -> rv_engine::SearchHighlightRequest {
    effects
        .into_iter()
        .find_map(|effect| match effect {
            Effect::SearchHighlights(request) => Some(request),
            _ => None,
        })
        .expect("search request")
}

#[test]
fn native_patterns_survive_register_search_and_line_address_lookup() {
    for &(pattern, line) in CASES {
        let mut editor = editor(SOURCE);
        set_pattern(&mut editor, pattern);
        key(&mut editor, Key::Char('n'));
        assert_eq!(editor.cursor(), (line, 0), "{pattern:?}");
        assert_eq!(register(&editor), pattern);
        assert_eq!(
            editor
                .search_address_text(&ByteText::from_bytes(pattern), true, 1)
                .unwrap(),
            line + 1
        );
        assert_eq!(register(&editor), pattern);
    }
}

#[test]
fn native_normal_search_input_keeps_the_decoded_pattern_and_repeats() {
    for (value, line) in [
        (0xff, 1),
        (0xd800, 2),
        (0x110000, 3),
        (0x200000, 4),
        (0x7fffffff, 5),
    ] {
        let mut editor = editor(SOURCE);
        key(&mut editor, Key::Char('/'));
        key(
            &mut editor,
            Key::from_native(NativeCodepoint::new(value).unwrap()),
        );
        key(&mut editor, Key::Enter);
        assert_eq!(editor.cursor(), (line, 0), "{value:x}");
        assert_eq!(
            register(&editor),
            ByteText::from_native_codepoint(value).unwrap().to_bytes()
        );
        key(&mut editor, Key::Char('n'));
        assert_eq!(editor.cursor(), (line, 0));
    }
}

#[test]
fn backward_normalization_retains_raw_tags_outside_and_inside_a_class() {
    let pattern = ByteText::from_bytes(b"\xff\\?[\xed\xa0\x80\\?]");
    let normalized = rv_engine::normalize_search_pattern_text(&pattern, false);
    assert_eq!(normalized.to_bytes(), b"\xff?[\xed\xa0\x80\\?]");
    assert!(normalized.has_raw_bytes());
    assert_eq!(
        rv_engine::normalize_search_pattern_text(&pattern, true),
        pattern
    );
}

#[test]
fn native_pattern_highlights_and_empty_preview_keep_the_previous_byte_pattern() {
    let mut editor = editor(SOURCE);
    set_pattern(&mut editor, b"\xed\xa0\x80");
    editor.set_option("hls", OptionValue::Bool(true)).unwrap();
    let request = scan(editor.handle(Event::Resize { cols: 80, rows: 24 }));
    assert_eq!(request.pattern.to_bytes(), b"\xed\xa0\x80");
    let start = editor
        .buffer()
        .pos_to_byte(Pos { line: 2, byte: 0 })
        .unwrap();
    let preview_end = Pos {
        line: 2,
        byte: editor.buffer().line_content(2).unwrap().len_bytes(),
    };
    let result = request.run(|| false).unwrap().unwrap();
    assert!(result.map.contains(start));
    editor.set_option("is", OptionValue::Bool(true)).unwrap();
    key(&mut editor, Key::Char('/'));
    let request = scan(key(
        &mut editor,
        Key::from_native(NativeCodepoint::new(0xd800).unwrap()),
    ));
    let result = request.run(|| false).unwrap().unwrap();
    assert_eq!(result.preview.as_ref().unwrap().cursor, preview_end);
    editor.handle(Event::SearchHighlighted {
        request: request.id,
        result: Ok(result),
    });
    key(&mut editor, Key::Backspace);
    let empty = scan(key(&mut editor, Key::Char('/')));
    assert_eq!(empty.pattern.to_bytes(), b"/");
    assert_eq!(
        empty
            .preview
            .as_ref()
            .unwrap()
            .previous_pattern
            .as_ref()
            .unwrap()
            .to_bytes(),
        b"\xed\xa0\x80"
    );
    let result = empty.run(|| false).unwrap().unwrap();
    assert_eq!(result.preview.as_ref().unwrap().cursor, preview_end);
    key(&mut editor, Key::Escape);
    editor.handle(Event::SearchHighlighted {
        request: empty.id,
        result: Ok(result),
    });
    assert_eq!(editor.cursor(), (0, 0));
    assert!(editor.search_preview().is_none());
}

#[test]
fn dot_replays_a_search_operator_with_native_characters() {
    let mut editor = editor(b"a \xed\xa0\x80 b \xed\xa0\x80 c \xed\xa0\x80");
    for key_value in [
        Key::Char('d'),
        Key::Char('/'),
        Key::from_native(NativeCodepoint::new(0xd800).unwrap()),
        Key::Enter,
        Key::Char('.'),
    ] {
        key(&mut editor, key_value);
    }
    assert_eq!(
        editor.buffer().snapshot().byte_text().to_bytes(),
        b"\xed\xa0\x80 c \xed\xa0\x80"
    );
}

#[test]
fn highlight_identity_distinguishes_raw_and_unicode_patterns_with_the_same_display() {
    let mut editor = editor(b"start\n\xc3\xbf\xcc\x81");
    editor.set_option("hls", OptionValue::Bool(true)).unwrap();
    set_pattern(&mut editor, b"\xff");
    let old = scan(editor.handle(Event::Resize { cols: 80, rows: 24 }));
    let old_result = old.run(|| false).unwrap().unwrap();
    let start = editor
        .buffer()
        .pos_to_byte(Pos { line: 1, byte: 0 })
        .unwrap();
    assert!(old_result.map.contains(start));
    set_pattern(&mut editor, b"\xc3\xbf");
    let new = scan(editor.handle(Event::Resize { cols: 80, rows: 24 }));
    assert_eq!(old.pattern.as_str(), new.pattern.as_str());
    assert_ne!(old.pattern, new.pattern);
    assert_ne!(old.id, new.id);
    editor.handle(Event::SearchHighlighted {
        request: old.id,
        result: Ok(old_result),
    });
    assert!(editor.search_highlights().is_none());
    let result = new.run(|| false).unwrap().unwrap();
    assert!(!result.map.contains(start));
    editor.handle(Event::SearchHighlighted {
        request: new.id,
        result: Ok(result),
    });
    assert!(!editor.search_highlights().unwrap().contains(start));
}
