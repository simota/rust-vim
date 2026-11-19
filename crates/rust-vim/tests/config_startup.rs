use rust_vim::config::Startup;
use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use std::{path::PathBuf, rc::Rc};

fn editor() -> Editor {
    Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn startup(text: &str) -> Startup {
    Startup::new(
        PathBuf::from("init.vim"),
        rust_vim::config::parse_config(text.as_bytes()),
        None,
    )
}
#[test]
fn errors_and_skipped_blocks_report_source_lines_and_continue_settings() {
    let mut editor = editor();
    let mut source = startup("set badoption\nif 0\nset noic\nendif\nset ic\n");
    assert!(source.poll(&mut editor).is_empty());
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
    let lines = editor.history_output().unwrap().lines();
    assert!(lines.iter().any(|line| line.contains("init.vim:1:")));
    assert!(lines.iter().any(|line| line.contains("init.vim:2:")));
}
#[test]
fn normal_input_finishes_before_the_next_source_line() {
    let mut editor = editor();
    let mut source = startup("normal! x\nnormal! x\nset ic\n");
    let effects = source.poll(&mut editor);
    assert!(effects.contains(&Effect::ContinueInput));
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
    for _ in 0..8 {
        source.handle(&mut editor, Event::ContinueInput);
    }
    assert_eq!(editor.buffer().text(), "cdef");
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
    assert!(source.is_complete());
}
#[test]
fn asynchronous_failure_waits_for_matching_request_then_continues() {
    let mut editor = editor();
    let mut source = startup("edit! source-file\nset ic\n");
    let effects = source.poll(&mut editor);
    let request = match effects[0] {
        Effect::LoadFile { request, .. } => request,
        ref other => panic!("{other:?}"),
    };
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request: rv_engine::RequestId(request.0 + 100),
            result: Err(rv_core::IoError("stale".into())),
        },
    );
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request,
            result: Err(rv_core::IoError("source failure".into())),
        },
    );
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
    assert!(
        editor
            .history_output()
            .unwrap()
            .lines()
            .iter()
            .any(|line| line.contains("init.vim:1: source failure"))
    );
}
#[test]
fn startup_file_load_happens_after_configuration_and_preserves_reports() {
    let mut editor = editor();
    let mut source = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(b"set badoption\nset ic\n"),
        Some("argument-file".into()),
    );
    let effects = source.poll(&mut editor);
    let request = match effects[0] {
        Effect::LoadFile { request, .. } => request,
        ref other => panic!("{other:?}"),
    };
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
    assert!(editor.history_output().is_none());
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request,
            result: Err(rv_core::IoError("load failed".into())),
        },
    );
    assert!(source.is_complete());
    assert!(
        editor
            .history_output()
            .unwrap()
            .lines()
            .iter()
            .any(|line| line.contains("init.vim:1:"))
    );
}
#[test]
fn quit_does_not_execute_later_source_lines_or_open_argument_file() {
    let mut editor = editor();
    let mut source = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(b"q!\nset ic\n"),
        Some("never".into()),
    );
    assert_eq!(source.poll(&mut editor), vec![Effect::Quit]);
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
}
#[test]
fn interrupt_cancels_remaining_source_lines() {
    let mut editor = editor();
    let mut source = startup("normal! x\nset ic\n");
    source.poll(&mut editor);
    source.handle(&mut editor, Event::TerminalKey(Key::Char('\x03')));
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
    assert!(source.is_complete());
}
#[test]
fn typed_keys_wait_for_configured_normal_commands_and_asynchronous_load() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("source-file");
    std::fs::write(&file, b"abcdef\n").unwrap();
    let mut editor = editor();
    let mut source = startup(&format!("edit! {}\nnormal! x\nnmap Q x\n", file.display()));
    let effects = source.poll(&mut editor);
    let Effect::LoadFile { request, .. } = effects[0] else {
        panic!("load")
    };
    assert!(
        source
            .handle(&mut editor, Event::TerminalKey(Key::Char('Q')))
            .is_empty()
    );
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request,
            result: rust_vim::fileio::load_file(&file),
        },
    );
    for _ in 0..8 {
        source.handle(&mut editor, Event::ContinueInput);
    }
    assert_eq!(editor.buffer().text(), "cdef");
    assert!(editor.file_state().unwrap().options.endofline);
    assert!(editor.history_output().is_none());
}
#[test]
fn no_config_and_successful_argument_load_do_not_create_an_acknowledgement() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("input");
    std::fs::write(&file, b"abcdef\n").unwrap();
    let mut editor = editor();
    let mut source = Startup::new("init.vim".into(), vec![], Some(file.clone()));
    let effects = source.poll(&mut editor);
    let Effect::LoadFile { request, .. } = effects[0] else {
        panic!("load")
    };
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request,
            result: rust_vim::fileio::load_file(&file),
        },
    );
    assert!(source.is_complete());
    assert!(editor.history_output().is_none());
    assert_eq!(editor.buffer().text(), "abcdef");
    assert!(editor.file_state().unwrap().options.endofline);
}
#[test]
fn source_reports_escape_terminal_controls_and_preserve_multiple_lines() {
    let mut editor = editor();
    let mut source = Startup::new(
        "init\x1b.vim".into(),
        vec![rust_vim::config::ConfigEntry::Diagnostic {
            line: 7,
            message: "first\nsecond\x07".into(),
        }],
        None,
    );
    source.poll(&mut editor);
    let lines = editor.history_output().unwrap().lines();
    assert_eq!(lines, ["init\\u{1b}.vim:7: first", "second\\u{7}"]);
    assert!(lines.iter().all(|line| !line.chars().any(char::is_control)));
}
#[test]
fn long_configuration_yields_and_then_executes_every_line() {
    let mut editor = editor();
    let mut text = "set noic\n".repeat(130);
    text.push_str("set ic\n");
    let mut source = startup(&text);
    assert_eq!(source.poll(&mut editor), vec![Effect::ContinueInput]);
    assert!(!source.is_complete());
    source.handle(&mut editor, Event::ContinueInput);
    source.handle(&mut editor, Event::ContinueInput);
    assert!(source.is_complete());
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
}
#[test]
fn confirmation_accepts_typed_answers_before_advancing_source() {
    let mut editor = editor();
    let mut source = startup("s/a/Z/c\nset ic\n");
    source.poll(&mut editor);
    assert!(editor.substitution_is_waiting());
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
    source.handle(&mut editor, Event::TerminalKey(Key::Char('y')));
    assert!(source.is_complete());
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
    assert_eq!(editor.buffer().text(), "Zbcdef");
}
#[test]
fn a_configured_file_keeps_focus_instead_of_loading_the_argument_file() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("configured");
    std::fs::write(&file, b"abcdef\n").unwrap();
    let mut editor = editor();
    let mut source = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(format!("edit! {}\nnormal! x\n", file.display()).as_bytes()),
        Some("argument-file".into()),
    );
    let effects = source.poll(&mut editor);
    let Effect::LoadFile { request, .. } = effects[0] else {
        panic!("load")
    };
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request,
            result: rust_vim::fileio::load_file(&file),
        },
    );
    let effects = source.handle(&mut editor, Event::ContinueInput);
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::LoadFile { .. }))
    );
    assert!(source.is_complete());
    assert_eq!(editor.buffer().text(), "bcdef");
    assert_eq!(editor.file_state().unwrap().path, file);
}
#[test]
fn text_created_by_configuration_is_retained_with_the_argument_filename() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let mut source = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(b"normal! iZ\n"),
        Some("argument-file".into()),
    );
    source.poll(&mut editor);
    let effects = source.handle(&mut editor, Event::ContinueInput);
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::LoadFile { .. }))
    );
    assert!(source.is_complete());
    assert_eq!(editor.buffer().text(), "Z");
    assert_eq!(
        editor.buffer_name_by_number(
            editor
                .buffer_number(
                    editor
                        .window(editor.active_window_id())
                        .unwrap()
                        .buffer_id()
                )
                .unwrap()
        ),
        Some(std::path::Path::new("argument-file"))
    );
}
#[test]
fn undo_in_configuration_keeps_the_created_empty_buffer_instead_of_reading_the_argument() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let mut source = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(b"normal! iZ\nnormal! u\n"),
        Some("argument-file".into()),
    );
    source.poll(&mut editor);
    let mut effects = Vec::new();
    for _ in 0..8 {
        effects.extend(source.handle(&mut editor, Event::ContinueInput));
    }
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::LoadFile { .. }))
    );
    assert!(source.is_complete());
    assert_eq!(editor.buffer().text(), "");
}

#[test]
fn argument_loading_suspends_the_first_configured_insertion() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("argument");
    std::fs::write(&path, b"abc\nnext\nlast\n").unwrap();
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let mut source = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(b"normal! iZ\x1bGx\nset ic\n"),
        Some(path.clone()),
    );
    source.poll(&mut editor);
    let effects = source.handle(&mut editor, Event::ContinueInput);
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile {
                request,
                path: target,
            } if target == &path => Some(*request),
            _ => None,
        })
        .expect("first configured mutation must read the argument");
    assert_eq!(editor.buffer().text(), "");
    assert!(!source.is_complete());
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request,
            result: rust_vim::fileio::load_file(&path),
        },
    );
    assert!(source.is_complete());
    assert_eq!(editor.buffer().text(), "Z\nnext\nast");
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
    assert_eq!(editor.file_state().unwrap().path, path);
}

#[test]
fn another_configured_normal_command_uses_the_loaded_argument_tail() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("argument");
    std::fs::write(&path, b"abc\nnext\nlast\n").unwrap();
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let mut source = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(b"normal! iZ\nnormal! oY\n"),
        Some(path.clone()),
    );
    source.poll(&mut editor);
    let effects = source.handle(&mut editor, Event::ContinueInput);
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .expect("first configured mutation must suspend before next source line");
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request,
            result: rust_vim::fileio::load_file(&path),
        },
    );
    source.handle(&mut editor, Event::ContinueInput);
    assert!(source.is_complete());
    assert_eq!(editor.buffer().text(), "Z\nY\nnext\nlast");
    assert_eq!(std::fs::read(&path).unwrap(), b"abc\nnext\nlast\n");
}

fn configured_argument(text: &[u8]) -> (Editor, Startup, tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("argument");
    std::fs::write(&path, b"abc\nnext\nlast\nend\n").unwrap();
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.set_time(1000);
    let mut source = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(text),
        Some(path.clone()),
    );
    source.poll(&mut editor);
    let effects = source.handle(&mut editor, Event::ContinueInput);
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .expect("argument read");
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request,
            result: rust_vim::fileio::load_file(&path),
        },
    );
    for _ in 0..8 {
        if source.is_complete() {
            break;
        }
        source.handle(&mut editor, Event::ContinueInput);
    }
    assert!(source.is_complete());
    (editor, source, directory, path)
}

#[test]
fn configured_argument_read_information_waits_for_startup_acknowledgement() {
    let (mut editor, mut source, _directory, path) = configured_argument(b"normal! iZ\n");
    assert!(editor.command_needs_response());
    assert_eq!(
        editor.history_output().unwrap().lines(),
        [format!("\"{}\" 4L, 18B", path.display())]
    );
    source.handle(&mut editor, Event::Key(Key::Enter));
    assert!(!editor.command_needs_response());
    assert_eq!(editor.message(), None);
    assert_eq!(editor.buffer().text(), "Z\nnext\nlast\nend");
}

#[test]
fn empty_configured_insert_does_not_keep_later_file_information() {
    let (editor, _source, _directory, _path) = configured_argument(b"normal! i\n");
    assert!(!editor.command_needs_response());
    assert_eq!(editor.message(), None);
    assert_eq!(editor.buffer().text(), "abc\nnext\nlast\nend");
}

#[test]
fn configured_undo_follows_file_information_and_survives_acknowledgement() {
    let (mut editor, mut source, _directory, path) =
        configured_argument(b"normal! iZ\nnormal! u\n");
    let undo = "4 fewer lines; before #1  0 seconds ago";
    assert_eq!(
        editor.history_output().unwrap().lines(),
        [format!("\"{}\" 4L, 18B{undo}", path.display())]
    );
    source.handle(&mut editor, Event::Key(Key::Enter));
    assert_eq!(editor.message(), Some(undo));
    assert!(editor.buffer().is_empty_buffer());
}

#[test]
fn a_failed_startup_argument_read_is_not_retried_after_configuration() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("argument");
    std::fs::write(&path, b"original\n").unwrap();
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let mut source = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(b"normal! iZ\nset ic\n"),
        Some(path.clone()),
    );
    source.poll(&mut editor);
    let effects = source.handle(&mut editor, Event::ContinueInput);
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .unwrap();
    let effects = source.handle(
        &mut editor,
        Event::FileLoaded {
            request,
            result: Err(rv_core::IoError("read failed".into())),
        },
    );
    assert!(!effects.iter().any(|effect| matches!(
        effect,
        Effect::LoadFile { .. } | Effect::LoadFileConfigured { .. }
    )));
    assert!(source.is_complete());
    assert_eq!(editor.buffer().text(), "");
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
    assert_eq!(
        editor.buffer_name_by_number(
            editor
                .buffer_number(
                    editor
                        .window(editor.active_window_id())
                        .unwrap()
                        .buffer_id()
                )
                .unwrap()
        ),
        Some(path.as_path())
    );
}

#[test]
fn interrupt_discards_the_prepared_argument_operation_and_late_notifications() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("argument");
    std::fs::write(&path, b"abc\nnext\n").unwrap();
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let mut source = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(b"normal! iZ\nset ic\n"),
        Some(path.clone()),
    );
    source.poll(&mut editor);
    let first = source
        .handle(&mut editor, Event::ContinueInput)
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .unwrap();
    let effects = source.handle(&mut editor, Event::Interrupt);
    let second = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .expect("ordinary argument read after cancelled configuration");
    assert_ne!(first, second);
    source.handle(
        &mut editor,
        Event::StartupFileReadSkipped {
            request: first,
            diagnostic: "is a directory".into(),
        },
    );
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request: first,
            result: Ok(rv_core::Loaded {
                text: "stale".into(),
                options: Default::default(),
                readonly: false,
                recovery: None,
                roundtrip_warning: false,
                meta: None,
            }),
        },
    );
    assert_eq!(editor.buffer().text(), "");
    assert!(!source.is_complete());
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request: second,
            result: rust_vim::fileio::load_file(&path),
        },
    );
    assert!(source.is_complete());
    assert_eq!(editor.buffer().text(), "abc\nnext");
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
}

#[test]
fn an_os_interrupt_during_the_initial_acknowledgement_keeps_it_visible() {
    let (mut editor, mut source, _directory, _path) = configured_argument(b"normal! iZ\n");
    let lines = editor.history_output().unwrap().lines().to_vec();
    source.handle(&mut editor, Event::Interrupt);
    assert!(editor.command_needs_response());
    assert_eq!(editor.history_output().unwrap().lines(), lines);
    source.handle(&mut editor, Event::Key(Key::Enter));
    assert!(!editor.command_needs_response());
    assert_eq!(editor.buffer().text(), "Z\nnext\nlast\nend");
}

#[test]
fn an_explicit_edit_can_refer_to_the_unread_argument_by_name_or_number() {
    for command in ["edit %\n", "edit #1\n", "edit\n"] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("argument");
        std::fs::write(&path, b"abc\nnext\n").unwrap();
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        let mut source = Startup::new(
            "init.vim".into(),
            rust_vim::config::parse_config(command.as_bytes()),
            Some(path.clone()),
        );
        let effects = source.poll(&mut editor);
        let request = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::LoadFile {
                    request,
                    path: target,
                } if target == &path => Some(*request),
                _ => None,
            })
            .expect("explicit edit requests the argument");
        source.handle(
            &mut editor,
            Event::FileLoaded {
                request,
                result: rust_vim::fileio::load_file(&path),
            },
        );
        assert!(source.is_complete());
        assert_eq!(editor.buffer().text(), "abc\nnext");
        assert_eq!(
            editor.history_output().unwrap().lines(),
            [format!("\"{}\" 2L, 9B", path.display())]
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"abc\nnext\n");
    }
}

#[test]
fn startup_read_rejoins_its_original_ex_continuation_and_following_source_line() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("argument");
    let other = directory.path().join("other");
    std::fs::write(&path, b"abc\nnext\nlast\nend\n").unwrap();
    std::fs::write(&other, b"other\nsecond\n").unwrap();
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let mut source = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(
            format!("read {} | normal! Gx\nset ic\n", other.display()).as_bytes(),
        ),
        Some(path.clone()),
    );
    let effects = source.poll(&mut editor);
    let first = effects
        .iter()
        .find_map(|e| match e {
            Effect::LoadFile { request, path } if path == &other => Some(*request),
            _ => None,
        })
        .unwrap();
    let effects = source.handle(
        &mut editor,
        Event::FileLoaded {
            request: first,
            result: rust_vim::fileio::load_file(&other),
        },
    );
    let second = effects
        .iter()
        .find_map(|e| match e {
            Effect::LoadFile {
                request,
                path: target,
            } if target == &path => Some(*request),
            _ => None,
        })
        .unwrap();
    assert!(!source.is_complete());
    assert_eq!(editor.buffer().text(), "");
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request: second,
            result: rust_vim::fileio::load_file(&path),
        },
    );
    for _ in 0..8 {
        if source.is_complete() {
            break;
        }
        source.handle(&mut editor, Event::ContinueInput);
    }
    assert!(source.is_complete());
    assert_eq!(editor.buffer().text(), "abc\nother\nsecond\nnext\nlast\nnd");
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(true)));
}

#[test]
fn empty_startup_read_keeps_the_later_argument_report_after_acknowledgement() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("argument");
    let other = directory.path().join("other");
    std::fs::write(&path, b"abc\nnext\nlast\nend\n").unwrap();
    std::fs::write(&other, b"").unwrap();
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let mut source = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(format!("read {}\n", other.display()).as_bytes()),
        Some(path.clone()),
    );
    let first = source
        .poll(&mut editor)
        .iter()
        .find_map(|e| match e {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .unwrap();
    let second = source
        .handle(
            &mut editor,
            Event::FileLoaded {
                request: first,
                result: rust_vim::fileio::load_file(&other),
            },
        )
        .iter()
        .find_map(|e| match e {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .unwrap();
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request: second,
            result: rust_vim::fileio::load_file(&path),
        },
    );
    assert!(source.is_complete());
    assert_eq!(
        editor.history_output().unwrap().lines(),
        [format!("\"{}\" 0L, 0B", other.display())]
    );
    source.handle(&mut editor, Event::Key(Key::Enter));
    assert_eq!(
        editor.message(),
        Some(format!("\"{}\" 4L, 18B", path.display()).as_str())
    );
}

#[test]
fn a_missing_startup_read_uses_its_source_line_and_keeps_the_later_file_report() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("argument");
    let other = directory.path().join("missing");
    std::fs::write(&path, b"abc\nnext\nlast\nend\n").unwrap();
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let mut source = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(format!("read {}\n", other.display()).as_bytes()),
        Some(path.clone()),
    );
    let first = source
        .poll(&mut editor)
        .iter()
        .find_map(|e| match e {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .unwrap();
    let second = source
        .handle(
            &mut editor,
            Event::FileLoaded {
                request: first,
                result: rust_vim::fileio::load_file(&other),
            },
        )
        .iter()
        .find_map(|e| match e {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .unwrap();
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request: second,
            result: rust_vim::fileio::load_file(&path),
        },
    );
    assert!(source.is_complete());
    assert_eq!(
        editor.history_output().unwrap().lines(),
        [
            "Error detected while processing init.vim:".to_owned(),
            "line    1:".to_owned(),
            format!("E484: Can't open file {}", other.display())
        ]
    );
    assert!(editor.history_output().unwrap().starts_on_blank_screen());
    source.handle(&mut editor, Event::Key(Key::Enter));
    assert_eq!(
        editor.message(),
        Some(format!("\"{}\" 4L, 18B", path.display()).as_str())
    );
}

#[test]
fn an_unread_global_report_does_not_turn_into_a_startup_error() {
    for command in ["g/^/normal! iZ", "v/x/read other"] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("argument");
        std::fs::write(&path, b"abc\nnext\nlast\nend\n").unwrap();
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        let mut source = Startup::new(
            "init.vim".into(),
            rust_vim::config::parse_config(format!("{command}\n").as_bytes()),
            Some(path.clone()),
        );
        let effects = source.poll(&mut editor);
        let request = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::LoadFile {
                    request,
                    path: loaded,
                } if *loaded == path => Some(*request),
                _ => None,
            })
            .unwrap();
        source.handle(
            &mut editor,
            Event::FileLoaded {
                request,
                result: rust_vim::fileio::load_file(&path),
            },
        );
        assert!(source.is_complete());
        assert!(editor.history_output().is_none(), "{command}");
        assert_eq!(editor.buffer().text(), "abc\nnext\nlast\nend", "{command}");
        assert_eq!(
            editor.message(),
            Some(format!("\"{}\" 4L, 18B", path.display()).as_str())
        );
    }
}

#[test]
fn a_substitution_question_is_not_a_startup_diagnostic() {
    for answer in ['y', 'n', 'q', 'a', 'l'] {
        let mut editor = editor();
        let mut source = startup("s/^/Z/c\n");
        source.poll(&mut editor);
        assert!(editor.substitution_is_waiting());
        source.handle(&mut editor, Event::Key(Key::Char(answer)));
        for _ in 0..16 {
            if source.is_complete() {
                break;
            }
            source.handle(&mut editor, Event::ContinueInput);
        }
        assert!(source.is_complete());
        assert!(editor.history_output().is_none(), "{answer}");
        assert_eq!(
            editor.buffer().text(),
            if ['n', 'q'].contains(&answer) {
                "abcdef"
            } else {
                "Zabcdef"
            }
        );
    }
}

#[test]
fn an_accepted_startup_confirmation_does_not_require_a_second_acknowledgement() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("argument");
    std::fs::write(&path, b"abc\nnext\nlast\nend\n").unwrap();
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let mut source = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(b"s/^/Z/c\n"),
        Some(path.clone()),
    );
    source.poll(&mut editor);
    let mut effects = source.handle(&mut editor, Event::Key(Key::Char('y')));
    let mut request = None;
    for _ in 0..16 {
        request = effects.iter().find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        });
        if request.is_some() {
            break;
        }
        effects.extend(source.handle(&mut editor, Event::ContinueInput));
    }
    source.handle(
        &mut editor,
        Event::FileLoaded {
            request: request.unwrap(),
            result: rust_vim::fileio::load_file(&path),
        },
    );
    assert!(source.is_complete());
    assert_eq!(editor.buffer().text(), "Z\nnext\nlast\nend");
    assert!(editor.history_output().is_none());
    assert_eq!(editor.message(), None);
}

#[cfg(unix)]
#[test]
fn a_configured_argument_keeps_original_filename_bytes_in_startup_history() {
    use std::os::unix::ffi::OsStringExt;
    for unit in [
        vec![0xff],
        vec![0xed, 0xa0, 0x80],
        vec![0xf4, 0x90, 0x80, 0x80],
        vec![0xf8, 0x88, 0x80, 0x80, 0x80],
        vec![0xfd, 0xbf, 0xbf, 0xbf, 0xbf, 0xbf],
        "بلا".as_bytes().to_vec(),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let mut name = b"input".to_vec();
        name.extend_from_slice(&unit);
        let path = directory.path().join(std::ffi::OsString::from_vec(name));
        let original = b"abc\nnext\nlast\nend\n";
        std::fs::write(&path, original).unwrap();
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        editor.set_home_directory(Some(directory.path().into()));
        let mut startup = Startup::new(
            "init.vim".into(),
            rust_vim::config::parse_config(b"normal! iZ\n"),
            Some(path.clone()),
        );
        startup.poll(&mut editor);
        let effects = startup.handle(&mut editor, Event::ContinueInput);
        let request = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::LoadFile { request, .. } => Some(*request),
                _ => None,
            })
            .unwrap();
        startup.handle(
            &mut editor,
            Event::FileLoaded {
                request,
                result: rust_vim::fileio::load_file(&path),
            },
        );
        for _ in 0..8 {
            if startup.is_complete() {
                break;
            }
            startup.handle(&mut editor, Event::ContinueInput);
        }
        assert!(startup.is_complete());
        let mut report = b"\"~/input".to_vec();
        report.extend(unit);
        report.extend_from_slice(b"\" 4L, 18B");
        assert_eq!(
            editor.history_output().unwrap().message_lines().unwrap()[0].bytes(),
            report
        );
        startup.handle(&mut editor, Event::Key(Key::Enter));
        assert!(!editor.command_needs_response());
        assert!(editor.message().is_none());
        assert_eq!(editor.buffer().text(), "Z\nnext\nlast\nend");
        assert_eq!(std::fs::read(path).unwrap(), original);
    }
}

#[test]
fn startup_diagnostic_newlines_remain_line_breaks() {
    let mut editor = Editor::default();
    let mut startup = Startup::new(
        "init.vim".into(),
        vec![rust_vim::config::ConfigEntry::Diagnostic {
            line: 1,
            message: "first\nsecond".into(),
        }],
        None,
    );
    startup.poll(&mut editor);
    assert_eq!(
        editor.history_output().unwrap().lines(),
        ["init.vim:1: first", "second"]
    );
}

#[test]
fn startup_uses_the_source_path_and_logical_line_across_an_io_continuation() {
    let mut editor = editor();
    let mut source = Startup::new(
        "folder space/init.vim".into(),
        rust_vim::config::parse_config(
            b"\" comment\nread <sfile>:h/payload.txt | read <slnum>.txt\nread <sflnum>.txt\n",
        ),
        None,
    );
    let initial = source.poll(&mut editor);
    let [Effect::LoadFile { request, path }] = initial.as_slice() else {
        panic!("{initial:?}");
    };
    assert_eq!(
        path,
        &std::path::absolute("folder space/payload.txt").unwrap()
    );
    let read_event = |request| Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: "payload\n".into(),
            options: Default::default(),
            meta: Some(rv_core::FileMeta {
                len: 8,
                modified: None,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    };
    let stale = source.handle(
        &mut editor,
        read_event(rv_engine::RequestId(request.0 + 100)),
    );
    assert!(stale.is_empty());
    let second = source.handle(&mut editor, read_event(*request));
    let [Effect::LoadFile { request, path }] = second.as_slice() else {
        panic!("{second:?}");
    };
    assert_eq!(path.to_str(), Some("2.txt"));
    let third = source.handle(&mut editor, read_event(*request));
    let [Effect::LoadFile { request, path }] = third.as_slice() else {
        panic!("{third:?}");
    };
    assert_eq!(path.to_str(), Some("3.txt"));
    source.handle(&mut editor, read_event(*request));
    assert!(source.is_complete());
    assert!(editor.execute_ex("read <sfile>").is_empty());
    assert_eq!(
        editor.message(),
        Some("E498: no :source file name to substitute for \"<sfile>\"")
    );
}

#[test]
fn startup_shell_expands_script_metadata_and_keeps_the_original_filename_bytes() {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let mut editor = editor();
    let name = std::ffi::OsString::from_vec(b"/folder/raw\xff.vim".to_vec());
    let mut source = Startup::new(
        name.into(),
        rust_vim::config::parse_config(
            b"\" comment\n!echo '<sfile>' '<slnum>' '<sflnum>' '<SID>' '<stack>'\n",
        ),
        None,
    );
    let effects = source.poll(&mut editor);
    let [Effect::RunShell { command, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert_eq!(
        command.as_os_str().as_bytes(),
        b"echo '/folder/raw\xff.vim' '2' '2' '<SNR>1_' '/folder/raw\xff.vim[2]'"
    );
}
