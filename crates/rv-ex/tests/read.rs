use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key};
use std::rc::Rc;
#[test]
fn read_inserts_at_resolved_address_and_keeps_original_buffer() {
    for (command, expected) in [
        ("0r file", "X\nY\na\nb"),
        ("r file", "a\nX\nY\nb"),
        ("$r file", "a\nb\nX\nY"),
    ] {
        let mut e = Editor::with_text("a\nb".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = e.execute_ex(command);
        let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        assert_eq!(e.buffer().text(), "a\nb");
        e.handle(Event::FileLoaded {
            request: *request,
            result: Ok(Loaded {
                readonly: false,
                text: "X\nY".into(),
                options: FileOptions::default(),
                meta: Some(FileMeta {
                    modified: None,
                    len: 4,
                }),
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        assert_eq!(e.buffer().text(), expected);
        assert!(e.file_state().is_none());
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), "a\nb");
    }
}

#[test]
fn read_sets_alternate_name_even_if_loading_fails() {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = e.execute_ex("r file | quit!");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!()
    };
    assert_eq!(e.special_registers()["#"][0], "file");
    assert!(
        e.handle(Event::FileLoaded {
            request: *request,
            result: Err(rv_core::IoError("denied".into()))
        })
        .is_empty()
    );
    assert_eq!(e.buffer().text(), "");
    assert!(!e.is_modified());
}

#[test]
fn empty_read_before_first_line_leaves_end_mark_unset() {
    let mut e = Editor::with_text("a".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = e.execute_ex("0r file");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!()
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            readonly: false,
            text: String::new().into(),
            options: FileOptions::default(),
            meta: Some(FileMeta {
                modified: None,
                len: 0,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert_eq!(e.mark(']'), None);
    assert_eq!(e.buffer().text(), "a");
    assert!(!e.is_modified());
}

#[test]
fn interrupt_ignores_late_read_result_and_aborts_quit() {
    let mut e = Editor::with_text("keep".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = e.execute_ex("r file | quit!");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!()
    };
    e.handle(Event::Key(Key::Char('\x03')));
    let effects = e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            readonly: false,
            text: "late".into(),
            options: FileOptions::default(),
            meta: Some(FileMeta {
                modified: None,
                len: 4,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert!(effects.is_empty());
    assert_eq!(e.buffer().text(), "keep");
    assert!(!e.is_modified());
}

#[test]
fn undo_after_semicolon_read_matches_native_changed_line() {
    let mut e = Editor::with_text("a\nb\nc\nd".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = e.execute_ex("2;.+1r file");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!()
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            readonly: false,
            text: "X".into(),
            options: FileOptions::default(),
            meta: Some(FileMeta {
                modified: None,
                len: 2,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.cursor(), (3, 0));
}

#[test]
fn read_preserves_raw_and_literal_unicode_bytes_before_middle_and_after_lines() {
    for (command, expected) in [
        ("0r file", b"\x80\xc2\x80\na\nb".as_slice()),
        ("r file", b"a\n\x80\xc2\x80\nb".as_slice()),
        ("$r file", b"a\nb\n\x80\xc2\x80".as_slice()),
    ] {
        let mut e = Editor::with_text("a\nb".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = e.execute_ex(command);
        let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
            panic!()
        };
        e.handle(Event::FileLoaded {
            request: *request,
            result: Ok(Loaded {
                readonly: false,
                text: rv_core::ByteText::from_bytes(b"\x80\xc2\x80"),
                options: FileOptions::default(),
                meta: Some(FileMeta {
                    modified: None,
                    len: 4,
                }),
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        assert_eq!(
            e.buffer().snapshot().byte_text().to_bytes(),
            expected,
            "{command}"
        );
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().snapshot().byte_text().to_bytes(), b"a\nb");
        e.handle(Event::Key(Key::Char('\x12')));
        assert_eq!(
            e.buffer().snapshot().byte_text().to_bytes(),
            expected,
            "{command}"
        );
    }
}

#[test]
fn reading_a_bom_only_file_does_not_insert_an_empty_line() {
    let mut e = Editor::with_text("x".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = e.execute_ex("r bom");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!()
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            readonly: false,
            text: "".into(),
            options: FileOptions {
                bom: true,
                ..Default::default()
            },
            meta: Some(FileMeta {
                modified: None,
                len: 3,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert_eq!(e.buffer().text(), "x");
    assert!(!e.is_modified());
}
