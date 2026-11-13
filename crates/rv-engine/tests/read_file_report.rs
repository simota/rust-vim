use rv_core::{FileMeta, Loaded};
use rv_engine::{Editor, Effect, Event, FileCommand};

#[test]
fn ordinary_read_reports_source_bytes_without_moving_to_the_footer() {
    let mut editor = Editor::with_text("old".into());
    let effects = editor
        .execute_file_command(FileCommand::Read {
            path: Some("other".into()),
            after: 1,
        })
        .unwrap();
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            text: "inserted".into(),
            readonly: false,
            options: Default::default(),
            recovery: None,
            roundtrip_warning: false,
            meta: Some(FileMeta {
                len: 9,
                modified: None,
            }),
        }),
    });
    assert_eq!(editor.buffer().text(), "old\ninserted");
    assert_eq!(editor.cursor(), (1, 0));
    assert_eq!(editor.message(), Some("\"other\" 1L, 9B"));
    assert!(editor.message_keeps_text_cursor());
}

#[test]
fn inserting_before_existing_lines_does_not_keep_the_file_report() {
    let mut editor = Editor::with_text("first\nlast".into());
    let effects = editor
        .execute_file_command(FileCommand::Read {
            path: Some("other".into()),
            after: 1,
        })
        .unwrap();
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            text: "inserted".into(),
            readonly: false,
            options: Default::default(),
            recovery: None,
            roundtrip_warning: false,
            meta: Some(FileMeta {
                len: 9,
                modified: None,
            }),
        }),
    });
    assert_eq!(editor.buffer().text(), "first\ninserted\nlast");
    assert!(editor.message().is_none());
}

#[test]
fn failed_read_keeps_the_text_cursor_without_changing_the_buffer() {
    for missing in [false, true] {
        let mut editor = Editor::with_text("current\nnext".into());
        let effects = editor
            .execute_file_command(FileCommand::Read {
                path: Some("missing".into()),
                after: 1,
            })
            .unwrap();
        let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        let result = if missing {
            Ok(Loaded {
                text: "".into(),
                readonly: false,
                options: Default::default(),
                recovery: None,
                roundtrip_warning: false,
                meta: None,
            })
        } else {
            Err(rv_core::IoError("E484: Can't open file missing".into()))
        };
        editor.handle(Event::FileLoaded {
            request: *request,
            result,
        });
        assert_eq!(editor.buffer().text(), "current\nnext");
        assert_eq!(editor.cursor(), (0, 0));
        assert!(!editor.is_modified());
        assert_eq!(editor.message(), Some("E484: Can't open file missing"));
        assert!(editor.message_keeps_text_cursor());
    }
}

struct ReadHandler;
impl rv_engine::ExHandler for ReadHandler {
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        editor.execute_file_command(FileCommand::Read {
            path: Some(command.strip_prefix("read ").unwrap().into()),
            after: 1,
        })
    }
}
fn typed_read(readonly: bool, name: &str) -> (Editor, rv_engine::RequestId) {
    let mut editor =
        Editor::with_text("current\nnext".into()).with_ex_handler(std::rc::Rc::new(ReadHandler));
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    editor
        .set_option("ro", rv_engine::OptionValue::Bool(readonly))
        .unwrap();
    for c in format!(":read {name}").chars() {
        editor.handle(Event::Key(rv_engine::Key::Char(c)));
    }
    let mut effects = editor.handle(Event::Key(rv_engine::Key::Enter));
    if let [Effect::WarnReadonly { request }] = effects.as_slice() {
        effects = editor.handle(Event::ReadonlyWarningDone {
            request: *request,
            interrupted: false,
        });
    }
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let request = *request;
    (editor, request)
}
#[test]
fn failed_read_after_readonly_warning_requires_acknowledgement() {
    let (mut editor, request) = typed_read(true, "missing");
    editor.handle(Event::FileLoaded {
        request,
        result: Err(rv_core::IoError("E484: Can't open file missing".into())),
    });
    assert_eq!(editor.message(), Some("E484: Can't open file missing"));
    assert_eq!(
        editor
            .history_output()
            .expect("warning and error output")
            .raw_lines(),
        [
            "W10: Warning: Changing a readonly file",
            "E484: Can't open file missing"
        ]
    );
    assert!(editor.command_needs_response());
    editor.handle(Event::Key(rv_engine::Key::Enter));
    assert!(!editor.command_needs_response());
    assert!(editor.message().is_none());
    assert_eq!(editor.buffer().text(), "current\nnext");
}
#[test]
fn directory_report_precedes_failed_read_and_replaces_readonly_warning() {
    for readonly in [false, true] {
        let (mut editor, request) = typed_read(readonly, "directory");
        editor.handle(Event::FileLoadedDiagnosed {
            request,
            loaded: Loaded {
                text: "".into(),
                readonly: false,
                options: Default::default(),
                recovery: None,
                roundtrip_warning: false,
                meta: None,
            },
            empty_buffer: true,
            diagnostic: "is a directory".into(),
            read_report: true,
        });
        assert_eq!(
            editor
                .history_output()
                .expect("directory and error output")
                .raw_lines(),
            [
                "\"directory\" is a directory",
                "E484: Can't open file directory"
            ]
        );
        assert!(editor.command_needs_response());
        editor.handle(Event::Key(rv_engine::Key::Enter));
        assert!(!editor.command_needs_response());
        assert_eq!(editor.buffer().text(), "current\nnext");
    }
}

#[test]
fn api_and_startup_reads_keep_logical_errors_without_interactive_ack() {
    for script in [false, true] {
        for readonly in [false, true] {
            for directory in [false, true] {
                let name = if directory { "directory" } else { "missing" };
                let mut editor = Editor::with_text("current\nnext".into())
                    .with_ex_handler(std::rc::Rc::new(ReadHandler));
                editor
                    .set_option("ro", rv_engine::OptionValue::Bool(readonly))
                    .unwrap();
                let command = format!("read {name}");
                let mut effects = if script {
                    editor.execute_script_ex(&command)
                } else {
                    editor.execute_ex(&command)
                };
                if let [Effect::WarnReadonly { request }] = effects.as_slice() {
                    effects = editor.handle(Event::ReadonlyWarningDone {
                        request: *request,
                        interrupted: false,
                    });
                }
                let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
                    panic!("{effects:?}")
                };
                let request = *request;
                let error = format!("E484: Can't open file {name}");
                let event = if directory {
                    Event::FileLoadedDiagnosed {
                        request,
                        loaded: Loaded {
                            text: "".into(),
                            readonly: false,
                            options: Default::default(),
                            recovery: None,
                            roundtrip_warning: false,
                            meta: None,
                        },
                        empty_buffer: true,
                        diagnostic: "is a directory".into(),
                        read_report: true,
                    }
                } else {
                    Event::FileLoaded {
                        request,
                        result: Err(rv_core::IoError(error.clone())),
                    }
                };
                editor.handle(event);
                assert_eq!(editor.message(), Some(error.as_str()));
                assert!(
                    !editor.command_needs_response(),
                    "script={script} readonly={readonly} directory={directory}"
                );
                assert_eq!(editor.buffer().text(), "current\nnext");
                assert!(!editor.is_modified());
            }
        }
    }
}
