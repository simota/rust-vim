use rv_core::{FileOptions, IoError, Loaded};
use rv_engine::{Editor, Effect, Event, Key};
fn loaded(text: &str) -> Loaded {
    Loaded {
        readonly: false,
        recovery: None,
        text: text.into(),
        options: FileOptions::default(),
        roundtrip_warning: false,
        meta: None,
    }
}

#[test]
fn loading_queues_keys_and_keeps_format_metadata() {
    let mut editor = Editor::with_text("old".into());
    let effects = editor.open_file("new.txt".into());
    let Effect::LoadFile { request, .. } = effects[0] else {
        panic!("load effect");
    };
    for c in "iX".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    assert_eq!(editor.buffer().text(), "old");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded("file")),
    });
    assert_eq!(editor.buffer().text(), "Xfile");
    assert_eq!(editor.file_state().unwrap().path.to_str(), Some("new.txt"));
}

#[test]
fn stale_load_is_ignored_and_error_preserves_existing_buffer() {
    let mut editor = Editor::with_text("old".into());
    let Effect::LoadFile { request: first, .. } = editor.open_file("first".into())[0] else {
        panic!();
    };
    let Effect::LoadFile {
        request: second, ..
    } = editor.open_file("second".into())[0]
    else {
        panic!();
    };
    editor.handle(Event::FileLoaded {
        request: first,
        result: Ok(loaded("stale")),
    });
    assert_eq!(editor.buffer().text(), "old");
    editor.handle(Event::FileLoaded {
        request: second,
        result: Err(IoError("failed".into())),
    });
    assert_eq!(editor.buffer().text(), "old");
    assert_eq!(editor.message(), Some("failed"));
}

#[test]
fn encoding_warning_and_original_format_survive_editing() {
    let mut editor = Editor::default();
    let Effect::LoadFile { request, .. } = editor.open_file("lossy.txt".into())[0] else {
        panic!();
    };
    let mut result = loaded("abc");
    result.options.format = rv_core::FileFormat::Dos;
    result.options.endofline = false;
    result.roundtrip_warning = true;
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(result),
    });
    assert!(editor.message().unwrap().contains(":w!"));
    for c in "iX".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    let file = editor.file_state().unwrap();
    assert_eq!(file.options.format, rv_core::FileFormat::Dos);
    assert!(!file.options.endofline);
    assert!(file.roundtrip_warning);
}

#[test]
fn load_keeps_byte_origins_through_queued_edits_and_save_snapshot() {
    let mut editor = Editor::default();
    let Effect::LoadFile { request, .. } = editor.open_file("bytes".into())[0] else {
        panic!()
    };
    editor.handle(Event::Key(Key::Char('i')));
    editor.handle(Event::Key(Key::Char('X')));
    let mut result = loaded("");
    result.text = rv_core::ByteText::from_bytes(b"A\xc1\x80\n\x80Z");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(result),
    });
    editor.handle(Event::Key(Key::Escape));
    assert_eq!(
        editor.buffer().snapshot().byte_text().to_bytes(),
        b"XA\xc1\x80\n\x80Z"
    );
    let effects = editor
        .execute_file_command(rv_engine::FileCommand::Write {
            path: None,
            force: false,
            quit: false,
        })
        .unwrap();
    let [Effect::SaveFile { snapshot, .. }] = effects.as_slice() else {
        panic!()
    };
    assert_eq!(snapshot.byte_text().to_bytes(), b"XA\xc1\x80\n\x80Z");
    editor.handle(Event::Key(Key::Char('u')));
    assert_eq!(
        editor.buffer().snapshot().byte_text().to_bytes(),
        b"A\xc1\x80\n\x80Z"
    );
}

#[test]
fn initial_file_cursor_and_previous_context_start_on_first_nonblank() {
    let mut editor = Editor::default();
    let Effect::LoadFile { request, .. } = editor.open_startup_file("indented".into(), None)[0]
    else {
        panic!("load");
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded("  aba\nba")),
    });
    assert_eq!(editor.cursor(), (0, 2));
    editor.handle(Event::Key(Key::Char('G')));
    assert_eq!(editor.mark('\''), Some(rv_core::Pos { line: 0, byte: 2 }));
}
