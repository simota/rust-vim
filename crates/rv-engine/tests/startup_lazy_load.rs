use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key, RequestId};
fn loaded() -> Loaded {
    Loaded {
        text: "abc\nnext\nlast".into(),
        options: FileOptions::default(),
        readonly: false,
        recovery: None,
        roundtrip_warning: false,
        meta: Some(FileMeta {
            len: 14,
            modified: None,
        }),
    }
}
fn begin(body: &str) -> (Editor, RequestId) {
    let mut editor = Editor::default();
    editor.arm_startup_argument("argument".into());
    editor.execute_normal(body, None, false, "").unwrap();
    let effects = editor.handle(Event::ContinueInput);
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, path } if path.to_str() == Some("argument") => {
                Some(*request)
            }
            _ => None,
        })
        .expect("first mutation requests lazy file load");
    assert_eq!(editor.buffer().text(), "");
    assert!(editor.command_is_pending());
    (editor, request)
}
#[test]
fn a_prepared_first_line_replaces_the_loaded_line_then_normal_continues() {
    let (mut editor, request) = begin("iZ\x1bGx");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded()),
    });
    assert_eq!(editor.buffer().text(), "Z\nnext\nast");
    assert_eq!(editor.file_state().unwrap().path.to_str(), Some("argument"));
    assert!(!editor.command_is_pending());
}

#[test]
fn a_quoted_tab_keeps_its_replay_prefix_across_startup_read() {
    let (mut editor, request) = begin("i\x16\t\x1b");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded()),
    });
    assert_eq!(editor.buffer().text(), "\t\nnext\nlast");
    let register = editor
        .register(rv_engine::RegisterName::new('.').unwrap())
        .unwrap();
    assert_eq!(register.text.to_bytes(), b"\x16\t");
}
#[test]
fn a_prepared_open_line_preserves_the_original_first_line() {
    let (mut editor, request) = begin("oZ");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded()),
    });
    assert_eq!(editor.buffer().text(), "abc\nZ\nnext\nlast");
    assert!(!editor.command_is_pending());
}
#[test]
fn undo_restores_the_pre_read_empty_buffer() {
    let (mut editor, request) = begin("iZ");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded()),
    });
    editor.handle(Event::Key(Key::Char('u')));
    assert!(editor.buffer().is_empty_buffer());
    assert_eq!(editor.buffer().text(), "");
    assert!(!editor.is_modified());
}
#[test]
fn a_stale_load_does_not_consume_the_prepared_operation() {
    let (mut editor, request) = begin("iZ");
    editor.handle(Event::FileLoaded {
        request: RequestId(request.0 + 1),
        result: Ok(loaded()),
    });
    assert_eq!(editor.buffer().text(), "");
    assert!(editor.command_is_pending());
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded()),
    });
    assert_eq!(editor.buffer().text(), "Z\nnext\nlast");
}

#[test]
fn opening_a_line_and_its_inserted_text_share_the_pre_read_undo() {
    let (mut editor, request) = begin("oZ");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded()),
    });
    editor.handle(Event::Key(Key::Char('u')));
    assert!(editor.buffer().is_empty_buffer());
    assert_eq!(editor.buffer().text(), "");
}

#[test]
fn the_deferred_character_is_kept_for_dot_repeat() {
    let (mut editor, request) = begin("iZ");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded()),
    });
    editor.handle(Event::Key(Key::Char('.')));
    assert_eq!(editor.buffer().text(), "ZZ\nnext\nlast");
}

#[test]
fn the_loaded_tail_keeps_undecodable_bytes() {
    let (mut editor, request) = begin("i界Y");
    let mut file = loaded();
    file.text = rv_core::ByteText::from_bytes(b"abc\n\xffnext");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(file),
    });
    let expected = ["界Y\n".as_bytes(), b"\xffnext"].concat();
    assert_eq!(
        editor
            .buffer()
            .byte_text(0..editor.buffer().len_bytes())
            .to_bytes(),
        expected
    );
}

#[test]
fn entering_insert_without_a_change_does_not_request_a_read() {
    let mut editor = Editor::default();
    editor.arm_startup_argument("argument".into());
    editor.execute_normal("i", None, false, "").unwrap();
    let effects = editor.handle(Event::ContinueInput);
    assert!(!effects.iter().any(|effect| matches!(
        effect,
        Effect::LoadFile { .. } | Effect::LoadFileConfigured { .. }
    )));
    assert!(editor.buffer().is_empty_buffer());
    assert!(!editor.command_is_pending());
}

#[test]
fn disarming_does_not_leak_the_argument_into_later_edits() {
    let mut editor = Editor::default();
    editor.arm_startup_argument("argument".into());
    editor.disarm_startup_argument();
    editor.execute_normal("iZ", None, false, "").unwrap();
    let effects = editor.handle(Event::ContinueInput);
    assert!(!effects.iter().any(|effect| matches!(
        effect,
        Effect::LoadFile { .. } | Effect::LoadFileConfigured { .. }
    )));
    assert_eq!(editor.buffer().text(), "Z");
    assert!(!editor.command_is_pending());
}

#[test]
fn startup_cancellation_and_interrupt_discard_a_late_load() {
    let (mut editor, request) = begin("iZ");
    editor.cancel_startup_argument();
    editor.handle(Event::Interrupt);
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded()),
    });
    assert_eq!(editor.buffer().text(), "");
    assert!(editor.file_state().is_none());
    assert!(!editor.command_is_pending());
}

#[test]
fn a_read_failure_does_not_apply_the_operation_or_leave_normal_pending() {
    let (mut editor, request) = begin("iZ\x1bGx");
    editor.handle(Event::FileLoaded {
        request,
        result: Err(rv_core::IoError("read failed".into())),
    });
    assert_eq!(editor.buffer().text(), "");
    assert!(editor.file_state().is_none());
    assert!(!editor.command_is_pending());
    assert_eq!(editor.mode(), rv_engine::Mode::Normal);
    assert_eq!(editor.message(), Some("read failed"));
}

#[test]
fn decoded_file_options_and_metadata_survive_the_deferred_edit() {
    let (mut editor, request) = begin("iZ");
    let mut file = loaded();
    file.options.format = rv_core::FileFormat::Dos;
    file.options.endofline = false;
    file.options.bom = true;
    let options = file.options.clone();
    let meta = file.meta.clone();
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(file),
    });
    assert_eq!(editor.file_options(), options);
    assert_eq!(editor.file_state().unwrap().meta, meta);
    assert_eq!(editor.buffer().text(), "Z\nnext\nlast");
    assert!(editor.is_modified());
}

#[test]
fn native_startup_cursor_and_line_operations_are_preserved() {
    for (body, original, expected, cursor) in [
        (
            "iZY",
            "    abc\nnext",
            "ZY\nnext",
            rv_core::Pos { line: 0, byte: 1 },
        ),
        (
            "i界Y",
            "    abc\nnext",
            "界Y\nnext",
            rv_core::Pos { line: 0, byte: 3 },
        ),
        (
            "OZ",
            "abc\nnext\nlast",
            "Z\nabc\nnext\nlast",
            rv_core::Pos { line: 0, byte: 0 },
        ),
        (
            "i\rZ",
            "abc\nnext\nlast",
            "\nZ\nnext\nlast",
            rv_core::Pos { line: 1, byte: 0 },
        ),
    ] {
        let (mut editor, request) = begin(body);
        let mut file = loaded();
        file.text = original.into();
        file.meta.as_mut().unwrap().len = (original.len() + 1) as u64;
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(file),
        });
        assert_eq!(editor.buffer().text(), expected, "{body:?}");
        assert_eq!(editor.cursor(), (cursor.line, cursor.byte), "{body:?}");
        assert!(!editor.command_is_pending(), "{body:?}");
    }
}

#[test]
fn a_skipped_directory_read_keeps_the_prepared_insertion_and_its_diagnostic() {
    let (mut editor, request) = begin("iZ");
    editor.handle(Event::StartupFileReadSkipped {
        request,
        diagnostic: "is a directory".into(),
    });
    assert_eq!(editor.buffer().text(), "Z");
    assert_eq!(editor.message(), Some("\"argument\" is a directory"));
    assert!(!editor.command_is_pending());
}

#[test]
fn a_stale_skipped_read_cannot_consume_the_pending_operation() {
    let (mut editor, request) = begin("oZ");
    editor.handle(Event::StartupFileReadSkipped {
        request: RequestId(request.0 + 1),
        diagnostic: "is a directory".into(),
    });
    assert_eq!(editor.buffer().text(), "");
    assert!(editor.command_is_pending());
    editor.handle(Event::StartupFileReadSkipped {
        request,
        diagnostic: "is a directory".into(),
    });
    assert_eq!(editor.buffer().text(), "\nZ");
    assert!(!editor.command_is_pending());
}

#[test]
fn the_reserved_argument_is_visible_before_its_contents_are_read() {
    let mut editor = Editor::default();
    editor.arm_startup_argument("argument".into());
    assert_eq!(
        editor.ex_filename('%'),
        Some(std::path::Path::new("argument"))
    );
    assert_eq!(editor.buffer_name_by_number(1), editor.ex_filename('%'));
    assert_eq!(
        editor
            .register(rv_engine::RegisterName::new('%').unwrap())
            .unwrap()
            .text
            .as_str(),
        "argument"
    );
    assert!(editor.file_state().is_none());
    assert!(editor.buffer().is_empty_buffer());
    assert!(!editor.is_modified());
    assert!(!editor.command_is_pending());
}

#[test]
fn the_argument_name_survives_while_the_prepared_insertion_waits() {
    let (mut editor, request) = begin("iZ");
    assert_eq!(
        editor.ex_filename('%'),
        Some(std::path::Path::new("argument"))
    );
    assert!(editor.file_state().is_none());
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded()),
    });
    assert_eq!(
        editor.ex_filename('%'),
        Some(std::path::Path::new("argument"))
    );
    assert_eq!(editor.buffer_name_by_number(1), editor.ex_filename('%'));
}

#[test]
fn cancelling_or_disarming_an_unread_argument_clears_its_reserved_name() {
    for cancel in [false, true] {
        let mut editor = Editor::default();
        editor.arm_startup_argument("argument".into());
        assert!(editor.ex_filename('%').is_some());
        if cancel {
            editor.cancel_startup_argument();
        } else {
            editor.disarm_startup_argument();
        }
        assert!(editor.ex_filename('%').is_none());
        assert!(editor.buffer_name_by_number(1).is_none());
        assert!(
            editor
                .register(rv_engine::RegisterName::new('%').unwrap())
                .is_none()
        );
    }
}
