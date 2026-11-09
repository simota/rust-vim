use rv_core::{FileMeta, FileOptions, IoError, Loaded};
use rv_engine::{Editor, Effect, Event, FilterPreparationError, Key, OptionValue, ShellIoMode};

fn interrupted(request: rv_engine::RequestId) -> Event {
    Event::FilterPreparationInterrupted {
        request,
        error: FilterPreparationError {
            input_attempted: true,
            error: IoError("\"input\" Interrupted\nWARNING: Original file may be lost or damaged\ndon't quit the editor until the file is successfully written!\n\n".into()),
        },
    }
}

#[test]
fn an_input_interrupt_stops_before_warning_child_and_undo_with_one_interrupt_prompt() {
    for readonly in [false, true] {
        let mut e = Editor::with_text("abcdef\nnext".into());
        e.handle(Event::Resize { cols: 80, rows: 24 });
        e.set_option("ro", OptionValue::Bool(readonly)).unwrap();
        let effects = e.execute_filter_os("cat".as_ref(), 0..2).unwrap();
        let [Effect::PrepareFilter { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        let id = *request;
        let effects = e.handle(interrupted(id));
        assert!(!effects.iter().any(|effect| matches!(
            effect,
            Effect::RunFilter { .. } | Effect::WarnReadonly { .. }
        )));
        assert_eq!(e.buffer().text(), "abcdef\nnext");
        assert_eq!(e.buffer().undo_sequence(), 0);
        assert!(!e.is_modified());
        let output = e.history_output().expect("one interrupt report");
        assert_eq!(
            output.prompt(),
            "Interrupt: Press ENTER or type command to continue"
        );
        assert_eq!(output.lines().len(), 4);
        assert_eq!(output.lines()[3], "");
        assert!(e.handle(interrupted(id)).is_empty());
        e.handle(Event::Key(Key::Enter));
        assert!(e.history_output().is_none());
        assert!(!e.command_is_pending());
    }
}

#[test]
fn an_interrupted_input_preserves_the_read_no_eol_marker_for_binary_range_writes() {
    for mode in [ShellIoMode::Write, ShellIoMode::Replace] {
        let mut e = Editor::with_text("base\nlast".into());
        e.handle(Event::Resize { cols: 80, rows: 24 });
        let effects = e
            .execute_file_command(rv_engine::FileCommand::Read {
                path: Some("source".into()),
                after: 1,
            })
            .unwrap();
        let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        e.handle(Event::FileLoaded {
            request: *request,
            result: Ok(Loaded {
                readonly: false,
                text: "marker".into(),
                options: FileOptions {
                    endofline: false,
                    ..Default::default()
                },
                meta: Some(FileMeta {
                    modified: None,
                    len: 6,
                }),
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        assert!(e.file_options().endofline);
        let before = e.buffer().undo_sequence();
        e.set_option("binary", OptionValue::Bool(true)).unwrap();
        let effects = e
            .execute_shell_io_os("cat".as_ref(), 1..2, mode, None)
            .unwrap();
        let [Effect::PrepareFilter { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        assert!(
            matches!(effects.as_slice(), [Effect::PrepareFilter { filter, .. }] if matches!(filter.as_ref(), Effect::RunFilter { shell_io, .. } if shell_io.no_eol_at_end))
        );
        e.handle(interrupted(*request));
        e.handle(Event::Key(Key::Enter));
        let effects = e
            .execute_file_command(rv_engine::FileCommand::WriteRange {
                path: Some("copy".into()),
                force: true,
                quit: false,
                lines: 1..2,
            })
            .unwrap();
        let [Effect::SaveFile { options, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        assert!(!options.format.endofline);
        assert_eq!(e.buffer().text(), "base\nmarker\nlast");
        assert_eq!(e.buffer().undo_sequence(), before);
    }
}

#[test]
fn a_global_input_interrupt_stops_the_remaining_rows_and_acknowledges_once() {
    struct Filter(std::rc::Rc<std::cell::Cell<usize>>);
    impl rv_engine::ExHandler for Filter {
        fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
            assert_eq!(command, "!cat");
            self.0.set(self.0.get() + 1);
            let line = editor.cursor().0;
            editor.execute_filter_os("cat".as_ref(), line..line + 1)
        }
    }
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let mut e = Editor::with_text("abcdef\nsecond".into())
        .with_ex_handler(std::rc::Rc::new(Filter(calls.clone())));
    e.handle(Event::Resize { cols: 80, rows: 24 });
    e.set_option("ro", OptionValue::Bool(true)).unwrap();
    let mut effects = e.execute_global(0..2, ".", false, false, "!cat").unwrap();
    for _ in 0..32 {
        if effects
            .iter()
            .any(|effect| matches!(effect, Effect::PrepareFilter { .. }))
        {
            break;
        }
        assert!(
            effects
                .iter()
                .all(|effect| matches!(effect, Effect::ContinueInput))
        );
        effects = e.handle(Event::ContinueInput);
    }
    let [Effect::PrepareFilter { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let mut effects = e.handle(interrupted(*request));
    for _ in 0..32 {
        if !e.global_is_active() {
            break;
        }
        assert!(
            effects
                .iter()
                .all(|effect| matches!(effect, Effect::ContinueInput))
        );
        effects = e.handle(Event::ContinueInput);
    }
    assert!(!e.global_is_active());
    assert_eq!(calls.get(), 1);
    assert_eq!(e.buffer().text(), "abcdef\nsecond");
    assert_eq!(e.buffer().undo_sequence(), 0);
    let report = e.history_output().expect("one global report");
    assert_eq!(
        report.prompt(),
        "Interrupt: Press ENTER or type command to continue"
    );
    assert_eq!(
        report
            .lines()
            .iter()
            .filter(|line| line.contains("Original file"))
            .count(),
        1
    );
    assert_eq!(
        report.lines().last().map(String::as_str),
        Some("Interrupted")
    );
    e.handle(Event::Key(Key::Enter));
    assert!(e.history_output().is_none());
    assert!(!e.command_is_pending());
}
