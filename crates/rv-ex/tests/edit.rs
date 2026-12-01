use rv_core::{FileOptions, IoError, Loaded, Pos};
use rv_engine::{Editor, Effect, Event, Key, RequestId};
use rv_ex::Executor;
use std::rc::Rc;

fn editor() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    let effects = editor.open_file("one".into());
    complete(&mut editor, request(&effects, "one"), "abc\n  second\nlast");
    editor
}
fn keys(editor: &mut Editor, text: &str) -> Vec<Effect> {
    text.chars()
        .flat_map(|c| {
            editor.handle(Event::Key(match c {
                '\r' => Key::Enter,
                '\x1b' => Key::Escape,
                c => Key::Char(c),
            }))
        })
        .collect()
}
fn request(effects: &[Effect], path: &str) -> RequestId {
    let [
        Effect::LoadFile {
            request,
            path: actual,
        },
    ] = effects
    else {
        panic!("{effects:?}")
    };
    assert_eq!(actual.to_str(), Some(path));
    *request
}
fn complete(editor: &mut Editor, request: RequestId, text: &str) -> Vec<Effect> {
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            text: text.into(),
            options: FileOptions::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    })
}

#[test]
fn edit_waits_for_load_before_quit_and_rejects_dirty_buffers() {
    let mut editor = editor();
    keys(&mut editor, "iX\x1b");
    assert!(editor.execute_ex("edit other | quit!").is_empty());
    assert!(editor.message().is_some());
    assert_eq!(editor.buffer().text(), "Xabc\n  second\nlast");
    let effects = editor.execute_ex("edi! other | quit");
    let id = request(&effects, "other");
    assert_eq!(editor.buffer().text(), "Xabc\n  second\nlast");
    assert_eq!(complete(&mut editor, id, "  next"), vec![Effect::Quit]);
    assert_eq!(editor.cursor(), (0, 2));
    assert_eq!(editor.mark('\''), Some(Pos::default()));
    assert!(!editor.is_modified());
}

#[test]
fn an_unforced_reload_protects_edits_even_when_the_buffer_can_be_hidden() {
    for setup in ["set hidden", "split"] {
        let mut e = editor();
        e.execute_ex(setup);
        keys(&mut e, "iX\x1b");
        for command in ["edit", "edit ./one"] {
            assert!(e.execute_ex(command).is_empty(), "{setup}: {command}");
            assert!(e.message().unwrap().starts_with("E37:"));
            assert!(e.is_modified());
        }
        e.execute_ex("set autowriteall");
        let effects = e.execute_ex("edit ./one | set number");
        let [
            Effect::SaveFile {
                request: save,
                snapshot,
                ..
            },
        ] = effects.as_slice()
        else {
            panic!("expected autowrite before reload: {effects:?}");
        };
        let text = snapshot.text();
        let load = e.handle(Event::FileSaved {
            request: *save,
            result: Ok(rv_core::SavedMeta {
                version: snapshot.version(),
                new_file: false,
                report: None,
                meta: rv_core::FileMeta {
                    len: text.len() as u64,
                    modified: None,
                },
            }),
        });
        complete(&mut e, request(&load, "./one"), &text);
        assert_eq!(e.buffer().text(), "Xabc\n  second\nlast");
        assert_eq!(
            e.option("number"),
            Some(&rv_engine::OptionValue::Bool(true))
        );
    }
}

#[test]
fn same_file_reload_preserves_history_marks_and_has_its_own_undo_entry() {
    let mut editor = editor();
    keys(&mut editor, "iX\x1bG$ma");
    let effects = editor.execute_ex("e!");
    let id = request(&effects, "one");
    complete(&mut editor, id, "abc\n  second\nlast");
    assert_eq!(editor.cursor(), (2, 0));
    assert_eq!(editor.buffer().mark('a'), Some(Pos { line: 2, byte: 3 }));
    assert_eq!(editor.buffer().mark('"'), Some(Pos { line: 2, byte: 3 }));
    assert_eq!(editor.buffer().mark('['), Some(Pos::default()));
    assert_eq!(editor.buffer().mark(']'), Some(Pos { line: 2, byte: 0 }));
    assert!(!editor.is_modified());
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "Xabc\n  second\nlast");
    assert_eq!(editor.cursor(), (0, 0));
    assert!(editor.is_modified());
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "abc\n  second\nlast");
    editor.handle(Event::Key(Key::Char('\x12')));
    editor.handle(Event::Key(Key::Char('\x12')));
    assert!(!editor.is_modified());
}

#[test]
fn editing_another_loaded_file_preserves_its_text_history_and_file_options() {
    for command in ["edit", "edit!"] {
        let mut editor = editor();
        let open = editor.execute_ex("split two");
        complete(&mut editor, request(&open, "two"), "top\n  middle\nbottom");
        keys(&mut editor, "jiX\x1b");
        let target = editor.ex_filename_buffer('%');
        let version = editor.buffer().version();
        editor.execute_ex("wincmd p");
        let effects = editor.execute_ex(&format!("{command} ++ff=dos two | set number"));
        assert!(effects.is_empty(), "{effects:?}");
        assert_eq!(editor.ex_filename_buffer('%'), target);
        assert_eq!(editor.buffer().version(), version);
        assert_eq!(editor.file_options().format, rv_core::FileFormat::Unix);
        assert!(editor.is_modified());
        assert_eq!(editor.cursor().0, 1);
        assert_eq!(
            editor.option("number"),
            Some(&rv_engine::OptionValue::Bool(true))
        );
        keys(&mut editor, "u");
        assert_eq!(editor.buffer().text(), "top\n  middle\nbottom");
    }
}

#[test]
fn edit_plus_command_on_a_hidden_loaded_buffer_starts_at_the_first_line() {
    for autowrite in [false, true] {
        let mut editor = editor();
        editor.execute_ex("set hidden");
        let open = editor.execute_ex("edit two");
        complete(&mut editor, request(&open, "two"), "top\nmiddle\nbottom");
        keys(&mut editor, "GiX\x1b");
        assert!(editor.execute_ex("edit one").is_empty());
        if autowrite {
            editor.execute_ex("set nohidden autowriteall");
            keys(&mut editor, "iY\x1b");
        }
        let effects = editor.execute_ex("edit +delete two | set number");
        if autowrite {
            let [
                Effect::SaveFile {
                    request, snapshot, ..
                },
            ] = effects.as_slice()
            else {
                panic!("{effects:?}");
            };
            assert!(
                editor
                    .handle(Event::FileSaved {
                        request: *request,
                        result: Ok(rv_core::SavedMeta {
                            version: snapshot.version(),
                            meta: rv_core::FileMeta {
                                modified: None,
                                len: 18
                            },
                            new_file: false,
                            report: None,
                        }),
                    })
                    .is_empty()
            );
        } else {
            assert!(effects.is_empty(), "{effects:?}");
        }
        assert_eq!(editor.buffer().text(), "middle\nXbottom");
        assert_eq!(
            editor.option("number"),
            Some(&rv_engine::OptionValue::Bool(true))
        );
    }
}

#[test]
fn a_silent_edit_of_a_loaded_file_limits_error_suppression_to_the_inner_command() {
    let mut editor = editor();
    let open = editor.execute_ex("split two");
    complete(&mut editor, request(&open, "two"), "two");
    editor.execute_ex("wincmd p");
    editor.execute_ex("silent! edit +noSuchExCommand two | set number | set missingoption");
    assert_eq!(
        editor.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
    assert!(
        editor
            .message()
            .is_some_and(|message| message.contains("missingoption"))
    );
}

#[test]
fn unchanged_reload_remains_a_separate_undo_even_in_an_ex_chain() {
    let mut editor = editor();
    let first = request(&editor.execute_ex("e | e"), "one");
    let second = request(&complete(&mut editor, first, "abc\n  second\nlast"), "one");
    complete(&mut editor, second, "abc\n  second\nlast");
    assert_eq!(editor.buffer().undo_sequence(), 2);
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().undo_sequence(), 1);
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().undo_sequence(), 0);
}

#[test]
fn returning_to_an_unloaded_buffer_preserves_marks_but_discards_abandoned_undo() {
    let mut editor = editor();
    keys(&mut editor, "iX\x1bG$ma");
    let first = request(&editor.execute_ex("e! two | e #"), "two");
    let second = request(&complete(&mut editor, first, "  next"), "one");
    complete(&mut editor, second, "abc\n  second\nlast");
    assert_eq!(editor.cursor(), (2, 0));
    assert_eq!(editor.buffer().mark('a'), Some(Pos { line: 2, byte: 3 }));
    assert_eq!(editor.buffer().undo_sequence(), 1);
    keys(&mut editor, "ug-g+");
    assert_eq!(editor.buffer().text(), "abc\n  second\nlast");
    assert_eq!(editor.buffer().undo_sequence(), 1);
    assert!(!editor.is_modified());
    keys(&mut editor, "iZ\x1bu");
    assert_eq!(editor.buffer().text(), "abc\n  second\nlast");
    assert!(!editor.is_modified());
}

#[test]
fn failed_load_aborts_the_ex_tail_and_preserves_the_old_buffer() {
    let mut editor = editor();
    let id = request(&editor.execute_ex("edit missing | quit!"), "missing");
    assert!(
        editor
            .handle(Event::FileLoaded {
                request: id,
                result: Err(IoError("denied".into()))
            })
            .is_empty()
    );
    assert_eq!(editor.message(), Some("denied"));
    assert_eq!(editor.file_state().unwrap().path.to_str(), Some("one"));
    assert_eq!(editor.buffer().text(), "abc\n  second\nlast");
    assert!(complete(&mut editor, id, "stale").is_empty());
    assert_eq!(editor.buffer().text(), "abc\n  second\nlast");
}

#[test]
fn interrupt_discards_the_pending_load_and_ignores_its_late_reply() {
    let mut editor = editor();
    let id = request(&editor.execute_ex("edit two | quit!"), "two");
    editor.handle(Event::Key(Key::Char('\x03')));
    assert!(complete(&mut editor, id, "stale").is_empty());
    assert_eq!(editor.buffer().text(), "abc\n  second\nlast");
    assert_eq!(editor.file_state().unwrap().path.to_str(), Some("one"));
    let next = request(&editor.execute_ex("edit two"), "two");
    assert_ne!(next, id);
    complete(&mut editor, next, "next");
    assert_eq!(editor.buffer().text(), "next");
}

#[test]
fn queued_typed_input_runs_only_after_load_and_after_its_ex_tail() {
    let mut editor = editor();
    let id = request(&editor.execute_ex("e two | e three"), "two");
    keys(&mut editor, "iX\x1b");
    let next = request(&complete(&mut editor, id, "two"), "three");
    assert_eq!(editor.buffer().text(), "two");
    complete(&mut editor, next, "three");
    assert_eq!(editor.buffer().text(), "Xthree");
    assert!(editor.is_modified());
}

#[test]
fn shortened_reload_keeps_marks_outside_eof_and_clamps_the_cursor() {
    let mut editor = editor();
    keys(&mut editor, "G$ma");
    let id = request(&editor.execute_ex("e!"), "one");
    complete(&mut editor, id, "x");
    assert_eq!(editor.cursor(), (0, 0));
    assert_eq!(editor.buffer().mark('a'), Some(Pos { line: 2, byte: 3 }));
    assert_eq!(editor.buffer().mark('"'), Some(Pos { line: 2, byte: 3 }));
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "abc\n  second\nlast");
}

#[test]
fn unnamed_edit_without_a_filename_is_rejected_even_when_forced() {
    let mut editor = Editor::with_text("keep".into()).with_ex_handler(Rc::new(Executor));
    assert!(editor.execute_ex("e!").is_empty());
    assert_eq!(editor.message(), Some("E32: No file name"));
    assert_eq!(editor.buffer().text(), "keep");
}

#[test]
fn new_nonexistent_file_has_no_read_operation_marks() {
    let mut editor = editor();
    let id = request(&editor.execute_ex("e new"), "new");
    complete(&mut editor, id, "");
    assert_eq!(editor.mark('['), None);
    assert_eq!(editor.mark(']'), None);
    assert_eq!(editor.mark('"'), Some(Pos::default()));
}

#[test]
fn load_failure_discards_macro_tail_but_keeps_later_typed_keys() {
    use rv_engine::{KeySource, QueuedKey};
    let mut editor = editor();
    let script = ":e two\riBAD\x1b"
        .chars()
        .map(|c| QueuedKey {
            key: match c {
                '\r' => Key::Enter,
                '\x1b' => Key::Escape,
                c => Key::Char(c),
            },
            source: KeySource::Macro,
            remap: false,
        })
        .collect();
    let id = request(&editor.handle(Event::Input(script)), "two");
    keys(&mut editor, "iT\x1b");
    editor.handle(Event::FileLoaded {
        request: id,
        result: Err(IoError("denied".into())),
    });
    assert_eq!(editor.buffer().text(), "Tabc\n  second\nlast");
}

#[test]
fn load_continuation_rejects_unknown_duplicate_and_stale_requests() {
    let mut editor = editor();
    assert!(
        editor
            .defer_ex_after_load(RequestId(1000), "quit!".into())
            .is_err()
    );
    let id = request(&editor.execute_ex("e two | e three"), "two");
    assert!(editor.defer_ex_after_load(id, "quit!".into()).is_err());
    let next = request(&complete(&mut editor, id, "two"), "three");
    assert!(complete(&mut editor, id, "stale").is_empty());
    assert_eq!(editor.buffer().text(), "two");
    complete(&mut editor, next, "three");
    assert_eq!(editor.buffer().text(), "three");
}

#[test]
fn unloaded_branch_retains_both_sequence_counters_until_the_next_edit() {
    let mut editor = editor();
    keys(&mut editor, "iX\x1biY\x1bu");
    let first = request(&editor.execute_ex("e! two | e #"), "two");
    let second = request(&complete(&mut editor, first, "next"), "one");
    complete(&mut editor, second, "abc\n  second\nlast");
    assert_eq!(editor.buffer().undo_sequence(), 1);
    assert_eq!(editor.buffer().latest_undo_sequence(), 2);
    keys(&mut editor, "g-g+");
    assert_eq!(editor.buffer().undo_sequence(), 1);
    keys(&mut editor, "iZ\x1b");
    assert_eq!(editor.buffer().undo_sequence(), 3);
    keys(&mut editor, "g-");
    assert_eq!(editor.buffer().undo_sequence(), 0);
    assert_eq!(editor.buffer().text(), "abc\n  second\nlast");
    keys(&mut editor, "g+");
    assert_eq!(editor.buffer().undo_sequence(), 3);
    assert_eq!(editor.buffer().text(), "Zabc\n  second\nlast");
}

#[test]
fn empty_reloads_distinguish_existing_and_nonexistent_files_in_read_marks() {
    for exists in [false, true] {
        let mut editor = editor();
        let id = request(&editor.execute_ex("e!"), "one");
        editor.handle(Event::FileLoaded {
            request: id,
            result: Ok(Loaded {
                readonly: false,
                text: String::new().into(),
                options: FileOptions::default(),
                meta: exists.then_some(rv_core::FileMeta {
                    modified: None,
                    len: 0,
                }),
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        assert_eq!(editor.mark('['), exists.then_some(Pos::default()));
        assert_eq!(editor.mark(']'), None);
        keys(&mut editor, "u");
        assert_eq!(editor.buffer().text(), "abc\n  second\nlast");
    }
}

#[test]
fn reload_resets_context_and_converts_named_mark_columns_from_raw_bytes() {
    use rv_engine::{Register, RegisterKind, RegisterName};
    let mut editor = editor();
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: rv_core::ByteText::from_bytes(b"\x80kb"),
            kind: RegisterKind::Charwise,
        },
    );
    keys(&mut editor, "\"aP");
    editor.set_mark('\'', Pos { line: 0, byte: 4 });
    editor.set_mark('a', Pos { line: 0, byte: 4 });
    assert_eq!(
        editor
            .buffer()
            .native_byte_column(editor.mark('\'').unwrap()),
        Some(3)
    );
    let id = request(&editor.execute_ex("e!"), "one");
    complete(&mut editor, id, "日x");
    assert_eq!(editor.mark('\''), Some(Pos::default()));
    assert_eq!(editor.mark('a'), Some(Pos { line: 0, byte: 3 }));
    assert_eq!(
        editor
            .buffer()
            .native_byte_column(editor.mark('a').unwrap()),
        Some(3)
    );
}

#[test]
fn reload_detects_byte_origin_changes_and_restores_them_with_undo() {
    let mut e = Editor::default().with_ex_handler(Rc::new(Executor));
    let effects = e.open_file("bytes".into());
    let id = request(&effects, "bytes");
    let mut original = Loaded {
        readonly: false,
        text: rv_core::ByteText::from_bytes(b"\x80\nlast"),
        options: FileOptions::default(),
        meta: None,
        recovery: None,
        roundtrip_warning: false,
    };
    e.handle(Event::FileLoaded {
        request: id,
        result: Ok(original.clone()),
    });
    keys(&mut e, "G");
    let id = request(&e.execute_ex("e!"), "bytes");
    original.text = "\u{80}\nlast".into();
    e.handle(Event::FileLoaded {
        request: id,
        result: Ok(original),
    });
    assert_eq!(
        e.buffer().snapshot().byte_text().to_bytes(),
        "\u{80}\nlast".as_bytes()
    );
    keys(&mut e, "u");
    assert_eq!(e.cursor(), (0, 0));
    assert_eq!(e.buffer().snapshot().byte_text().to_bytes(), b"\x80\nlast");
    keys(&mut e, "\x12");
    assert_eq!(
        e.buffer().snapshot().byte_text().to_bytes(),
        "\u{80}\nlast".as_bytes()
    );
}

#[test]
fn quit_accepts_single_window_addresses_and_positive_trailing_counts() {
    for command in [
        "0q!",
        "1quit!",
        ".q!",
        "$q!",
        "-q!",
        "0,1q!",
        "1;1q!",
        "q! 1",
        "quit! 2",
        "q! 01",
        "q! 18446744073709551616",
        "0q! 2",
    ] {
        let mut e = editor();
        keys(&mut e, "GiX\x1b");
        let text = e.buffer().text();
        let cursor = e.cursor();
        assert_eq!(e.execute_ex(command), vec![Effect::Quit], "{command}");
        assert_eq!(e.buffer().text(), text, "{command}");
        assert_eq!(e.cursor(), cursor, "{command}");
        assert!(e.is_modified());
    }
}

#[test]
fn quit_validates_window_addresses_and_counts_before_discarding_changes() {
    for command in [
        "2q!",
        "100q!",
        "+q!",
        "%q!",
        "'aq!",
        "/abc/q!",
        "q! 0",
        "q! 00",
        "q! 1x",
        "q! 1 2",
        "q! ignored",
        "2q! 1",
        "1q",
        "q 2",
    ] {
        let mut e = editor();
        keys(&mut e, "iX\x1b");
        let text = e.buffer().text();
        let cursor = e.cursor();
        assert!(
            e.execute_ex(&format!("{command} | w")).is_empty(),
            "{command}"
        );
        assert!(e.message().is_some(), "{command}");
        assert_eq!(e.buffer().text(), text, "{command}");
        assert_eq!(e.cursor(), cursor, "{command}");
        assert!(e.is_modified());
    }
}
