use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, OptionValue, RequestId};
use std::rc::Rc;

fn editor() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.set_time(1000);
    editor.arm_startup_argument("argument".into());
    editor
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
fn request(effects: &[Effect]) -> RequestId {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, path } if path.to_str() == Some("argument") => {
                Some(*request)
            }
            _ => None,
        })
        .expect("prepared substitution must load the argument")
}
fn apply(command: &str) -> Editor {
    let mut editor = editor();
    let effects = editor.execute_script_ex(command);
    let request = request(&effects);
    assert_eq!(editor.buffer().text(), "");
    assert!(editor.command_is_pending());
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    for _ in 0..8 {
        if !editor.command_is_pending() {
            break;
        }
        editor.handle(Event::ContinueInput);
    }
    assert!(!editor.command_is_pending());
    editor
}
#[test]
fn prepared_substitution_waits_before_the_bar_continuation() {
    let mut editor = editor();
    let effects = editor.execute_script_ex("s/^/Z/ | set ic");
    let request = request(&effects);
    assert_eq!(editor.buffer().text(), "");
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().text(), "Z\nnext\nlast\nend");
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
}
#[test]
fn undo_only_restores_the_saved_first_line() {
    let editor = apply("s/^/Z/ | normal! u");
    assert_eq!(editor.buffer().text(), "\nnext\nlast\nend");
    assert!(!editor.is_modified());
}
#[test]
fn a_split_replacement_undo_restores_the_loaded_original_line() {
    let editor = apply(r"s/^/Z\rY/ | normal! u");
    assert_eq!(editor.buffer().text(), "abc\nnext\nlast\nend");
    assert!(!editor.is_modified());
}
#[test]
fn an_empty_replacement_still_performs_the_first_native_line_operation() {
    let editor = apply("s/^//");
    assert_eq!(editor.buffer().text(), "\nnext\nlast\nend");
    assert!(editor.is_modified());
}
#[test]
fn count_only_keeps_the_argument_unread_and_does_not_create_undo() {
    let mut editor = editor();
    let effects = editor.execute_script_ex("s/^/Z/n");
    assert!(!effects.iter().any(|e| matches!(
        e,
        Effect::LoadFile { .. } | Effect::LoadFileConfigured { .. }
    )));
    assert!(editor.buffer().is_empty_buffer());
    assert_eq!(editor.buffer().version(), 0);
    assert_eq!(editor.buffer().undo_sequence(), 0);
}
#[test]
fn a_suppressed_nonmatch_keeps_the_argument_unread_and_does_not_create_undo() {
    let mut editor = editor();
    let effects = editor.execute_script_ex("s/x/Z/e");
    assert!(!effects.iter().any(|e| matches!(
        e,
        Effect::LoadFile { .. } | Effect::LoadFileConfigured { .. }
    )));
    assert!(editor.buffer().is_empty_buffer());
    assert_eq!(editor.buffer().version(), 0);
    assert_eq!(editor.buffer().undo_sequence(), 0);
}

#[test]
fn a_loaded_argument_roundtrip_warning_survives_the_prepared_substitution() {
    let mut editor = editor();
    let effects = editor.execute_script_ex("s/^/Z/");
    let request = request(&effects);
    let mut loaded = argument();
    loaded.roundtrip_warning = true;
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded),
    });
    assert_eq!(editor.buffer().text(), "Z\nnext\nlast\nend");
    assert!(
        editor
            .message()
            .is_some_and(|message| message.contains("往復変換"))
    );
}

#[test]
fn cancellation_discards_the_prepared_substitution_and_its_ex_tail() {
    let mut editor = editor();
    let effects = editor.execute_script_ex("s/^/Z/ | set ic");
    let request = request(&effects);
    editor.cancel_startup_argument();
    editor.handle(Event::Interrupt);
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().text(), "");
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
    assert!(!editor.command_is_pending());
}

#[test]
fn argument_failure_preserves_the_name_and_cancels_the_ex_tail() {
    let mut editor = editor();
    let effects = editor.execute_script_ex("s/^/Z/ | set ic");
    let request = request(&effects);
    editor.handle(Event::FileLoaded {
        request,
        result: Err(rv_core::IoError("argument failed".into())),
    });
    assert_eq!(editor.buffer().text(), "");
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.message(), Some("argument failed"));
    assert!(!editor.command_is_pending());
    assert!(editor.open_startup_file("argument".into(), None).is_empty());
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().text(), "");
}

#[test]
fn a_completed_substitution_ignores_a_duplicate_load_response() {
    let mut editor = editor();
    let effects = editor.execute_script_ex("s/^/Z/");
    let request = request(&effects);
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    let version = editor.buffer().version();
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(argument()),
    });
    assert_eq!(editor.buffer().text(), "Z\nnext\nlast\nend");
    assert_eq!(editor.buffer().version(), version);
}

#[test]
fn a_split_substitution_leaves_the_cursor_on_its_final_inserted_line() {
    let editor = apply(r"s/^/Z\rY/");
    assert_eq!(
        editor.window(editor.active_window_id()).unwrap().cursor(),
        rv_core::Pos { line: 1, byte: 0 }
    );
}

#[test]
fn prepared_substitutions_set_native_change_and_operation_marks() {
    for (command, last) in [("s/^/Z/", 0), (r"s/^/Z\rY/", 1), ("s/^//", 0)] {
        let editor = apply(command);
        assert_eq!(editor.mark('.'), Some(rv_core::Pos::default()));
        assert_eq!(editor.mark('['), Some(rv_core::Pos::default()));
        assert_eq!(
            editor.mark(']'),
            Some(rv_core::Pos {
                line: last,
                byte: 0
            })
        );
    }
}

#[test]
fn multiple_prefix_rows_keep_the_prepared_tail_and_final_cursor() {
    let editor = apply(r"s/^/A\rB\rC/");
    assert_eq!(editor.buffer().text(), "A\nB\nC\nnext\nlast\nend");
    assert_eq!(
        editor.window(editor.active_window_id()).unwrap().cursor(),
        rv_core::Pos { line: 2, byte: 0 }
    );
    assert_eq!(editor.mark(']'), Some(rv_core::Pos { line: 2, byte: 0 }));
    assert_eq!(editor.buffer().undo_sequence(), 1);
}

#[test]
fn undoing_multiple_prefix_rows_restores_the_original_argument() {
    let editor = apply(r"s/^/A\rB\rC/ | normal! u");
    assert_eq!(editor.buffer().text(), "abc\nnext\nlast\nend");
    assert_eq!(
        editor.window(editor.active_window_id()).unwrap().cursor(),
        rv_core::Pos::default()
    );
    assert!(!editor.is_modified());
}

#[test]
fn startup_multiline_plans_keep_native_marks_and_undo_ranges() {
    for pattern in [r"\_.*", r"\_s*", r"\n\?"] {
        for (replacement, expected, undo, last) in [
            ("Z", "Z\nnext\nlast\nend", "\nnext\nlast\nend", 0),
            (r"Z\rY", "Z\nY\nnext\nlast\nend", "abc\nnext\nlast\nend", 1),
        ] {
            let mut editor = apply(&format!("s/{pattern}/{replacement}/"));
            assert_eq!(editor.buffer().text(), expected);
            assert_eq!(editor.cursor(), (last, 0));
            assert_eq!(editor.mark('.'), Some(rv_core::Pos::default()));
            assert_eq!(editor.mark('['), Some(rv_core::Pos::default()));
            assert_eq!(
                editor.mark(']'),
                Some(rv_core::Pos {
                    line: last,
                    byte: 0
                })
            );
            editor.execute_script_ex("normal! u");
            for _ in 0..16 {
                if !editor.command_is_pending() {
                    break;
                }
                editor.handle(Event::ContinueInput);
            }
            assert_eq!(editor.buffer().text(), undo);
            assert!(!editor.is_modified());
            assert_eq!(editor.cursor(), (0, 0));
            for mark in ['.', '[', ']'] {
                assert_eq!(editor.mark(mark), Some(rv_core::Pos::default()));
            }
        }
    }
}

#[test]
fn startup_multiline_cancellation_or_failure_drops_the_tail_and_late_response() {
    for fail in [false, true] {
        for command in [r"s/\_s*/Z/ | set ic", r"s/\_s*/Z\rY/ | set ic"] {
            let mut editor = editor();
            let effects = editor.execute_script_ex(command);
            let request = request(&effects);
            if fail {
                editor.handle(Event::FileLoaded {
                    request,
                    result: Err(rv_core::IoError("argument failed".into())),
                });
                assert_eq!(editor.message(), Some("argument failed"));
                assert!(editor.open_startup_file("argument".into(), None).is_empty());
            } else {
                editor.cancel_startup_argument();
                editor.handle(Event::Interrupt);
            }
            editor.handle(Event::FileLoaded {
                request,
                result: Ok(argument()),
            });
            assert_eq!(editor.buffer().text(), "");
            assert_eq!(editor.buffer().version(), 0);
            assert_eq!(editor.buffer().undo_sequence(), 1);
            assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
            assert!(!editor.command_is_pending());
        }
    }
}
