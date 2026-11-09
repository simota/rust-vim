use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, FilterResult, Key, OptionValue, RequestId};
use std::{os::unix::process::ExitStatusExt, rc::Rc};
fn editor() -> Editor {
    let mut e =
        Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.set_option("ro", OptionValue::Bool(true)).unwrap();
    e
}
fn warning(effects: Vec<Effect>) -> RequestId {
    let [Effect::WarnReadonly { request }] = effects.as_slice() else {
        panic!("expected warning: {effects:?}")
    };
    *request
}
fn loaded() -> Loaded {
    Loaded {
        readonly: false,
        text: "added\nline".into(),
        options: FileOptions::default(),
        meta: Some(FileMeta {
            modified: None,
            len: 11,
        }),
        recovery: None,
        roundtrip_warning: false,
    }
}
#[test]
fn read_waits_before_reserving_undo_or_setting_the_alternate_file() {
    for interrupted in [false, true] {
        let mut e = editor();
        let request = warning(e.execute_ex("read other|normal! x"));
        assert_eq!(e.buffer().undo_sequence(), 0);
        assert_eq!(e.special_registers()["#"][0], "");
        let effects = e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted,
        });
        assert_eq!(e.buffer().undo_sequence(), 1);
        if interrupted {
            assert!(effects.is_empty());
            assert!(!e.is_modified());
            assert_eq!(e.special_registers()["#"][0], "");
        } else {
            let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
                panic!("{effects:?}")
            };
            e.handle(Event::FileLoaded {
                request: *request,
                result: Ok(loaded()),
            });
            assert_eq!(e.buffer().text(), "abcdef\ndded\nline\nnext\nlast");
            assert_eq!(e.special_registers()["#"][0], "other");
        }
        assert!(!e.command_is_pending());
        let text = e.buffer().text();
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: false,
        });
        assert_eq!(e.buffer().text(), text);
    }
}
#[test]
fn configured_read_retains_its_options_across_the_warning() {
    let mut e = editor();
    let request = warning(e.execute_ex("read ++bin other"));
    let effects = e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    let [Effect::LoadFileConfigured { options, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(options.binary, Some(true));
}
#[test]
fn shell_read_and_filter_run_after_an_interrupted_warning_and_keep_one_undo_header() {
    for (command, expected) in [
        ("read !printf added", "abcdef\nadded\nnext\nlast"),
        ("1,2!printf added", "added\nlast"),
    ] {
        let mut e = editor();
        let mut effects = e.execute_ex(command);
        if let [Effect::PrepareFilter { request, .. }] = effects.as_slice() {
            assert_eq!(e.buffer().undo_sequence(), 0);
            effects = e.handle(Event::FilterPrepared {
                request: *request,
                result: Ok(()),
            });
        }
        let request = warning(effects);
        assert_eq!(e.buffer().undo_sequence(), 0);
        let effects = e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: true,
        });
        let [Effect::RunFilter { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        assert_eq!(e.buffer().undo_sequence(), 1);
        e.handle(Event::FilterDone {
            request: *request,
            result: Ok(FilterResult {
                no_eol: false,
                status: std::process::ExitStatus::from_raw(0),
                output: Some("added".into()),
                file_options: None,
            }),
        });
        assert_eq!(e.buffer().text(), expected);
        assert!(e.is_modified());
        assert_eq!(e.buffer().undo_sequence(), 1);
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
    }
}

#[test]
fn readonly_filter_reports_keep_the_warning_and_background() {
    for (command, report) in [
        ("%!printf added", Some("3 lines filtered")),
        ("1!printf added", None),
    ] {
        let mut e = editor();
        let mut effects = e.execute_ex(command);
        if let [Effect::PrepareFilter { request, .. }] = effects.as_slice() {
            assert_eq!(e.buffer().undo_sequence(), 0);
            effects = e.handle(Event::FilterPrepared {
                request: *request,
                result: Ok(()),
            });
        }
        let request = warning(effects);
        let effects = e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: false,
        });
        let [Effect::RunFilter { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        e.handle(Event::FilterDone {
            request: *request,
            result: Ok(FilterResult {
                no_eol: false,
                status: std::process::ExitStatus::from_raw(0),
                output: Some("added".into()),
                file_options: None,
            }),
        });
        if let Some(report) = report {
            assert_eq!(e.readonly_history_messages().unwrap(), [report]);
            assert_eq!(e.presentation_buffer().text(), "abcdef\nnext\nlast");
            assert!(e.message_acknowledgement().is_some());
        } else {
            assert_eq!(e.message(), Some(rv_engine::READONLY_WARNING));
            assert!(e.message_acknowledgement().is_none());
        }
    }
}
fn named_editor() -> Editor {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = e.open_file("source".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let mut source = loaded();
    source.readonly = true;
    source.text = "abcdef\nnext\nlast".into();
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(source),
    });
    e
}

#[test]
fn read_filename_diagnostic_survives_the_warning_and_cancels_the_tail() {
    let mut e = named_editor();
    let request = warning(e.execute_ex(r"read %:s/\(/X/|normal! x"));
    let effects = e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(loaded()),
    });
    assert_eq!(e.buffer().text(), "abcdef\nadded\nline\nnext\nlast");
    assert!(e.message().is_some());
    assert_ne!(e.message(), Some(rv_engine::READONLY_WARNING));
    assert!(e.message_acknowledgement().is_some());
    assert!(e.command_is_pending());
    e.handle(Event::Key(Key::Enter));
    assert_eq!(e.buffer().text(), "abcdef\nadded\nline\nnext\nlast");
    assert!(!e.command_is_pending());
}

#[test]
fn read_alternate_distinguishes_implicit_and_existing_explicit_names() {
    for command in ["read", "read source", "read other"] {
        for interrupted in [false, true] {
            let mut e = named_editor();
            let previous = e.special_registers()["#"][0].clone();
            let request = warning(e.execute_ex(command));
            let effects = e.handle(Event::ReadonlyWarningDone {
                request,
                interrupted,
            });
            if !interrupted {
                let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
                    panic!("{effects:?}")
                };
                e.handle(Event::FileLoaded {
                    request: *request,
                    result: Ok(loaded()),
                });
            }
            let expected = match (command, interrupted) {
                ("read source", _) => "source",
                ("read other", false) => "other",
                _ => &previous,
            };
            assert_eq!(
                e.special_registers()["#"][0],
                expected,
                "{command} {interrupted}"
            );
        }
    }
}
