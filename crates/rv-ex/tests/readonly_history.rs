use rv_core::{FileMeta, SavedMeta};
use rv_engine::{Editor, Effect, Event, FileCommand, Key, OptionValue, RequestId};
use std::rc::Rc;
fn saved() -> Editor {
    let mut editor =
        Editor::with_text("abcdef\nnext".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    for key in "xxx".chars() {
        editor.handle(Event::Key(Key::Char(key)));
    }
    let effects = editor
        .execute_file_command(FileCommand::Write {
            path: Some("saved".into()),
            force: false,
            quit: false,
        })
        .unwrap();
    let Effect::SaveFile {
        request, snapshot, ..
    } = &effects[0]
    else {
        panic!("save")
    };
    editor.handle(Event::FileSaved {
        request: *request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            version: snapshot.version(),
            meta: FileMeta {
                modified: None,
                len: snapshot.len_bytes() as u64 + 1,
            },
        }),
    });
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    assert!(!editor.is_modified());
    editor
}
fn warning(effects: Vec<Effect>) -> RequestId {
    effects
        .into_iter()
        .find_map(|e| match e {
            Effect::WarnReadonly { request } => Some(request),
            _ => None,
        })
        .expect("readonly warning")
}
#[test]
fn undo_warns_before_replaying_a_saved_change() {
    for interrupted in [false, true] {
        let mut e = saved();
        let request = warning(e.execute_ex("undo"));
        assert_eq!(e.buffer().text(), "def\nnext");
        assert_eq!(e.buffer().undo_sequence(), 3);
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted,
        });
        assert_eq!(e.buffer().text(), "cdef\nnext");
        assert_eq!(e.buffer().undo_sequence(), 2);
        assert_eq!(e.buffer().latest_undo_sequence(), 3);
        assert!(e.is_modified());
    }
}
#[test]
fn numeric_history_keeps_the_bar_tail_behind_its_warning() {
    for (command, completed) in [
        ("earlier 9|normal! x", "bcdef\nnext"),
        ("undo|normal! x", "def\nnext"),
    ] {
        for interrupted in [false, true] {
            let mut e = saved();
            let request = warning(e.execute_ex(command));
            assert_eq!(e.buffer().text(), "def\nnext");
            e.handle(Event::ReadonlyWarningDone {
                request,
                interrupted,
            });
            assert_eq!(
                e.buffer().text(),
                if interrupted { "cdef\nnext" } else { completed }
            );
            assert_eq!(e.buffer().undo_sequence(), if interrupted { 2 } else { 4 });
            assert!(e.message_acknowledgement().is_some());
            e.handle(Event::Key(Key::Enter));
            assert!(!e.command_is_pending());
            e.handle(Event::ReadonlyWarningDone {
                request,
                interrupted: false,
            });
            assert_eq!(
                e.buffer().text(),
                if interrupted { "cdef\nnext" } else { completed }
            );
        }
    }
}

#[test]
fn interrupted_bar_history_preserves_the_previous_colon_register() {
    for base in ["undo", "earlier 9"] {
        for tail in ["", "|normal! x"] {
            for interrupted in [false, true] {
                let mut editor = saved();
                for c in ":set ro\r".chars() {
                    editor.handle(Event::Key(if c == '\r' {
                        Key::Enter
                    } else {
                        Key::Char(c)
                    }));
                }
                let command = format!("{base}{tail}");
                let mut effects = Vec::new();
                for c in format!(":{command}\r").chars() {
                    effects.extend(editor.handle(Event::Key(if c == '\r' {
                        Key::Enter
                    } else {
                        Key::Char(c)
                    })));
                }
                let request = warning(effects);
                editor.handle(Event::ReadonlyWarningDone {
                    request,
                    interrupted,
                });
                assert_eq!(
                    editor
                        .register(rv_engine::RegisterName::new(':').unwrap())
                        .unwrap()
                        .text
                        .as_str(),
                    if interrupted && !tail.is_empty() {
                        "set ro"
                    } else {
                        &command
                    },
                    "{command}: interrupted={interrupted}"
                );
            }
        }
    }
}

#[test]
fn file_history_warns_before_undo_and_interrupts_after_one_header() {
    for interrupted in [false, true] {
        let mut editor = saved();
        let request = warning(editor.execute_ex("earlier 1f"));
        assert_eq!(editor.buffer().text(), "def\nnext");
        assert_eq!(editor.buffer().undo_sequence(), 3);
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted,
        });
        assert_eq!(
            editor.buffer().text(),
            if interrupted {
                "cdef\nnext"
            } else {
                "abcdef\nnext"
            }
        );
        assert_eq!(
            editor.buffer().undo_sequence(),
            if interrupted { 2 } else { 0 }
        );
        assert!(editor.is_modified());
    }
}

#[test]
fn missing_file_redo_does_not_consume_the_readonly_warning() {
    let mut editor = saved();
    assert!(
        !editor
            .execute_ex("later 1f")
            .iter()
            .any(|effect| matches!(effect, Effect::WarnReadonly { .. }))
    );
    assert_eq!(editor.buffer().text(), "def\nnext");
    let request = warning(editor.execute_ex("earlier 0f"));
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    assert_eq!(editor.buffer().text(), "def\nnext");
    assert!(!editor.is_modified());
    assert!(
        !editor
            .execute_ex("earlier 1f")
            .iter()
            .any(|effect| matches!(effect, Effect::WarnReadonly { .. }))
    );
    assert_eq!(editor.buffer().text(), "abcdef\nnext");
}

#[test]
fn time_history_warns_before_replaying_the_first_interrupted_header() {
    for interrupted in [false, true] {
        let mut editor = saved();
        editor.set_time(1000);
        let request = warning(editor.execute_ex("earlier 1s"));
        assert_eq!(editor.buffer().text(), "def\nnext");
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted,
        });
        assert_eq!(
            editor.buffer().text(),
            if interrupted {
                "cdef\nnext"
            } else {
                "abcdef\nnext"
            }
        );
        assert_eq!(
            editor.buffer().undo_sequence(),
            if interrupted { 2 } else { 0 }
        );
    }
}

#[test]
fn absent_time_destination_keeps_the_warning_for_a_later_undo() {
    let mut editor = saved();
    editor.set_time(1000);
    assert!(
        !editor
            .execute_ex("earlier 0s")
            .iter()
            .any(|effect| matches!(effect, Effect::WarnReadonly { .. }))
    );
    assert_eq!(editor.buffer().text(), "def\nnext");
    let request = warning(editor.execute_ex("earlier 1s"));
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    assert_eq!(editor.buffer().text(), "abcdef\nnext");
}

#[test]
fn absolute_undo_holds_the_target_and_reports_the_interrupted_header() {
    for interrupted in [false, true] {
        let mut e = saved();
        e.set_time(0);
        let request = warning(e.execute_ex("undo 0"));
        assert_eq!(e.buffer().text(), "def\nnext");
        assert_eq!(e.buffer().undo_sequence(), 3);
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted,
        });
        assert_eq!(
            e.buffer().text(),
            if interrupted {
                "cdef\nnext"
            } else {
                "abcdef\nnext"
            }
        );
        assert_eq!(e.buffer().undo_sequence(), if interrupted { 2 } else { 0 });
        assert_eq!(
            e.message(),
            Some(if interrupted {
                "1 change; after #2  0 seconds ago"
            } else {
                "3 changes; before #1  0 seconds ago"
            })
        );
        assert!(e.message_acknowledgement().is_some());
        e.handle(Event::Key(Key::Enter));
        assert!(!e.command_is_pending());
    }
}
