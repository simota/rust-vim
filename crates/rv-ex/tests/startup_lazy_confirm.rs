use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use std::rc::Rc;

fn editor() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.arm_startup_argument("argument".into());
    editor
}
#[test]
fn accepting_a_startup_confirmation_waits_for_argument_loading_before_its_tail() {
    for answer in ['y', 'a', 'l'] {
        let mut editor = editor();
        let initial = editor.execute_script_ex("s/^/Z/c | set ic");
        assert!(!initial.iter().any(|effect| matches!(
            effect,
            Effect::LoadFile { .. } | Effect::LoadFileConfigured { .. }
        )));
        assert!(editor.substitution_is_waiting());
        let mut effects = editor.handle(Event::Key(Key::Char(answer)));
        for _ in 0..16 {
            if effects.iter().any(|effect| {
                matches!(
                    effect,
                    Effect::LoadFile { .. } | Effect::LoadFileConfigured { .. }
                )
            }) || !editor.command_is_pending()
            {
                break;
            }
            effects.extend(editor.handle(Event::ContinueInput));
        }
        assert!(
            effects.iter().any(|effect| matches!(
                effect,
                Effect::LoadFile { .. } | Effect::LoadFileConfigured { .. }
            )),
            "{answer}"
        );
        assert_eq!(editor.buffer().text(), "");
        assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
        assert!(editor.command_is_pending());
    }
}
#[test]
fn declining_or_quitting_a_startup_confirmation_keeps_the_argument_unread() {
    for answer in ['n', 'q'] {
        let mut editor = editor();
        editor.execute_script_ex("s/^/Z/c | set ic");
        let mut effects = editor.handle(Event::Key(Key::Char(answer)));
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
        assert_eq!(editor.buffer().version(), 0);
        assert_eq!(editor.buffer().undo_sequence(), 0);
        assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
        assert!(!editor.command_is_pending());
    }
}

fn argument() -> rv_core::Loaded {
    rv_core::Loaded {
        text: "abc\nnext\nlast\nend".into(),
        options: rv_core::FileOptions::default(),
        readonly: false,
        recovery: None,
        roundtrip_warning: false,
        meta: Some(rv_core::FileMeta {
            len: 18,
            modified: None,
        }),
    }
}
fn apply(answer: char, replacement: &str) -> Editor {
    let mut editor = editor();
    editor.execute_script_ex(&format!("s/^/{replacement}/c | set ic"));
    let mut effects = editor.handle(Event::Key(Key::Char(answer)));
    let mut request = None;
    for _ in 0..16 {
        request = effects.iter().find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        });
        if request.is_some() {
            break;
        }
        effects.extend(editor.handle(Event::ContinueInput));
    }
    let request = request.expect("accepted startup substitution requests the argument");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    for _ in 0..16 {
        if !editor.command_is_pending() {
            break;
        }
        editor.handle(Event::ContinueInput);
    }
    assert!(!editor.command_is_pending());
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
    editor
}
#[test]
fn accepted_confirmations_keep_the_loaded_tail_and_resume_their_original_ex() {
    for answer in ['y', 'a', 'l'] {
        let editor = apply(answer, "Z");
        assert_eq!(editor.buffer().text(), "Z\nnext\nlast\nend");
        assert_eq!(editor.cursor(), (0, 0));
        assert_eq!(editor.mark('.'), Some(rv_core::Pos::default()));
        assert_eq!(editor.mark('['), Some(rv_core::Pos::default()));
        assert_eq!(editor.mark(']'), Some(rv_core::Pos::default()));
    }
}
#[test]
fn a_confirmed_split_uses_the_native_cursor_and_change_mark() {
    let editor = apply('y', r"Z\rY");
    assert_eq!(editor.buffer().text(), "Z\nY\nnext\nlast\nend");
    assert_eq!(editor.cursor(), (1, 0));
    assert_eq!(editor.mark('.'), Some(rv_core::Pos { line: 1, byte: 0 }));
    assert_eq!(editor.mark('['), Some(rv_core::Pos::default()));
    assert_eq!(editor.mark(']'), Some(rv_core::Pos { line: 1, byte: 0 }));
}
#[test]
fn confirmed_plain_and_split_substitutions_keep_their_native_undo_ranges() {
    for (replacement, expected) in [
        ("Z", "\nnext\nlast\nend"),
        (r"Z\rY", "abc\nnext\nlast\nend"),
    ] {
        let mut editor = apply('y', replacement);
        editor.execute_script_ex("normal! u");
        for _ in 0..16 {
            if !editor.command_is_pending() {
                break;
            }
            editor.handle(Event::ContinueInput);
        }
        assert_eq!(editor.buffer().text(), expected);
        assert!(!editor.is_modified());
    }
}

fn accepted_request(editor: &mut Editor) -> rv_engine::RequestId {
    accepted_command(editor, "s/^/Z/c | set ic")
}

fn accepted_command(editor: &mut Editor, command: &str) -> rv_engine::RequestId {
    editor.execute_script_ex(command);
    let mut effects = editor.handle(Event::Key(Key::Char('y')));
    for _ in 0..16 {
        if let Some(request) = effects.iter().find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        }) {
            return request;
        }
        effects.extend(editor.handle(Event::ContinueInput));
    }
    panic!("accepted confirmation must request its argument");
}

#[test]
fn cancelling_an_accepted_confirmation_discards_its_tail_and_late_response() {
    let mut editor = editor();
    let request = accepted_request(&mut editor);
    editor.cancel_startup_argument();
    editor.handle(Event::Interrupt);
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().text(), "");
    // PreparedLineUndo reserves the header before issuing I/O.
    assert_eq!(editor.buffer().undo_sequence(), 1);
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
    assert!(!editor.command_is_pending());
    assert!(!editor.substitution_is_waiting());
}

#[test]
fn a_failed_confirmation_load_keeps_the_name_and_discards_its_tail() {
    let mut editor = editor();
    let request = accepted_request(&mut editor);
    editor.handle(Event::FileLoaded {
        request,
        result: Err(rv_core::IoError("argument failed".into())),
    });
    assert_eq!(editor.buffer().text(), "");
    // PreparedLineUndo reserves the header before issuing I/O.
    assert_eq!(editor.buffer().undo_sequence(), 1);
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.message(), Some("argument failed"));
    assert!(!editor.command_is_pending());
    assert!(!editor.substitution_is_waiting());
    assert!(editor.open_startup_file("argument".into(), None).is_empty());
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().text(), "");
}

#[test]
fn a_completed_confirmation_ignores_duplicate_load_responses() {
    let mut editor = editor();
    let request = accepted_request(&mut editor);
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    let version = editor.buffer().version();
    let sequence = editor.buffer().undo_sequence();
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().text(), "Z\nnext\nlast\nend");
    assert_eq!(editor.buffer().version(), version);
    assert_eq!(editor.buffer().undo_sequence(), sequence);
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
    assert!(!editor.command_is_pending());
}

#[test]
fn confirmation_preserves_loaded_file_state_and_warning_priority() {
    for (recover, tail) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut editor = editor();
        let request = accepted_command(
            &mut editor,
            if tail { "s/^/Z/c | set ic" } else { "s/^/Z/c" },
        );
        let mut loaded = argument();
        loaded.options.format = rv_core::FileFormat::Dos;
        loaded.options.encoding = rv_core::Encoding::Latin1;
        loaded.options.bom = true;
        loaded.options.endofline = false;
        loaded.readonly = true;
        loaded.roundtrip_warning = true;
        if recover {
            loaded.recovery = Some(rv_core::RecoveryInfo {
                backup: "recovery-journal".into(),
                expected: loaded.meta.clone().unwrap(),
            });
        }
        let options = loaded.options.clone();
        let meta = loaded.meta.clone();
        let recovery = loaded.recovery.clone();
        let effects = editor.handle(Event::FileLoaded {
            request,
            result: Ok(loaded),
        });
        assert_eq!(editor.buffer().text(), "Z\nnext\nlast\nend");
        assert_eq!(editor.file_options(), options);
        let file = editor.file_state().unwrap();
        assert_eq!(file.path.to_str(), Some("argument"));
        assert_eq!(file.meta, meta);
        assert_eq!(file.recovery, recovery);
        assert!(file.roundtrip_warning);
        assert!(editor.readonly());
        assert_eq!(effects, vec![Effect::WarnReadonly { request }]);
        assert!(editor.command_is_pending());
        assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: false,
        });
        if tail {
            assert_eq!(editor.message(), None);
        } else {
            assert!(
                editor
                    .message()
                    .is_some_and(|message| message.contains(if recover {
                        "未完了の保存"
                    } else {
                        "往復変換"
                    }))
            );
        }
        assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(tail)));
        assert!(!editor.command_is_pending());
    }
}

#[test]
fn invalid_startup_answers_keep_the_question_and_argument_pending() {
    let mut editor = editor();
    editor.execute_script_ex("s/^/Z/c | set ic");
    for key in [Key::Char('x'), Key::Enter] {
        let effects = editor.handle(Event::Key(key));
        assert!(!effects.iter().any(|effect| matches!(
            effect,
            Effect::LoadFile { .. } | Effect::LoadFileConfigured { .. }
        )));
        assert!(editor.substitution_is_waiting());
        assert_eq!(editor.buffer().version(), 0);
        assert_eq!(editor.buffer().undo_sequence(), 0);
        assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
    }
    let mut effects = editor.handle(Event::Key(Key::Char('y')));
    let mut request = None;
    for _ in 0..16 {
        request = effects.iter().find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        });
        if request.is_some() {
            break;
        }
        effects.extend(editor.handle(Event::ContinueInput));
    }
    editor.handle(Event::FileLoaded {
        request: request.expect("valid answer must load the argument"),
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().text(), "Z\nnext\nlast\nend");
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
    assert!(!editor.command_is_pending());
}

#[test]
fn newline_capable_patterns_do_not_research_the_loaded_argument() {
    for pattern in [r"\_.*", r"\_s*", r"\n\?"] {
        for (replacement, expected, last) in [
            ("Z", "Z\nnext\nlast\nend", 0),
            (r"Z\rY", "Z\nY\nnext\nlast\nend", 1),
        ] {
            let mut editor = editor();
            let request = accepted_command(
                &mut editor,
                &format!("s/{pattern}/{replacement}/c | set ic"),
            );
            assert_eq!(editor.buffer().text(), "");
            assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
            editor.handle(Event::FileLoaded {
                request,
                result: Ok(argument()),
            });
            assert_eq!(editor.buffer().text(), expected, "{pattern}/{replacement}");
            assert_eq!(editor.cursor(), (last, 0));
            assert_eq!(
                editor.mark('.'),
                Some(rv_core::Pos {
                    line: last,
                    byte: 0
                })
            );
            assert_eq!(editor.mark('['), Some(rv_core::Pos::default()));
            assert_eq!(
                editor.mark(']'),
                Some(rv_core::Pos {
                    line: last,
                    byte: 0
                })
            );
            assert!(editor.is_modified());
            assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
            assert!(!editor.command_is_pending());
            editor.execute_script_ex("normal! u");
            for _ in 0..16 {
                if !editor.command_is_pending() {
                    break;
                }
                editor.handle(Event::ContinueInput);
            }
            assert_eq!(
                editor.buffer().text(),
                if last == 0 {
                    "\nnext\nlast\nend"
                } else {
                    "abc\nnext\nlast\nend"
                }
            );
            assert!(!editor.is_modified());
            assert_eq!(editor.cursor(), (0, 0));
            for mark in ['.', '[', ']'] {
                assert_eq!(editor.mark(mark), Some(rv_core::Pos::default()));
            }
        }
    }
}

#[test]
fn confirmed_newline_deletion_uses_the_unread_empty_line() {
    for flags in ["c", "ce"] {
        let mut editor = editor();
        let request = accepted_command(&mut editor, &format!(r"s/\n//{flags} | set ic"));
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(argument()),
        });
        assert_eq!(editor.buffer().text(), "\nnext\nlast\nend");
        assert!(editor.is_modified());
        assert_eq!(editor.cursor(), (0, 0));
        for mark in ['.', '[', ']'] {
            assert_eq!(editor.mark(mark), Some(rv_core::Pos::default()));
        }
        assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
        assert!(!editor.command_is_pending());
    }
}

#[test]
fn optimized_join_and_count_only_leave_the_startup_argument_unread() {
    for flags in ["", "g", "n"] {
        let mut editor = editor();
        let effects = editor.execute_script_ex(&format!(r"s/\n//{flags}"));
        assert!(!effects.iter().any(|effect| matches!(
            effect,
            Effect::LoadFile { .. } | Effect::LoadFileConfigured { .. }
        )));
        assert!(!editor.substitution_is_waiting());
        assert_eq!(editor.buffer().version(), 0);
        assert_eq!(editor.buffer().undo_sequence(), 0);
        assert!(!editor.is_modified());
        assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
    }
}

#[test]
fn a_bar_disables_join_optimization_and_loads_before_its_tail() {
    for flags in ["", "g"] {
        let mut editor = editor();
        let effects = editor.execute_script_ex(&format!(r"s/\n//{flags} | set ic"));
        let request = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::LoadFile { request, .. } => Some(*request),
                _ => None,
            })
            .expect("nonoptimized newline deletion must load its argument");
        assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(argument()),
        });
        assert_eq!(editor.buffer().text(), "\nnext\nlast\nend");
        assert!(editor.is_modified());
        assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
    }
}

#[test]
fn confirmation_reports_the_original_startup_argument() {
    for (home, expected) in [
        (Some("/workspace"), "\"~/argument\" 4L, 18B"),
        (Some("/elsewhere"), "\"/workspace/argument\" 4L, 18B"),
        (None, "\"/workspace/argument\" 4L, 18B"),
    ] {
        let mut editor = editor();
        editor.set_home_directory(home.map(Into::into));
        editor.set_startup_file_report_name(Some("/workspace/argument".into()));
        let request = accepted_request(&mut editor);
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(argument()),
        });
        assert_eq!(editor.ex_filename('%').unwrap().to_str(), Some("argument"));
        assert_eq!(
            editor.take_startup_confirmation_read_report(),
            Some(rv_engine::StartupConfirmationReadReport::Existing(
                expected.into()
            ))
        );
    }
}
