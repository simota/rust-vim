use rv_engine::{Editor, Effect, Event, ExHandler, Key};
use std::{path::PathBuf, rc::Rc};

struct Handler;
impl ExHandler for Handler {
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        editor.resolve_ex_filename("relative".into(), command.into())
    }
    fn resume_filename(
        &self,
        editor: &mut Editor,
        command: &str,
        path: PathBuf,
    ) -> Result<Vec<Effect>, String> {
        assert_eq!(command, "write");
        assert_eq!(path, PathBuf::from("/resolved/a|b"));
        editor.execute_file_command(rv_engine::FileCommand::Write {
            path: Some(path),
            force: false,
            quit: false,
        })
    }
}
fn pending() -> (Editor, rv_engine::RequestId) {
    let mut editor = Editor::with_text("text".into()).with_ex_handler(Rc::new(Handler));
    let effects = editor.execute_ex("write");
    let [Effect::ResolveFilename { request, path }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(path, &PathBuf::from("relative"));
    (editor, *request)
}
#[test]
fn matching_filename_reply_resumes_handler_without_parsing_the_path() {
    let (mut editor, request) = pending();
    assert!(editor.execute_ex("write").is_empty());
    let effects = editor.handle(Event::FilenameResolved {
        request,
        result: Ok("/resolved/a|b".into()),
    });
    let [Effect::SaveFile { path, snapshot, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(path, &PathBuf::from("/resolved/a|b"));
    assert_eq!(snapshot.text(), "text");
    assert!(
        editor
            .handle(Event::FilenameResolved {
                request,
                result: Ok("wrong".into())
            })
            .is_empty()
    );
}
#[test]
fn stale_reply_does_not_release_waiting_keys() {
    let (mut editor, request) = pending();
    editor.handle(Event::Key(Key::Char('x')));
    assert!(
        editor
            .handle(Event::FilenameResolved {
                request: rv_engine::RequestId(request.0 + 1),
                result: Ok("wrong".into())
            })
            .is_empty()
    );
    assert_eq!(editor.buffer().text(), "text");
    editor.handle(Event::FilenameResolved {
        request,
        result: Err(rv_core::IoError("resolution failed".into())),
    });
    assert_eq!(editor.buffer().text(), "ext");
}
#[test]
fn interrupt_discards_late_filename_reply() {
    let (mut editor, request) = pending();
    assert_eq!(
        editor.handle(Event::Key(Key::Char('\u{3}'))),
        vec![Effect::CancelFilename { request }]
    );
    assert!(editor.handle(Event::Key(Key::Char('\u{3}'))).is_empty());
    assert!(
        editor
            .handle(Event::FilenameResolved {
                request,
                result: Ok("/resolved/a|b".into())
            })
            .is_empty()
    );
    assert!(editor.file_state().is_none());
    assert_eq!(editor.buffer().text(), "text");
}

#[test]
fn filename_failure_discards_generated_tail_but_runs_typed_input() {
    use rv_engine::{KeySource, QueuedKey};
    let mut editor = Editor::with_text("text".into()).with_ex_handler(Rc::new(Handler));
    let mut keys: Vec<_> = ":write"
        .chars()
        .map(|c| QueuedKey {
            key: Key::Char(c),
            source: KeySource::Macro,
            remap: false,
        })
        .collect();
    keys.push(QueuedKey {
        key: Key::Enter,
        source: KeySource::Macro,
        remap: false,
    });
    keys.push(QueuedKey {
        key: Key::Char('x'),
        source: KeySource::Macro,
        remap: false,
    });
    keys.push(QueuedKey::typed(Key::Char('l')));
    let effects = editor.handle(Event::Input(keys));
    let [Effect::ResolveFilename { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FilenameResolved {
        request: *request,
        result: Err(rv_core::IoError("failed".into())),
    });
    assert_eq!(editor.buffer().text(), "text");
    assert_eq!(editor.cursor(), (0, 1));
    assert_eq!(editor.queued_keys().count(), 0);
}

#[test]
fn filename_reply_preserves_input_origin_and_can_start_another_resolution() {
    use rv_engine::{KeySource, QueuedKey};
    struct Again;
    impl ExHandler for Again {
        fn execute(&self, editor: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
            editor.resolve_ex_filename("one".into(), "first".into())
        }
        fn resume_filename(
            &self,
            editor: &mut Editor,
            command: &str,
            _: PathBuf,
        ) -> Result<Vec<Effect>, String> {
            assert_eq!(command, "first");
            assert_eq!(editor.input_context().unwrap().source, KeySource::Script);
            editor.resolve_ex_filename("two".into(), "second".into())
        }
    }
    let mut editor = Editor::default().with_ex_handler(Rc::new(Again));
    let mut keys: Vec<_> = ":write"
        .chars()
        .map(|c| QueuedKey {
            key: Key::Char(c),
            source: KeySource::Script,
            remap: false,
        })
        .collect();
    keys.push(QueuedKey {
        key: Key::Enter,
        source: KeySource::Script,
        remap: false,
    });
    let effects = editor.handle(Event::Input(keys));
    let [Effect::ResolveFilename { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let first = *request;
    let effects = editor.handle(Event::FilenameResolved {
        request: first,
        result: Ok("one".into()),
    });
    let [Effect::ResolveFilename { request, path }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_ne!(*request, first);
    assert_eq!(path, &PathBuf::from("two"));
    assert!(
        editor
            .handle(Event::FilenameResolved {
                request: first,
                result: Ok("stale".into())
            })
            .is_empty()
    );
}

#[test]
fn modified_filename_uses_absolute_identity_and_passes_display_value_to_handler() {
    struct Modified;
    impl ExHandler for Modified {
        fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
            if command == "resolve" {
                return editor.resolve_ex_filename("source".into(), command.into());
            }
            editor.execute_file_command(rv_engine::FileCommand::Write {
                path: Some("source".into()),
                force: false,
                quit: false,
            })
        }
        fn resume_filename(
            &self,
            editor: &mut Editor,
            _: &str,
            path: PathBuf,
        ) -> Result<Vec<Effect>, String> {
            assert_eq!(path, PathBuf::from("shown"));
            editor.execute_file_command(rv_engine::FileCommand::Write {
                path: Some("/root/source".into()),
                force: false,
                quit: false,
            })
        }
    }
    let mut editor = Editor::with_text("text".into()).with_ex_handler(Rc::new(Modified));
    let effects = editor.execute_ex("initial");
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileSaved {
        request: *request,
        result: Ok(rv_core::SavedMeta {
            report: None,
            new_file: false,
            version: snapshot.version(),
            meta: rv_core::FileMeta {
                modified: None,
                len: 5,
            },
        }),
    });
    let effects = editor.execute_ex("resolve");
    let [Effect::ResolveFilename { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let effects = editor.handle(Event::FilenameResolved {
        request: *request,
        result: Ok(rv_engine::ResolvedFilename {
            value: "shown".into(),
            absolute: "/root/source".into(),
        }),
    });
    let [Effect::SaveFile { options, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(options.expected.as_ref().unwrap().len, 5);
    assert_eq!(
        editor
            .register(rv_engine::RegisterName::new('%').unwrap())
            .unwrap()
            .text
            .as_str(),
        "source"
    );
}

#[test]
fn a_failed_filename_expansion_keeps_the_text_cursor_with_its_diagnostic() {
    let (mut editor, request) = pending();
    editor.handle(Event::FilenameResolved {
        request,
        result: Err(rv_core::IoError("E77: Too many file names".into())),
    });
    assert_eq!(editor.message(), Some("E77: Too many file names"));
    assert!(editor.message_keeps_text_cursor());
    assert_eq!(editor.cursor(), (0, 0));
}
