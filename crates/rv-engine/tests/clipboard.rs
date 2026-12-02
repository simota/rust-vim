use rv_core::IoError;
use rv_engine::{
    Clipboard, Editor, Effect, Event, Key, KeySource, QueuedKey, Register, RegisterKind,
    RegisterName, RequestId,
};
fn input(editor: &mut Editor, text: &str) -> Vec<Effect> {
    editor.handle(Event::Input(
        text.chars()
            .map(|c| QueuedKey::typed(Key::Char(c)))
            .collect(),
    ))
}
fn value(text: &str, kind: RegisterKind) -> Register {
    Register {
        text: text.into(),
        kind,
    }
}
fn read(effects: Vec<Effect>, expected: Clipboard) -> RequestId {
    let [Effect::ReadClipboard { request, clipboard }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(*clipboard, expected);
    *request
}
#[test]
fn explicit_yank_and_delete_emit_typed_values_for_each_selection() {
    for (keys, clipboard, text, kind, result) in [
        (
            "\"+yy",
            Clipboard::Clipboard,
            "alpha\n",
            RegisterKind::Linewise,
            "alpha\nbeta",
        ),
        (
            "\"*x",
            Clipboard::Primary,
            "a",
            RegisterKind::Charwise,
            "lpha\nbeta",
        ),
    ] {
        let mut editor = Editor::with_text("alpha\nbeta".into());
        let effects = input(&mut editor, keys);
        let [
            Effect::SetClipboard {
                request,
                clipboard: actual,
                value: actual_value,
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}")
        };
        assert_eq!(*actual, clipboard);
        assert_eq!(*actual_value, value(text, kind));
        assert_eq!(editor.buffer().text(), result);
        assert!(
            editor
                .handle(Event::ClipboardWritten {
                    request: *request,
                    result: Ok(())
                })
                .is_empty()
        );
    }
}
#[test]
fn empty_failed_operations_and_blackhole_do_not_write_clipboards() {
    let mut editor = Editor::default();
    assert!(input(&mut editor, "\"+x").is_empty());
    assert!(input(&mut editor, "\"*dh").is_empty());
    assert!(input(&mut editor, "\"_yy").is_empty());
}
#[test]
fn reading_defers_put_and_preserves_the_source_of_queued_input() {
    let mut editor = Editor::with_text("abc".into());
    let request = read(input(&mut editor, "\"+2P"), Clipboard::Clipboard);
    let queued = QueuedKey {
        key: Key::Char('x'),
        source: KeySource::Macro,
        remap: false,
    };
    assert!(editor.handle(Event::Input(vec![queued])).is_empty());
    assert_eq!(editor.buffer().text(), "abc");
    assert_eq!(
        editor.queued_keys().copied().collect::<Vec<_>>(),
        vec![queued]
    );
    editor.handle(Event::Resize { cols: 40, rows: 12 });
    assert_eq!(editor.dimensions(), (40, 12));
    assert!(
        editor
            .handle(Event::ClipboardRead {
                request,
                result: Ok(value("XY", RegisterKind::Charwise))
            })
            .is_empty()
    );
    assert_eq!(editor.buffer().text(), "XYXabc");
    assert_eq!(editor.input_context(), Some(queued));
    assert_eq!(editor.queued_keys().count(), 0);
    assert_eq!(
        editor.register(RegisterName::new('+').unwrap()).as_deref(),
        Some(&value("XY", RegisterKind::Charwise))
    );
}
#[test]
fn external_line_and_block_types_use_the_existing_put_paths() {
    for (kind, text, expected) in [
        (RegisterKind::Linewise, "X\n", "abc\nX\nx"),
        (RegisterKind::Blockwise { width: 2 }, "X\nY", "aX bc\nxY"),
    ] {
        let mut editor = Editor::with_text("abc\nx".into());
        let request = read(input(&mut editor, "\"*p"), Clipboard::Primary);
        editor.handle(Event::ClipboardRead {
            request,
            result: Ok(value(text, kind)),
        });
        assert_eq!(editor.buffer().text(), expected);
        assert_eq!(editor.buffer().version(), 1);
    }
}
#[test]
fn failed_reads_do_not_paste_old_data_and_resume_waiting_keys() {
    let mut editor = Editor::with_text("abc".into());
    assert!(editor.set_register(
        RegisterName::new('+').unwrap(),
        value("OLD", RegisterKind::Charwise)
    ));
    assert_eq!(
        editor.register(RegisterName::new('+').unwrap()).as_deref(),
        Some(&value("OLD", RegisterKind::Charwise))
    );
    let request = read(input(&mut editor, "\"+p"), Clipboard::Clipboard);
    editor.handle(Event::ClipboardRead {
        request: RequestId(request.0 + 1),
        result: Ok(value("BAD", RegisterKind::Charwise)),
    });
    assert_eq!(editor.buffer().text(), "abc");
    editor.handle(Event::ClipboardRead {
        request,
        result: Err(IoError("read failed".into())),
    });
    assert_eq!(editor.message(), Some("read failed"));
    assert_eq!(editor.buffer().version(), 0);
    assert!(input(&mut editor, "x").is_empty());
    assert_eq!(editor.buffer().text(), "bc");
}
#[test]
fn a_batch_stops_at_each_read_and_uses_fresh_request_ids() {
    let mut editor = Editor::with_text("ab".into());
    let first = read(input(&mut editor, "\"+p\"*P"), Clipboard::Clipboard);
    let next = editor.handle(Event::ClipboardRead {
        request: first,
        result: Ok(value("X", RegisterKind::Charwise)),
    });
    let second = read(next, Clipboard::Primary);
    assert_ne!(first, second);
    editor.handle(Event::ClipboardRead {
        request: first,
        result: Ok(value("BAD", RegisterKind::Charwise)),
    });
    assert_eq!(editor.buffer().text(), "aXb");
    editor.handle(Event::ClipboardRead {
        request: second,
        result: Ok(value("Y", RegisterKind::Charwise)),
    });
    assert_eq!(editor.buffer().text(), "aYXb");
}
#[test]
fn writing_errors_report_once_without_reverting_an_edit() {
    let mut editor = Editor::with_text("abc".into());
    let effects = input(&mut editor, "\"+x");
    let [Effect::SetClipboard { request, .. }] = effects.as_slice() else {
        panic!()
    };
    editor.handle(Event::ClipboardWritten {
        request: *request,
        result: Err(IoError("write failed".into())),
    });
    assert_eq!(editor.buffer().text(), "bc");
    assert_eq!(editor.message(), Some("write failed"));
    editor.handle(Event::ClipboardWritten {
        request: *request,
        result: Err(IoError("stale".into())),
    });
    assert_eq!(editor.message(), Some("write failed"));
}
#[test]
fn opening_a_file_cancels_a_pending_clipboard_read() {
    let mut editor = Editor::with_text("abc".into());
    let request = read(input(&mut editor, "\"+p"), Clipboard::Clipboard);
    editor.open_file("new".into());
    editor.handle(Event::ClipboardRead {
        request,
        result: Ok(value("STALE", RegisterKind::Charwise)),
    });
    assert_eq!(editor.buffer().text(), "abc");
}

#[test]
fn an_unnamed_clipboard_alias_uses_the_cached_value_until_ownership_is_lost() {
    let mut editor = Editor::with_text("abc".into());
    let effects = input(&mut editor, "\"+yy");
    let [Effect::SetClipboard { request, .. }] = effects.as_slice() else {
        panic!()
    };
    assert!(input(&mut editor, "p").is_empty());
    assert_eq!(editor.buffer().text(), "abc\nabc");
    editor.handle(Event::ClipboardLost {
        request: *request,
        clipboard: Clipboard::Clipboard,
    });
    assert!(input(&mut editor, "p").is_empty());
    assert_eq!(editor.buffer().text(), "abc\nabc");
    assert_eq!(
        editor.register(RegisterName::new('"').unwrap()).as_deref(),
        None
    );
    assert!(editor.message().is_some());
}
#[test]
fn a_late_loss_of_old_ownership_does_not_clear_a_new_value() {
    let mut editor = Editor::with_text("abc".into());
    let first = input(&mut editor, "\"+x");
    let [Effect::SetClipboard { request: first, .. }] = first.as_slice() else {
        panic!()
    };
    let second = input(&mut editor, "\"+yy");
    let [
        Effect::SetClipboard {
            request: second, ..
        },
    ] = second.as_slice()
    else {
        panic!()
    };
    editor.handle(Event::ClipboardLost {
        request: *first,
        clipboard: Clipboard::Clipboard,
    });
    assert_eq!(
        editor.register(RegisterName::new('+').unwrap()).as_deref(),
        Some(&value("bc\n", RegisterKind::Linewise))
    );
    editor.handle(Event::ClipboardLost {
        request: *second,
        clipboard: Clipboard::Clipboard,
    });
    assert_eq!(
        editor.register(RegisterName::new('+').unwrap()).as_deref(),
        None
    );
    let request = read(input(&mut editor, "\"+p"), Clipboard::Clipboard);
    editor.handle(Event::ClipboardRead {
        request,
        result: Ok(value("NEW", RegisterKind::Charwise)),
    });
    assert_eq!(editor.buffer().text(), "bNEWc");
}
#[test]
fn a_failed_read_resumes_keys_that_were_already_waiting() {
    let mut editor = Editor::with_text("abc".into());
    let request = read(input(&mut editor, "\"+px"), Clipboard::Clipboard);
    assert_eq!(editor.queued_keys().count(), 1);
    editor.handle(Event::ClipboardRead {
        request,
        result: Err(IoError("unavailable".into())),
    });
    assert_eq!(editor.buffer().text(), "bc");
    assert_eq!(editor.queued_keys().count(), 0);
}
#[test]
fn writes_in_one_batch_preserve_their_payloads_and_order() {
    let mut editor = Editor::with_text("abc".into());
    let effects = input(&mut editor, "\"+x\"*x");
    let [
        Effect::SetClipboard {
            request: first,
            clipboard: Clipboard::Clipboard,
            value: a,
        },
        Effect::SetClipboard {
            request: second,
            clipboard: Clipboard::Primary,
            value: b,
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_ne!(first, second);
    assert_eq!(*a, value("a", RegisterKind::Charwise));
    assert_eq!(*b, value("b", RegisterKind::Charwise));
}

#[test]
fn a_failed_read_clears_the_unnamed_alias_to_an_old_imported_value() {
    let mut editor = Editor::with_text("alpha\nbeta".into());
    let effects = input(&mut editor, "\"+yy");
    let [Effect::SetClipboard { request: owner, .. }] = effects.as_slice() else {
        panic!()
    };
    let first = read(input(&mut editor, "\"+p"), Clipboard::Clipboard);
    editor.handle(Event::ClipboardLost {
        request: *owner,
        clipboard: Clipboard::Clipboard,
    });
    editor.handle(Event::ClipboardRead {
        request: first,
        result: Ok(value("NEW", RegisterKind::Charwise)),
    });
    assert_eq!(editor.buffer().text(), "aNEWlpha\nbeta");
    let second = read(input(&mut editor, "\"+p"), Clipboard::Clipboard);
    editor.handle(Event::ClipboardRead {
        request: second,
        result: Err(IoError("no owner".into())),
    });
    assert_eq!(
        editor.register(RegisterName::new('"').unwrap()).as_deref(),
        None
    );
    assert_eq!(
        editor.register(RegisterName::new('+').unwrap()).as_deref(),
        None
    );
    assert!(input(&mut editor, "p").is_empty());
    assert_eq!(editor.buffer().text(), "aNEWlpha\nbeta");
}

#[test]
fn advancing_put_resumes_at_the_text_after_the_clipboard_value() {
    let mut editor = Editor::with_text("abc".into());
    let request = read(input(&mut editor, "\"+gpx"), Clipboard::Clipboard);
    editor.handle(Event::ClipboardRead {
        request,
        result: Ok(value("界", RegisterKind::Charwise)),
    });
    assert_eq!(editor.buffer().text(), "a界c");
}
