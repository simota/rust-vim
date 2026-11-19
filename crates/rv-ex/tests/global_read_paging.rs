use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use std::rc::Rc;

fn loaded(text: &str) -> Loaded {
    Loaded {
        readonly: false,
        text: text.into(),
        options: FileOptions::default(),
        meta: Some(FileMeta {
            modified: None,
            len: text.len() as u64 + 1,
        }),
        recovery: None,
        roundtrip_warning: false,
    }
}
fn settle(editor: &mut Editor, mut effects: Vec<Effect>, reads: &mut usize) {
    for _ in 0..3000 {
        if effects.is_empty() {
            return;
        }
        let mut next = Vec::new();
        for effect in effects {
            next.extend(match effect {
                Effect::ContinueInput => editor.handle(Event::ContinueInput),
                Effect::WarnReadonly { request } => editor.handle(Event::ReadonlyWarningDone {
                    request,
                    interrupted: false,
                }),
                Effect::LoadFile { request, .. } => {
                    *reads += 1;
                    editor.handle(Event::FileLoaded {
                        request,
                        result: Ok(loaded("added")),
                    })
                }
                _ => panic!("{effect:?}"),
            });
        }
        effects = next;
    }
    panic!("global did not settle");
}
#[test]
fn global_read_print_pauses_before_the_next_iteration_and_quit_keeps_one_undo() {
    for readonly in [false, true] {
        for count in [2, 30] {
            for response in [Key::Char('q'), Key::Char(' '), Key::Char('\x03')] {
                let original = (0..count)
                    .map(|i| format!("a{i:02}"))
                    .collect::<Vec<_>>()
                    .join("\n");
                let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
                editor.handle(Event::Resize { cols: 80, rows: 24 });
                let opening = editor.open_file("source".into());
                let [Effect::LoadFile { request, .. }] = opening.as_slice() else {
                    panic!("load")
                };
                editor.handle(Event::FileLoaded {
                    request: *request,
                    result: Ok(loaded(&original)),
                });
                editor
                    .set_option("ro", OptionValue::Bool(readonly))
                    .unwrap();
                for ch in ":g/^a/read other|p".chars() {
                    editor.handle(Event::Key(Key::Char(ch)));
                }
                let effects = editor.handle(Event::Key(Key::Enter));
                let mut reads = 0;
                settle(&mut editor, effects, &mut reads);
                let expected_reads = if count == 30 {
                    23 - usize::from(readonly)
                } else {
                    count
                };
                assert_eq!(reads, expected_reads, "ro={readonly} count={count}");
                let output = editor.history_output().expect("file and print output");
                assert_eq!(output.more(), count == 30);
                let mut expected = Vec::new();
                if readonly {
                    expected.push(":g/^a/read other|p".into());
                }
                expected.extend(std::iter::repeat_n(
                    format!(
                        "\"other\"{} 1L, 6B",
                        if readonly { " [readonly]" } else { "" }
                    ),
                    reads,
                ));
                expected.push("added".into());
                assert_eq!(output.lines(), expected);
                let effects =
                    editor.handle(Event::Key(if count == 30 { response } else { Key::Enter }));
                settle(&mut editor, effects, &mut reads);
                let completed = if count == 30 && response == Key::Char(' ') {
                    count
                } else {
                    expected_reads
                };
                assert_eq!(reads, completed);
                assert!(!editor.global_is_active());
                if count == 30 && response == Key::Char(' ') {
                    let output = editor.history_output().expect("final report");
                    assert!(!output.more());
                    assert_eq!(output.lines().last().unwrap(), "30 more lines");
                    editor.handle(Event::Key(Key::Enter));
                }
                assert!(editor.history_output().is_none());
                let expected = (0..count)
                    .flat_map(|i| {
                        let mut lines = vec![format!("a{i:02}")];
                        if i < reads {
                            lines.push("added".into());
                        }
                        lines
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                assert_eq!(editor.buffer().text(), expected);
                assert_eq!(editor.buffer().undo_sequence(), 1);
                editor.handle(Event::Key(Key::Char('u')));
                assert_eq!(editor.buffer().text(), original);
            }
        }
    }
}

#[test]
fn a_print_page_defers_the_remaining_ex_command_until_space() {
    for readonly in [false, true] {
        for response in ['q', ' '] {
            let original = (0..30)
                .map(|i| format!("a{i:02}"))
                .collect::<Vec<_>>()
                .join("\n");
            let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
            editor.handle(Event::Resize { cols: 80, rows: 24 });
            let opening = editor.open_file("source".into());
            let [Effect::LoadFile { request, .. }] = opening.as_slice() else {
                panic!("load")
            };
            editor.handle(Event::FileLoaded {
                request: *request,
                result: Ok(loaded(&original)),
            });
            editor
                .set_option("ro", OptionValue::Bool(readonly))
                .unwrap();
            for ch in ":g/^a/read other|p|d".chars() {
                editor.handle(Event::Key(Key::Char(ch)));
            }
            let effects = editor.handle(Event::Key(Key::Enter));
            let mut reads = 0;
            settle(&mut editor, effects, &mut reads);
            let paused = 23 - usize::from(readonly);
            assert_eq!(reads, paused);
            assert!(editor.history_output().unwrap().more());
            assert_eq!(editor.buffer().line_count(), 31);
            let effects = editor.handle(Event::Key(Key::Char(response)));
            settle(&mut editor, effects, &mut reads);
            if response == ' ' {
                assert_eq!(reads, 30);
                assert_eq!(editor.buffer().text(), original);
                assert!(!editor.history_output().unwrap().more());
                editor.handle(Event::Key(Key::Enter));
            } else {
                assert_eq!(reads, paused);
                let mut expected = original.lines().map(str::to_owned).collect::<Vec<_>>();
                expected.insert(paused, "added".into());
                assert_eq!(editor.buffer().text(), expected.join("\n"));
            }
            assert!(!editor.global_is_active());
            assert_eq!(editor.buffer().undo_sequence(), 1);
            editor.handle(Event::Key(Key::Char('u')));
            assert_eq!(editor.buffer().text(), original);
        }
    }
}

#[test]
fn first_global_file_report_overwrites_the_short_preceding_print() {
    let mut editor = Editor::with_text("First\n  Second\nThird".into())
        .with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.execute_ex("1p | 2g/^/read other | p");
    let mut reads = 0;
    settle(&mut editor, effects, &mut reads);
    assert_eq!(reads, 1);
    assert_eq!(
        editor.history_output().unwrap().raw_lines(),
        ["\"other\" 1L, 6B", "added"]
    );
    assert_eq!(editor.buffer().text(), "First\n  Second\nadded\nThird");
}
