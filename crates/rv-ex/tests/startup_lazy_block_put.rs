use rv_core::{FileMeta, FileOptions, Loaded, Pos};
use rv_engine::{Editor, Effect, Event, Register, RegisterKind, RegisterName};
use std::rc::Rc;

#[test]
fn a_startup_block_put_edits_loaded_rows_and_undo_restores_the_empty_buffer() {
    for (text, keys, expected, end) in [
        ("Z\nY", "p", "Z\nYnext\nlast\nend", Pos { line: 1, byte: 0 }),
        ("Z\nY", "P", "Z\nYnext\nlast\nend", Pos { line: 1, byte: 0 }),
        (
            "Z\nY",
            "2p",
            "ZZ\nYYnext\nlast\nend",
            Pos { line: 1, byte: 1 },
        ),
        (
            "Z\nY\nX",
            "p",
            "Z\nYnext\nXlast\nend",
            Pos { line: 2, byte: 0 },
        ),
        ("\nY", "p", "\nYnext\nlast\nend", Pos { line: 1, byte: 0 }),
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor.arm_startup_argument("argument".into());
        editor.set_register(
            RegisterName::new('a').unwrap(),
            Register {
                text: text.into(),
                kind: RegisterKind::Blockwise { width: 1 },
            },
        );
        let mut effects = editor.execute_script_ex(&format!("normal! \"a{keys}"));
        let mut request = None;
        for _ in 0..16 {
            request = effects.iter().find_map(|effect| match effect {
                Effect::LoadFile { request, .. } => Some(*request),
                _ => None,
            });
            if request.is_some() || !editor.command_is_pending() {
                break;
            }
            effects.extend(editor.handle(Event::ContinueInput));
        }
        let request = request.expect("a prepared block put must load the argument");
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
        assert_eq!(editor.buffer().text(), expected, "{text:?}/{keys}");
        assert_eq!(
            editor.window(editor.active_window_id()).unwrap().cursor(),
            Pos::default()
        );
        assert_eq!(editor.mark('.'), Some(Pos::default()));
        assert_eq!(editor.mark('['), Some(Pos::default()));
        assert_eq!(editor.mark(']'), Some(end));
        editor.execute_script_ex("normal! u");
        for _ in 0..16 {
            if !editor.command_is_pending() {
                break;
            }
            editor.handle(Event::ContinueInput);
        }
        assert_eq!(editor.buffer().text(), "", "{text:?}/{keys}");
        assert!(!editor.is_modified());
    }
}

#[test]
fn empty_and_tab_block_rows_follow_loaded_text_and_preserve_padding() {
    for (text, width, expected, end) in [
        ("", 1, "\nnext\nlast\nend", Pos::default()),
        (
            "\t\nY",
            8,
            "\t\nY       next\nlast\nend",
            Pos { line: 1, byte: 7 },
        ),
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor.arm_startup_argument("argument".into());
        editor.set_register(
            RegisterName::new('a').unwrap(),
            Register {
                text: text.into(),
                kind: RegisterKind::Blockwise { width },
            },
        );
        let effects = editor.execute_script_ex("normal! \"ap");
        let request = request_from(&mut editor, effects);
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(argument()),
        });
        assert_eq!(editor.buffer().text(), expected);
        assert_eq!(editor.mark(']'), Some(end));
        assert_eq!(editor.cursor(), (0, 0));
    }
}
#[test]
fn an_oversized_startup_block_put_does_not_load_the_argument() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.arm_startup_argument("argument".into());
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: "Z".into(),
            kind: RegisterKind::Blockwise { width: 3 },
        },
    );
    let mut effects = editor.execute_script_ex("normal! \"a999999999p");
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
    assert_eq!(editor.buffer().text(), "");
    assert!(editor.is_modified());
    assert_eq!(editor.buffer().undo_sequence(), 1);
    assert!(
        editor
            .message()
            .is_some_and(|message| message.contains("長すぎ"))
    );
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
fn request_from(editor: &mut Editor, mut effects: Vec<Effect>) -> rv_engine::RequestId {
    for _ in 0..16 {
        if let Some(request) = effects.iter().find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        }) {
            return request;
        }
        effects.extend(editor.handle(Event::ContinueInput));
    }
    panic!("block put did not request the argument");
}

fn pending_block() -> (Editor, rv_engine::RequestId) {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.arm_startup_argument("argument".into());
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: "Z\nY".into(),
            kind: RegisterKind::Blockwise { width: 1 },
        },
    );
    let effects = editor.execute_script_ex("normal! \"ap");
    let request = request_from(&mut editor, effects);
    (editor, request)
}
#[test]
fn a_pending_block_put_owns_its_register_and_ignores_duplicate_responses() {
    let (mut editor, request) = pending_block();
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: "other".into(),
            kind: RegisterKind::Charwise,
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
    assert_eq!(editor.buffer().text(), "Z\nYnext\nlast\nend");
    let version = editor.buffer().version();
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().version(), version);
}
#[test]
fn cancelling_a_block_put_discards_a_late_load() {
    let (mut editor, request) = pending_block();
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
fn a_failed_block_put_read_keeps_its_name_and_does_not_retry() {
    let (mut editor, request) = pending_block();
    editor.handle(Event::FileLoaded {
        request,
        result: Err(rv_core::IoError("block read failed".into())),
    });
    assert_eq!(editor.buffer().text(), "");
    assert_eq!(editor.message(), Some("block read failed"));
    assert!(!editor.command_is_pending());
    assert!(editor.open_startup_file("argument".into(), None).is_empty());
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().text(), "");
}

#[test]
fn a_pending_block_put_keeps_its_original_ambiwidth() {
    for (mode, changed, expected) in [
        ("single", "double", "· ·\nY     Y     next\nlast\nend"),
        ("double", "single", "··\nY     Y     next\nlast\nend"),
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor
            .set_option("ambiwidth", rv_engine::OptionValue::Str(mode.into()))
            .unwrap();
        editor.arm_startup_argument("argument".into());
        editor.set_register(
            RegisterName::new('a').unwrap(),
            Register {
                text: "·\nY".into(),
                kind: RegisterKind::Blockwise { width: 6 },
            },
        );
        let effects = editor.execute_script_ex("normal! \"a2p");
        let request = request_from(&mut editor, effects);
        editor
            .set_option("ambiwidth", rv_engine::OptionValue::Str(changed.into()))
            .unwrap();
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(argument()),
        });
        assert_eq!(editor.buffer().text(), expected, "{mode}");
        assert_eq!(
            editor.option("ambiwidth"),
            Some(&rv_engine::OptionValue::Str(changed.into()))
        );
    }
}
#[test]
fn a_block_put_preserves_file_options_and_recovery_takes_priority_over_roundtrip_warning() {
    let (mut editor, request) = pending_block();
    let mut loaded = argument();
    loaded.options.format = rv_core::FileFormat::Dos;
    loaded.options.bom = true;
    loaded.options.endofline = false;
    loaded.readonly = true;
    loaded.roundtrip_warning = true;
    let recovery = rv_core::RecoveryInfo {
        backup: "recovery-journal".into(),
        expected: loaded.meta.clone().unwrap(),
    };
    loaded.recovery = Some(recovery.clone());
    let options = loaded.options.clone();
    let meta = loaded.meta.clone();
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded),
    });
    assert_eq!(editor.buffer().text(), "Z\nYnext\nlast\nend");
    assert_eq!(editor.file_options(), options);
    let file = editor.file_state().unwrap();
    assert_eq!(file.meta, meta);
    assert_eq!(file.recovery, Some(recovery));
    assert!(file.roundtrip_warning);
    assert!(editor.readonly());
    assert!(
        editor
            .message()
            .is_some_and(|message| message.contains("未完了の保存"))
    );
}

#[test]
fn undo_block_put_marks_use_the_pre_read_save_range() {
    let (mut editor, request) = pending_block();
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    editor.execute_script_ex("normal! u");
    while editor.command_is_pending() {
        editor.handle(Event::ContinueInput);
    }
    assert_eq!(editor.buffer().text(), "");
    assert_eq!(editor.mark('['), Some(Pos::default()));
    assert_eq!(editor.mark(']'), Some(Pos { line: 1, byte: 0 }));
    assert_eq!(editor.mark('.'), Some(Pos { line: 1, byte: 0 }));
}
