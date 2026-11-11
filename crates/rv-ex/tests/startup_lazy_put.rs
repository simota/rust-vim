use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Register, RegisterKind, RegisterName};
use std::rc::Rc;

#[test]
fn startup_put_waits_for_the_argument_and_undo_restores_the_empty_buffer() {
    for (kind, text, key, expected) in [
        (RegisterKind::Charwise, "Z", "p", "Z\nnext\nlast\nend"),
        (RegisterKind::Charwise, "Z", "P", "Z\nnext\nlast\nend"),
        (
            RegisterKind::Linewise,
            "one\ntwo\n",
            "p",
            "abc\none\ntwo\nnext\nlast\nend",
        ),
        (
            RegisterKind::Linewise,
            "one\ntwo\n",
            "P",
            "one\ntwo\nabc\nnext\nlast\nend",
        ),
        (RegisterKind::Charwise, "Z\nY", "p", "Z\nY\nnext\nlast\nend"),
        (RegisterKind::Charwise, "Z", "2p", "ZZ\nnext\nlast\nend"),
        (
            RegisterKind::Linewise,
            "one\ntwo\n",
            "2p",
            "abc\none\ntwo\none\ntwo\nnext\nlast\nend",
        ),
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor.arm_startup_argument("argument".into());
        editor.set_register(
            RegisterName::new('a').unwrap(),
            Register {
                text: text.into(),
                kind,
            },
        );
        let mut effects = editor.execute_script_ex(&format!("normal! \"a{key}"));
        let request = (0..16)
            .find_map(|_| {
                if let Some(request) = effects.iter().find_map(|effect| match effect {
                    Effect::LoadFile { request, path } if path.to_str() == Some("argument") => {
                        Some(*request)
                    }
                    _ => None,
                }) {
                    return Some(request);
                }
                if !editor.command_is_pending() {
                    return None;
                }
                effects.extend(editor.handle(Event::ContinueInput));
                None
            })
            .expect("a prepared put must load the startup argument");
        assert_eq!(editor.buffer().text(), "");
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(Loaded {
                text: "abc\nnext\nlast\nend".into(),
                options: FileOptions::default(),
                readonly: false,
                recovery: None,
                roundtrip_warning: false,
                meta: Some(FileMeta {
                    len: 18,
                    modified: None,
                }),
            }),
        });
        for _ in 0..16 {
            if !editor.command_is_pending() {
                break;
            }
            editor.handle(Event::ContinueInput);
        }
        assert!(!editor.command_is_pending());
        assert_eq!(editor.buffer().text(), expected, "{kind:?}/{key}");
        let (cursor, first, last) = match (kind, key, text) {
            (RegisterKind::Linewise, "p", _) => ((1, 0), (1, 0), (2, 2)),
            (RegisterKind::Linewise, "P", _) => ((0, 0), (0, 0), (1, 2)),
            (RegisterKind::Linewise, "2p", _) => ((1, 0), (1, 0), (4, 2)),
            (RegisterKind::Charwise, "2p", _) => ((0, 1), (0, 0), (0, 1)),
            (RegisterKind::Charwise, _, "Z\nY") => ((0, 0), (0, 0), (1, 0)),
            _ => ((0, 0), (0, 0), (0, 0)),
        };
        let pos = |(line, byte)| rv_core::Pos { line, byte };
        assert_eq!(
            editor.window(editor.active_window_id()).unwrap().cursor(),
            pos(cursor),
            "{kind:?}/{key}"
        );
        assert_eq!(editor.mark('.'), Some(pos(first)), "{kind:?}/{key}");
        assert_eq!(editor.mark('['), Some(pos(first)), "{kind:?}/{key}");
        assert_eq!(editor.mark(']'), Some(pos(last)), "{kind:?}/{key}");
        editor.execute_script_ex("normal! u");
        for _ in 0..16 {
            if !editor.command_is_pending() {
                break;
            }
            editor.handle(Event::ContinueInput);
        }
        assert_eq!(editor.buffer().text(), "", "{kind:?}/{key}");
    }
}

#[test]
fn an_empty_or_missing_put_keeps_the_argument_unread() {
    for register in ['a', '_'] {
        for defined in [false, true] {
            let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
            editor.arm_startup_argument("argument".into());
            if defined {
                editor.set_register(
                    RegisterName::new('a').unwrap(),
                    Register {
                        text: "".into(),
                        kind: RegisterKind::Charwise,
                    },
                );
            }
            let mut effects = editor.execute_script_ex(&format!("normal! \"{register}p"));
            for _ in 0..16 {
                if !editor.command_is_pending() {
                    break;
                }
                effects.extend(editor.handle(Event::ContinueInput));
            }
            assert!(!effects.iter().any(|effect| matches!(
                effect,
                Effect::LoadFile { .. } | Effect::LoadFileConfigured { .. }
            )));
            assert_eq!(
                editor.is_modified(),
                register == '_' || defined,
                "{register}/{defined}"
            );
            assert_eq!(editor.buffer().undo_sequence(), 1, "{register}/{defined}");
        }
    }
}

fn pending_put() -> (Editor, rv_engine::RequestId) {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.arm_startup_argument("argument".into());
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: "Z".into(),
            kind: RegisterKind::Charwise,
        },
    );
    let mut effects = editor.execute_script_ex("normal! \"ap");
    for _ in 0..16 {
        if let Some(request) = effects.iter().find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        }) {
            return (editor, request);
        }
        effects.extend(editor.handle(Event::ContinueInput));
    }
    panic!("put did not request the argument");
}
fn argument() -> Loaded {
    Loaded {
        text: "abc\nnext\nlast\nend".into(),
        options: FileOptions::default(),
        readonly: false,
        recovery: None,
        roundtrip_warning: false,
        meta: Some(FileMeta {
            len: 18,
            modified: None,
        }),
    }
}
#[test]
fn a_put_owns_its_prepared_register_value_and_ignores_unrelated_or_duplicate_loads() {
    let (mut editor, request) = pending_put();
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: "changed".into(),
            kind: RegisterKind::Linewise,
        },
    );
    editor.handle(Event::FileLoaded {
        request: rv_engine::RequestId(request.0 + 1),
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().text(), "");
    assert!(editor.command_is_pending());
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().text(), "Z\nnext\nlast\nend");
    assert!(!editor.command_is_pending());
    let version = editor.buffer().version();
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().version(), version);
}
#[test]
fn cancelling_a_put_discards_the_operation_and_a_late_load() {
    let (mut editor, request) = pending_put();
    editor.cancel_startup_argument();
    editor.handle(Event::Interrupt);
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().text(), "");
    assert_eq!(editor.buffer().version(), 0);
    assert!(!editor.command_is_pending());
}
#[test]
fn a_failed_put_argument_read_preserves_its_name_without_retrying() {
    let (mut editor, request) = pending_put();
    editor.handle(Event::FileLoaded {
        request,
        result: Err(rv_core::IoError("put read failed".into())),
    });
    assert_eq!(editor.buffer().text(), "");
    assert_eq!(editor.message(), Some("put read failed"));
    assert!(!editor.command_is_pending());
    assert!(editor.open_startup_file("argument".into(), None).is_empty());
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().text(), "");
}

#[test]
fn a_put_keeps_argument_options_metadata_and_roundtrip_warning() {
    let (mut editor, request) = pending_put();
    let mut loaded = argument();
    loaded.options.format = rv_core::FileFormat::Dos;
    loaded.options.encoding = rv_core::Encoding::Latin1;
    loaded.options.endofline = false;
    loaded.options.bom = true;
    loaded.readonly = true;
    loaded.roundtrip_warning = true;
    let options = loaded.options.clone();
    let meta = loaded.meta.clone();
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded),
    });
    assert_eq!(editor.file_options(), options);
    assert_eq!(editor.file_state().unwrap().meta, meta);
    assert_eq!(editor.file_state().unwrap().path.to_str(), Some("argument"));
    assert!(editor.readonly());
    assert!(
        editor
            .message()
            .is_some_and(|message| message.contains("往復変換"))
    );
    assert_eq!(editor.buffer().text(), "Z\nnext\nlast\nend");
}
