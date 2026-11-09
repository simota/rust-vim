use rv_engine::{
    Editor, Effect, Event, Key, Mode, OptionTarget, OptionValue, QueuedKey, RequestId,
};

fn editor() -> Editor {
    let mut editor = Editor::with_text("abc\nnext".into());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    editor
}
fn keys(editor: &mut Editor, text: &str) -> Vec<Effect> {
    editor.handle(Event::Input(
        text.chars()
            .map(|c| {
                QueuedKey::typed(match c {
                    '\x1b' => Key::Escape,
                    c => Key::Char(c),
                })
            })
            .collect(),
    ))
}
fn warning(effects: &[Effect]) -> RequestId {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::WarnReadonly { request } => Some(*request),
            _ => None,
        })
        .expect("a readonly edit must suspend before changing state")
}
#[test]
fn deletion_records_registers_but_waits_before_text_and_undo_change() {
    let mut e = editor();
    let mut registers = e.registers();
    registers.insert("\"".into(), ["a".into(), "v".into()]);
    registers.insert("-".into(), ["a".into(), "v".into()]);
    let version = e.buffer().version();
    let request = warning(&keys(&mut e, "xx"));
    assert_eq!(e.buffer().text(), "abc\nnext");
    assert_eq!(e.buffer().version(), version);
    assert_eq!(e.buffer().undo_sequence(), 0);
    assert_eq!(e.registers(), registers);
    assert!(
        !e.handle(Event::ContinueInput)
            .contains(&Effect::ContinueInput)
    );
    assert_eq!(e.buffer().text(), "abc\nnext");
    e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    assert_eq!(e.buffer().text(), "c\nnext");
    assert_eq!(e.queued_keys().count(), 0);
}
#[test]
fn interrupted_warning_cancels_all_queued_edits_and_stale_completion() {
    for (command, undo_sequence) in [("xxx", 1), ("iX\x1bx", 0), ("oX\x1bx", 1), ("uix\x1b", 0)] {
        let mut e = editor();
        let mut registers = e.registers();
        if command.starts_with('x') {
            registers.insert("\"".into(), ["a".into(), "v".into()]);
            registers.insert("-".into(), ["a".into(), "v".into()]);
        }
        let request = warning(&keys(&mut e, command));
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: true,
        });
        assert_eq!(
            e.buffer().text(),
            if command.starts_with('o') {
                "abc\n\nnext"
            } else {
                "abc\nnext"
            },
            "{command:?}"
        );
        assert_eq!(e.registers(), registers);
        assert_eq!(e.buffer().undo_sequence(), undo_sequence);
        assert_eq!(e.mode(), Mode::Normal);
        assert_eq!(e.queued_keys().count(), 0);
        let interrupted_text = e.buffer().text();
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: false,
        });
        assert_eq!(e.buffer().text(), interrupted_text);
    }
}
#[test]
fn insert_entry_and_empty_undo_warn_without_a_text_change() {
    for command in ["i\x1b", "a\x1b", "I\x1b", "A\x1b", "u", "\x12", "g-"] {
        let mut e = editor();
        let request = warning(&keys(&mut e, command));
        assert_eq!(e.buffer().undo_sequence(), 0);
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: false,
        });
        assert!(!e.is_modified(), "{command:?}");
        assert_eq!(e.buffer().text(), "abc\nnext");
    }
}
#[test]
fn physical_interrupt_cancels_warning_before_completion() {
    let mut e = editor();
    let request = warning(&keys(&mut e, "xxx"));
    e.handle(Event::Key(Key::Char('\x03')));
    e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    assert_eq!(e.buffer().text(), "abc\nnext");
    assert_eq!(e.queued_keys().count(), 0);
}
#[test]
fn input_received_while_waiting_resumes_in_order() {
    let mut e = editor();
    let request = warning(&keys(&mut e, "x"));
    keys(&mut e, "iX\x1b");
    assert_eq!(e.buffer().text(), "abc\nnext");
    e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    assert_eq!(e.buffer().text(), "Xbc\nnext");
}
#[test]
fn warning_is_once_until_local_readonly_is_set_again() {
    let mut e = editor();
    let request = warning(&keys(&mut e, "i\x1b"));
    e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    assert!(keys(&mut e, "i\x1b").is_empty());
    e.set_option_with_target("ro", OptionValue::Bool(true), OptionTarget::Global)
        .unwrap();
    assert!(keys(&mut e, "i\x1b").is_empty());
    e.set_option_with_target("ro", OptionValue::Bool(true), OptionTarget::Local)
        .unwrap();
    warning(&keys(&mut e, "i\x1b"));
}
#[test]
fn stale_token_does_not_resume_a_new_warning() {
    let mut e = editor();
    let first = warning(&keys(&mut e, "x"));
    e.handle(Event::ReadonlyWarningDone {
        request: first,
        interrupted: true,
    });
    e.set_option("ro", OptionValue::Bool(true)).unwrap();
    let second = warning(&keys(&mut e, "x"));
    assert_ne!(first, second);
    e.handle(Event::ReadonlyWarningDone {
        request: first,
        interrupted: false,
    });
    assert_eq!(e.buffer().text(), "abc\nnext");
    e.handle(Event::ReadonlyWarningDone {
        request: second,
        interrupted: false,
    });
    assert_eq!(e.buffer().text(), "bc\nnext");
}
#[test]
fn modified_buffers_yanks_and_failed_empty_deletion_do_not_wait() {
    let mut e = editor();
    assert!(keys(&mut e, "yy").is_empty());
    let mut empty = Editor::default();
    empty.set_option("ro", OptionValue::Bool(true)).unwrap();
    assert!(keys(&mut empty, "x").is_empty());
    e.set_option("ro", OptionValue::Bool(false)).unwrap();
    keys(&mut e, "x");
    e.set_option("ro", OptionValue::Bool(true)).unwrap();
    assert!(keys(&mut e, "x").is_empty());
    assert_eq!(e.buffer().text(), "c\nnext");
}

#[test]
fn mapped_and_normal_commands_keep_their_continuation_behind_the_warning() {
    for mapped in [false, true] {
        for interrupted in [false, true] {
            let mut e = editor();
            let effects = if mapped {
                e.set_mapping(
                    &[rv_engine::MappingMode::Normal],
                    vec![Key::Char('Q')],
                    vec![Key::Char('x'); 3],
                    false,
                )
                .unwrap();
                keys(&mut e, "Q")
            } else {
                e.execute_normal("xxx", None, false, "").unwrap();
                e.handle(Event::ContinueInput)
            };
            let request = warning(&effects);
            assert_eq!(e.buffer().text(), "abc\nnext");
            e.handle(Event::ReadonlyWarningDone {
                request,
                interrupted,
            });
            assert_eq!(
                e.buffer().text(),
                if interrupted { "abc\nnext" } else { "\nnext" }
            );
            assert!(!e.command_is_pending());
        }
    }
}

#[test]
fn successful_reload_resets_the_once_state() {
    let mut e = editor();
    let request = warning(&keys(&mut e, "i\x1b"));
    e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    let effects = e.open_file("readonly".into());
    let Effect::LoadFile { request, .. } = effects[0] else {
        panic!("load request")
    };
    e.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            readonly: true,
            text: "abc\nnext".into(),
            options: rv_core::FileOptions::default(),
            roundtrip_warning: false,
            recovery: None,
            meta: None,
        }),
    });
    warning(&keys(&mut e, "i\x1b"));
}

#[test]
fn interrupted_warning_consumes_once_state_without_modification() {
    let mut e = editor();
    let request = warning(&keys(&mut e, "x"));
    e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    assert!(keys(&mut e, "x").is_empty());
    assert_eq!(e.buffer().text(), "bc\nnext");
}

#[test]
fn silent_mapping_waits_for_one_warning_without_a_later_duplicate() {
    let mut e = editor();
    e.set_mapping_with_options(
        &[rv_engine::MappingMode::Normal],
        vec![Key::Char('Q')],
        vec![Key::Char('i'), Key::Escape],
        rv_engine::MappingOptions {
            silent: true,
            ..Default::default()
        },
    )
    .unwrap();
    let request = warning(&keys(&mut e, "Q"));
    assert_eq!(e.buffer().text(), "abc\nnext");
    assert!(
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: false,
        })
        .is_empty()
    );
    assert_eq!(e.buffer().text(), "abc\nnext");
    assert!(keys(&mut e, "i\x1b").is_empty());
    assert!(!e.command_is_pending());
}

#[test]
fn readonly_warning_remains_visible_through_following_normal_commands() {
    let mut e = editor();
    let request = warning(&keys(&mut e, "x"));
    e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    keys(&mut e, "yy");
    assert_eq!(e.message(), Some("W10: Warning: Changing a readonly file"));
}

#[test]
fn interrupt_preserves_warning_and_returns_cursor_to_text() {
    for physical in [false, true] {
        let mut e = editor();
        let request = warning(&keys(&mut e, "xxx"));
        if physical {
            e.handle(Event::Key(Key::Char('\x03')));
        } else {
            e.handle(Event::ReadonlyWarningDone {
                request,
                interrupted: true,
            });
        }
        assert_eq!(e.message(), Some("W10: Warning: Changing a readonly file"));
        assert!(e.message_keeps_text_cursor());
        assert_eq!(e.buffer().text(), "abc\nnext");
        assert_eq!(e.queued_keys().count(), 0);
    }
}

#[test]
fn interrupted_entry_keeps_native_undo_header_and_opened_line() {
    for (command, sequence) in [
        ("x", 1),
        ("o", 1),
        ("O", 1),
        ("i", 0),
        ("a", 0),
        ("I", 0),
        ("A", 0),
        ("u", 0),
        ("\x12", 0),
        ("g-", 0),
    ] {
        let mut e = editor();
        let version = e.buffer().version();
        let request = warning(&keys(&mut e, command));
        assert_eq!(e.buffer().undo_sequence(), 0);
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: true,
        });
        assert_eq!(e.buffer().undo_sequence(), sequence, "{command}");
        assert_eq!(e.buffer().latest_undo_sequence(), sequence);
        let expected = match command {
            "o" => "abc\n\nnext",
            "O" => "\nabc\nnext",
            _ => "abc\nnext",
        };
        let changed = matches!(command, "o" | "O");
        assert_eq!(e.buffer().version() == version, !changed);
        assert_eq!(e.buffer().text(), expected);
        assert_eq!(e.is_modified(), changed);
        if changed {
            assert_eq!(
                e.mark('.'),
                Some(rv_core::Pos {
                    line: usize::from(command == "o"),
                    byte: 0,
                })
            );
        }
        if sequence == 1 {
            keys(&mut e, "u");
            assert_eq!(e.buffer().undo_sequence(), 0);
            assert_eq!(e.buffer().text(), "abc\nnext");
            keys(&mut e, "\x12");
            assert_eq!(e.buffer().undo_sequence(), 1);
            assert_eq!(e.buffer().text(), expected);
            assert_eq!(e.is_modified(), changed);
        }
    }
}

#[test]
fn interrupted_delete_keeps_native_registers_and_exclusive_operation_end() {
    let mut e = editor();
    let request = warning(&keys(&mut e, "x"));
    {
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: true,
        });
        assert_eq!(e.registers()["\""], ["a", "v"]);
        assert_eq!(e.registers()["-"], ["a", "v"]);
        assert_eq!(e.mark('['), Some(rv_core::Pos { line: 0, byte: 0 }));
        assert_eq!(e.mark(']'), Some(rv_core::Pos { line: 0, byte: 1 }));
        assert_eq!(e.buffer().text(), "abc\nnext");
    }
}
