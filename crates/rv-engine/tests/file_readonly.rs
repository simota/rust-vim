use rv_core::{FileMeta, FileOptions, IoError, Loaded};
use rv_engine::{Editor, Effect, Event, FileCommand, FileIoOptions, OptionValue, RequestId};

fn loaded(readonly: bool) -> Loaded {
    Loaded {
        readonly,
        recovery: None,
        text: "abc".into(),
        options: FileOptions::default(),
        roundtrip_warning: false,
        meta: Some(FileMeta {
            modified: None,
            len: 4,
        }),
    }
}

fn open(editor: &mut Editor, path: &str) -> RequestId {
    let Effect::LoadFile { request, .. } = editor.open_file(path.into())[0] else {
        panic!("load request")
    };
    request
}

#[test]
fn successful_load_and_reload_set_local_access_without_changing_global_default() {
    let mut editor = Editor::default();
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    for readonly in [false, true, false] {
        let request = open(&mut editor, "current");
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(loaded(readonly)),
        });
        assert_eq!(editor.readonly(), readonly);
        assert_eq!(editor.global_option("ro"), Some(&OptionValue::Bool(true)));
        assert!(!editor.file_state().unwrap().roundtrip_warning);
    }
}

#[test]
fn stale_and_failed_loads_do_not_change_the_current_readonly_option() {
    let mut editor = Editor::default();
    let stale = open(&mut editor, "stale");
    let current = open(&mut editor, "current");
    editor.handle(Event::FileLoaded {
        request: stale,
        result: Ok(loaded(true)),
    });
    assert!(!editor.readonly());
    editor.handle(Event::FileLoaded {
        request: current,
        result: Err(IoError("failed".into())),
    });
    assert!(!editor.readonly());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    let request = open(&mut editor, "failed");
    editor.handle(Event::FileLoaded {
        request,
        result: Err(IoError("failed".into())),
    });
    assert!(editor.readonly());
}

#[test]
fn read_and_read_edit_preserve_destination_access() {
    for destination in [false, true] {
        for source in [false, true] {
            for read_edit in [false, true] {
                let mut editor = Editor::default();
                let request = open(&mut editor, "current");
                editor.handle(Event::FileLoaded {
                    request,
                    result: Ok(loaded(destination)),
                });
                let mut effects = editor
                    .execute_file_command_configured(
                        FileCommand::Read {
                            path: Some("other".into()),
                            after: 0,
                        },
                        FileIoOptions {
                            read_edit,
                            ..FileIoOptions::default()
                        },
                    )
                    .unwrap();
                if let [Effect::WarnReadonly { request }] = effects.as_slice() {
                    assert!(destination);
                    effects = editor.handle(Event::ReadonlyWarningDone {
                        request: *request,
                        interrupted: false,
                    });
                } else {
                    assert!(!destination);
                }
                let request = match effects[0] {
                    Effect::LoadFile { request, .. }
                    | Effect::LoadFileConfigured { request, .. } => request,
                    _ => panic!("read request"),
                };
                editor.handle(Event::FileLoadedConfigured {
                    request,
                    result: Ok(loaded(source)),
                    empty_buffer: false,
                });
                assert_eq!(
                    editor.readonly(),
                    destination,
                    "{destination}/{source}/{read_edit}"
                );
                assert_eq!(editor.buffer().text(), "abc\nabc");
            }
        }
    }
}

#[test]
fn forced_current_write_clears_readonly_at_start_even_if_writing_later_fails() {
    for copy in [false, true] {
        let mut editor = Editor::default();
        let request = open(&mut editor, "current");
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(loaded(true)),
        });
        let effects = editor
            .execute_file_command(FileCommand::Write {
                path: copy.then(|| "copy".into()),
                force: true,
                quit: false,
            })
            .unwrap();
        let Effect::SaveFile { request, .. } = effects[0] else {
            panic!("save request")
        };
        editor.handle(Event::FileWriteInitialized {
            request: RequestId(request.0 + 1),
        });
        assert!(editor.readonly());
        editor.handle(Event::FileWriteInitialized { request });
        assert_eq!(editor.readonly(), copy);
        editor.handle(Event::FileSaved {
            request,
            result: Err(IoError("conversion failed".into())),
        });
        assert_eq!(editor.readonly(), copy);
    }
}

#[test]
fn readonly_error_precedes_the_partial_write_guard() {
    let mut editor = Editor::default();
    let request = open(&mut editor, "current");
    let mut file = loaded(true);
    file.text = "abc\nnext".into();
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(file),
    });
    let error = editor
        .execute_file_command(FileCommand::WriteRange {
            path: None,
            force: false,
            quit: false,
            lines: 0..1,
        })
        .unwrap_err();
    assert!(error.contains("E45"), "{error}");
}
