use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, FileCommand, RequestId};

fn loaded(text: &str, bytes: u64) -> Loaded {
    Loaded {
        text: text.into(),
        options: FileOptions::default(),
        readonly: false,
        recovery: None,
        roundtrip_warning: false,
        meta: Some(FileMeta {
            len: bytes,
            modified: None,
        }),
    }
}
fn begin(after: usize) -> (Editor, RequestId) {
    let mut editor = Editor::default();
    editor.arm_startup_argument("argument".into());
    let effects = editor
        .execute_file_command(FileCommand::Read {
            path: Some("other".into()),
            after,
        })
        .unwrap();
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, path } if path.to_str() == Some("other") => Some(*request),
            _ => None,
        })
        .expect("read target must be fetched before the first append");
    assert_eq!(editor.buffer().text(), "");
    assert_eq!(editor.buffer().undo_sequence(), 1);
    (editor, request)
}
fn argument_request(effects: &[Effect]) -> RequestId {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, path } if path.to_str() == Some("argument") => {
                Some(*request)
            }
            _ => None,
        })
        .expect("first prepared append must request the argument before mutating")
}
fn finish(after: usize, expected: &str, undone: &str) {
    let (mut editor, first) = begin(after);
    let effects = editor.handle(Event::FileLoaded {
        request: first,
        result: Ok(loaded("other\nsecond", 13)),
    });
    let second = argument_request(&effects);
    assert_ne!(first, second);
    assert_eq!(editor.buffer().text(), "");
    assert!(editor.command_is_pending());
    editor.handle(Event::FileLoaded {
        request: first,
        result: Ok(loaded("stale", 6)),
    });
    assert_eq!(editor.buffer().text(), "");
    editor.handle(Event::FileLoaded {
        request: second,
        result: Ok(loaded("abc\nnext\nlast\nend", 18)),
    });
    assert_eq!(editor.buffer().text(), expected);
    assert!(!editor.command_is_pending());
    assert_eq!(
        editor.mark('.'),
        Some(rv_core::Pos {
            line: after,
            byte: 0
        })
    );
    assert_eq!(
        editor.mark('['),
        Some(rv_core::Pos {
            line: after,
            byte: 0
        })
    );
    assert_eq!(
        editor.mark(']'),
        Some(rv_core::Pos {
            line: after + 4,
            byte: 0
        })
    );
    assert_eq!(editor.file_state().unwrap().path.to_str(), Some("argument"));
    assert_eq!(editor.file_state().unwrap().meta.as_ref().unwrap().len, 18);
    editor.execute_normal("u", None, false, "").unwrap();
    editor.handle(Event::ContinueInput);
    assert_eq!(editor.buffer().text(), undone);
    assert!(!editor.is_modified());
}
#[test]
fn reading_after_the_first_line_waits_for_the_argument_and_undo_keeps_its_first_line() {
    finish(1, "abc\nother\nsecond\nnext\nlast\nend", "abc");
}
#[test]
fn reading_at_zero_waits_for_the_argument_and_undo_keeps_its_last_line() {
    finish(0, "other\nsecond\nabc\nnext\nlast\nend", "end");
}
fn no_append(result: Result<Loaded, rv_core::IoError>) {
    let (mut editor, request) = begin(1);
    let effects = editor.handle(Event::FileLoaded { request, result });
    assert!(!effects.iter().any(|effect| matches!(
        effect,
        Effect::LoadFile { .. } | Effect::LoadFileConfigured { .. }
    )));
    assert_eq!(editor.buffer().text(), "");
    assert!(!editor.command_is_pending());
    assert_eq!(
        editor.ex_filename('%'),
        Some(std::path::Path::new("argument"))
    );
    editor.execute_normal("iZ", None, false, "").unwrap();
    let effects = editor.handle(Event::ContinueInput);
    argument_request(&effects);
    assert_eq!(editor.buffer().text(), "");
}
#[test]
fn an_empty_read_keeps_the_unread_argument_reserved() {
    no_append(Ok(loaded("", 0)));
}
#[test]
fn a_failed_read_keeps_the_unread_argument_reserved() {
    no_append(Err(rv_core::IoError("read failed".into())));
}

#[test]
fn cancelling_before_the_read_result_discards_its_late_response() {
    let (mut editor, first) = begin(1);
    editor.cancel_startup_argument();
    editor.handle(Event::Interrupt);
    editor.handle(Event::FileLoaded {
        request: first,
        result: Ok(loaded("late", 5)),
    });
    assert_eq!(editor.buffer().text(), "");
    assert!(!editor.command_is_pending());
}

#[test]
fn cancelling_during_argument_loading_discards_both_late_responses() {
    let (mut editor, first) = begin(1);
    let effects = editor.handle(Event::FileLoaded {
        request: first,
        result: Ok(loaded("other\nsecond", 13)),
    });
    let second = argument_request(&effects);
    assert!(editor.is_startup_argument_load(second));
    editor.cancel_startup_argument();
    editor.handle(Event::Interrupt);
    for request in [first, second] {
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(loaded("late", 5)),
        });
    }
    assert_eq!(editor.buffer().text(), "");
    assert!(!editor.command_is_pending());
}

#[test]
fn argument_failure_discards_the_prepared_read_without_retrying() {
    let (mut editor, first) = begin(1);
    let effects = editor.handle(Event::FileLoaded {
        request: first,
        result: Ok(loaded("other\nsecond", 13)),
    });
    let second = argument_request(&effects);
    editor.handle(Event::FileLoaded {
        request: second,
        result: Err(rv_core::IoError("argument failed".into())),
    });
    assert_eq!(editor.buffer().text(), "");
    assert!(!editor.command_is_pending());
    assert_eq!(editor.message(), Some("argument failed"));
    assert!(editor.open_startup_file("argument".into(), None).is_empty());
}

#[test]
fn a_missing_argument_still_accepts_the_prepared_read() {
    let (mut editor, first) = begin(1);
    let effects = editor.handle(Event::FileLoaded {
        request: first,
        result: Ok(loaded("other\nsecond", 13)),
    });
    let second = argument_request(&effects);
    let mut missing = loaded("", 0);
    missing.meta = None;
    editor.handle(Event::FileLoadedConfigured {
        request: second,
        result: Ok(missing),
        empty_buffer: true,
    });
    assert_eq!(editor.buffer().text(), "\nother\nsecond");
    assert_eq!(editor.file_state().unwrap().path.to_str(), Some("argument"));
    assert_eq!(editor.message(), Some("\"other\" 2L, 13B"));
    assert!(!editor.command_is_pending());
}

#[test]
fn argument_recovery_and_roundtrip_warnings_survive_the_read_report() {
    for recovery in [false, true] {
        let (mut editor, first) = begin(1);
        let effects = editor.handle(Event::FileLoaded {
            request: first,
            result: Ok(loaded("other\nsecond", 13)),
        });
        let second = argument_request(&effects);
        let mut argument = loaded("abc\nnext\nlast\nend", 18);
        argument.readonly = true;
        if recovery {
            argument.recovery = Some(rv_core::RecoveryInfo {
                backup: "backup".into(),
                expected: argument.meta.clone().unwrap(),
            });
        } else {
            argument.roundtrip_warning = true;
        }
        editor.handle(Event::FileLoaded {
            request: second,
            result: Ok(argument),
        });
        assert_eq!(
            editor.buffer().text(),
            "abc\nother\nsecond\nnext\nlast\nend"
        );
        assert!(editor.readonly());
        assert!(editor.message().unwrap().contains(if recovery {
            "未完了の保存"
        } else {
            "往復変換"
        }));
        assert!(editor.take_file_read_report().is_none());
    }
}

#[test]
fn read_edit_options_override_the_argument_options_after_both_reads() {
    let mut editor = Editor::default();
    editor.arm_startup_argument("argument".into());
    let effects = editor
        .execute_file_command_configured(
            FileCommand::Read {
                path: Some("other".into()),
                after: 1,
            },
            rv_engine::FileIoOptions {
                read_edit: true,
                format: Some(rv_core::FileFormat::Dos),
                ..Default::default()
            },
        )
        .unwrap();
    let first = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFileConfigured { request, .. } => Some(*request),
            _ => None,
        })
        .unwrap();
    let mut other = loaded("other\nsecond", 15);
    other.options.format = rv_core::FileFormat::Dos;
    let effects = editor.handle(Event::FileLoaded {
        request: first,
        result: Ok(other),
    });
    let second = argument_request(&effects);
    editor.handle(Event::FileLoaded {
        request: second,
        result: Ok(loaded("abc\nnext\nlast\nend", 18)),
    });
    assert_eq!(editor.file_options().format, rv_core::FileFormat::Dos);
    assert_eq!(editor.file_state().unwrap().meta.as_ref().unwrap().len, 18);
    assert_eq!(editor.file_state().unwrap().path.to_str(), Some("argument"));
}
