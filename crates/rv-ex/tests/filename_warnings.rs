use rv_core::{FileMeta, FileOptions, IoError, Loaded, SavedMeta};
use rv_engine::{Editor, Effect, Event, Key, KeySource, QueuedKey, RequestId};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::with_text("XY".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn request(effects: &[Effect]) -> RequestId {
    let [Effect::ExpandFilename { request, .. }] = effects else {
        panic!("{effects:?}")
    };
    *request
}
fn warned(request: RequestId) -> Event {
    Event::FilenameExpansionWarned {
        request,
        path: "'literal'".into(),
        warning: IoError("shell warning".into()),
    }
}
fn saved(request: RequestId, version: u64) -> Event {
    Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            version,
            meta: FileMeta {
                modified: None,
                len: 3,
            },
        }),
    }
}
#[test]
fn warning_saves_the_current_command_and_stops_the_ex_tail() {
    let mut e = editor();
    let id = request(&e.execute_ex("w 'literal' | q!"));
    let effects = e.handle(warned(id));
    let [
        Effect::SaveFile {
            request,
            path,
            snapshot,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(path, std::path::Path::new("'literal'"));
    assert_eq!(snapshot.text(), "XY");
    assert!(e.handle(saved(*request, snapshot.version())).is_empty());
    assert_eq!(e.message(), Some("shell warning"));
    assert!(e.handle(warned(id)).is_empty());
}
#[test]
fn warning_wq_waits_for_acknowledgement_then_exits() {
    let mut e = editor();
    let id = request(&e.execute_ex("wq! 'literal'"));
    let effects = e.handle(warned(id));
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert!(e.handle(saved(*request, snapshot.version())).is_empty());
    assert!(
        e.message()
            .is_some_and(|message| message.contains("shell warning"))
    );
    assert!(e.handle(Event::Key(Key::Char('b'))).is_empty());
    assert_eq!(e.handle(Event::Key(Key::Enter)), vec![Effect::Quit]);
}
#[test]
fn stale_and_cancelled_warnings_cannot_resume_commands() {
    let mut e = editor();
    let id = request(&e.execute_ex("w 'literal' | q!"));
    assert!(e.handle(warned(RequestId(id.0 + 1))).is_empty());
    assert_eq!(e.message(), None);
    e.handle(Event::Key(Key::Char('\x03')));
    assert!(e.handle(warned(id)).is_empty());
    assert_eq!(e.buffer().text(), "XY");
}
#[test]
fn warning_discards_macro_tail_but_preserves_typed_input() {
    let mut e = editor();
    let mut keys: Vec<_> = ":w 'literal'\r"
        .chars()
        .map(|c| QueuedKey {
            key: if c == '\r' { Key::Enter } else { Key::Char(c) },
            source: KeySource::Macro,
            remap: false,
        })
        .collect();
    keys.push(QueuedKey {
        key: Key::Char('x'),
        source: KeySource::Macro,
        remap: false,
    });
    keys.push(QueuedKey::typed(Key::Char('x')));
    let id = request(&e.handle(Event::Input(keys)));
    let effects = e.handle(warned(id));
    assert_eq!(e.queued_keys().count(), 1);
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    e.handle(saved(*request, snapshot.version()));
    assert_eq!(e.buffer().text(), "Y");
}
#[test]
fn edit_warning_allows_the_following_ex_after_load() {
    let mut e = editor();
    let id = request(&e.execute_ex("e! 'literal' | w second"));
    let effects = e.handle(warned(id));
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let effects = e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            readonly: false,
            text: "Z".into(),
            options: FileOptions::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert!(
        matches!(effects.as_slice(), [Effect::SaveFile { path, .. }] if path == std::path::Path::new("second"))
    );
}
#[test]
fn save_error_overrides_the_earlier_expansion_warning() {
    let mut e = editor();
    let id = request(&e.execute_ex("w 'literal'"));
    let effects = e.handle(warned(id));
    let [Effect::SaveFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    e.handle(Event::FileSaved {
        request: *request,
        result: Err(IoError("save failed".into())),
    });
    assert_eq!(e.message(), Some("save failed"));
}

#[test]
fn warning_that_discards_a_bar_tail_preserves_the_previous_colon_register() {
    let mut e = editor();
    for c in ":set sh=/bin/sh\r".chars() {
        e.handle(Event::Key(if c == '\r' {
            Key::Enter
        } else {
            Key::Char(c)
        }));
    }
    let mut effects = Vec::new();
    for c in ":w 'literal' | q!\r".chars() {
        effects.extend(e.handle(Event::Key(if c == '\r' {
            Key::Enter
        } else {
            Key::Char(c)
        })));
    }
    let id = request(&effects);
    e.handle(warned(id));
    assert_eq!(e.special_registers()[":"][0], "set sh=/bin/sh");
}

#[test]
fn previous_colon_register_survives_an_earlier_io_in_the_same_line() {
    let mut e = editor();
    for c in ":set sh=/bin/sh\r".chars() {
        e.handle(Event::Key(if c == '\r' {
            Key::Enter
        } else {
            Key::Char(c)
        }));
    }
    let mut effects = Vec::new();
    for c in ":w first | w 'literal' | q!\r".chars() {
        effects.extend(e.handle(Event::Key(if c == '\r' {
            Key::Enter
        } else {
            Key::Char(c)
        })));
    }
    let [
        Effect::SaveFile {
            request: save,
            snapshot,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    let effects = e.handle(saved(*save, snapshot.version()));
    e.handle(warned(request(&effects)));
    assert_eq!(e.special_registers()[":"][0], "set sh=/bin/sh");
}

#[test]
fn generated_typeahead_is_flushed_before_the_warning_exit_acknowledgement() {
    let mut e = editor();
    let id = request(&e.execute_ex("wq! 'literal'"));
    let effects = e.handle(warned(id));
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    e.handle(Event::Input(vec![QueuedKey {
        key: Key::Enter,
        source: KeySource::Macro,
        remap: false,
    }]));
    assert!(e.handle(saved(*request, snapshot.version())).is_empty());
    assert_eq!(e.handle(Event::Key(Key::Enter)), vec![Effect::Quit]);
}

#[test]
fn warning_enter_acknowledgement_does_not_move_the_cursor() {
    let mut e = Editor::with_text("A\nB".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    let id = request(&e.execute_ex("w 'literal'"));
    let effects = e.handle(warned(id));
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    e.handle(saved(*request, snapshot.version()));
    let cursor = e.cursor();
    assert!(e.handle(Event::Key(Key::Enter)).is_empty());
    assert_eq!(e.cursor(), cursor);
    assert_eq!(e.message(), None);
}

#[test]
fn edit_warning_acknowledgement_survives_following_save() {
    let mut e = editor();
    let id = request(&e.execute_ex("e! 'literal' | w second"));
    let effects = e.handle(warned(id));
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let effects = e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            readonly: false,
            text: "A\nB".into(),
            options: FileOptions::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    e.handle(saved(*request, snapshot.version()));
    let cursor = e.cursor();
    assert!(e.handle(Event::Key(Key::Enter)).is_empty());
    assert_eq!(e.cursor(), cursor);
}

#[test]
fn warning_waits_for_a_file_alias_before_saving_and_stopping_the_tail() {
    let mut e = editor();
    e.set_working_directory("/workspace".into());
    let effects = e.open_file("source".into());
    let [Effect::LoadFile { request: load, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    e.handle(Event::FileLoaded {
        request: *load,
        result: Ok(Loaded {
            readonly: false,
            text: "XY".into(),
            options: FileOptions::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    let expand = request(&e.execute_ex("w 'literal' | q!"));
    let effects = e.handle(warned(expand));
    let [
        Effect::MatchFilename {
            request: lookup,
            path,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}");
    };
    assert_eq!(path, std::path::Path::new("'literal'"));
    let effects = e.handle(Event::FilenameResolved {
        request: *lookup,
        result: Ok(rv_engine::ResolvedFilename {
            value: path.clone(),
            absolute: std::path::PathBuf::from("/workspace").join(path),
        }),
    });
    let [
        Effect::SaveFile {
            request: save,
            path,
            snapshot,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}");
    };
    assert_eq!(path, std::path::Path::new("'literal'"));
    assert_eq!(snapshot.text(), "XY");
    assert!(e.handle(saved(*save, snapshot.version())).is_empty());
    assert_eq!(e.message(), Some("shell warning"));
    assert_eq!(
        e.message_acknowledgement(),
        Some(rv_engine::MessageAcknowledgement::Continue)
    );
}

#[test]
fn filename_regex_warning_after_alias_lookup_preserves_the_previous_command() {
    let mut e = editor();
    e.set_working_directory("/workspace".into());
    let effects = e.open_file("input".into());
    let [Effect::LoadFile { request: load, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    e.handle(Event::FileLoaded {
        request: *load,
        result: Ok(Loaded {
            readonly: false,
            text: "XY".into(),
            options: FileOptions::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    let mut effects = Vec::new();
    for c in ":set number\r"
        .chars()
        .chain(r":write! %:s/input/other/:s/\(/X/ | set ignorecase".chars())
        .chain(['\r'])
    {
        effects.extend(e.handle(Event::Key(if c == '\r' {
            Key::Enter
        } else {
            Key::Char(c)
        })));
    }
    let [Effect::MatchFilename { request, path, .. }] = effects.as_slice() else {
        panic!("expected a filename lookup, got {effects:?}");
    };
    assert_eq!(path, std::path::Path::new("other"));
    let effects = e.handle(Event::FilenameResolved {
        request: *request,
        result: Ok(rv_engine::ResolvedFilename {
            value: path.clone(),
            absolute: "/workspace/other".into(),
        }),
    });
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("expected to save despite the filename warning, got {effects:?}");
    };
    assert!(e.handle(saved(*request, snapshot.version())).is_empty());
    assert_eq!(
        e.option("ignorecase"),
        Some(&rv_engine::OptionValue::Bool(false))
    );
    assert_eq!(e.special_registers()[":"][0], "set number");
}

#[test]
fn ordinary_write_errors_keep_prior_print_output_after_filename_lookup() {
    for (command, forced) in [("write", false), ("wq!", true)] {
        let mut e = editor();
        e.set_working_directory("/workspace".into());
        let effects = e.open_file("source".into());
        let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        e.handle(Event::FileLoaded {
            request: *request,
            result: Ok(Loaded {
                readonly: false,
                text: "XY\nlast".into(),
                options: FileOptions::default(),
                meta: None,
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        e.handle(Event::Resize {
            cols: 100,
            rows: 24,
        });
        let effects = e.execute_ex(&format!("1print | {command} directory"));
        let [Effect::MatchFilename { request, path, .. }] = effects.as_slice() else {
            panic!("expected filename lookup, got {effects:?}");
        };
        let effects = e.handle(Event::FilenameResolved {
            request: *request,
            result: Ok(rv_engine::ResolvedFilename {
                value: path.clone(),
                absolute: "/workspace/directory".into(),
            }),
        });
        let [Effect::SaveFile { request, .. }] = effects.as_slice() else {
            panic!("expected save, got {effects:?}");
        };
        let request = *request;
        let failure = if forced {
            e.handle(Event::FileWriteInitialized { request });
            Event::FileSaved {
                request,
                result: Err(IoError("E502: \"directory\" is a directory".into())),
            }
        } else {
            Event::FileWriteRefused {
                request,
                diagnostic: "E17: \"directory\" is a directory".into(),
            }
        };
        assert!(e.handle(failure).is_empty());
        let history = e.history_output().expect("print and diagnostic need Enter");
        assert_eq!(history.raw_lines().first().map(String::as_str), Some("XY"));
        let expected_code = if forced { "E502: " } else { "E17: " };
        assert!(
            history
                .raw_lines()
                .last()
                .unwrap()
                .starts_with(expected_code)
        );
        assert_eq!(e.buffer().text(), "XY\nlast");
    }
}
