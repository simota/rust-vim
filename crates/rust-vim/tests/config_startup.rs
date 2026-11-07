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
