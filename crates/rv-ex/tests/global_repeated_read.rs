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
#[test]
fn repeated_file_messages_overwrite_and_net_reports_request_one_acknowledgement() {
    for readonly in [false, true] {
        for count in [1, 2, 30] {
            for report in [0, 2, 100] {
                let original = (0..count.max(3))
                    .map(|row| {
                        if row < count {
                            format!("a{row:02}")
                        } else {
                            format!("L{row:02}")
                        }
                    })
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
                editor
                    .set_option("report", OptionValue::Int(report))
                    .unwrap();
                for key in ":g/^a/read other".chars() {
                    editor.handle(Event::Key(Key::Char(key)));
                }
                let mut effects = editor.handle(Event::Key(Key::Enter));
                let mut reads = 0;
                let mut warnings = 0;
                for _ in 0..1000 {
                    if effects.is_empty() {
                        break;
                    }
                    let mut next = Vec::new();
                    for effect in effects {
                        next.extend(match effect {
                            Effect::ContinueInput => editor.handle(Event::ContinueInput),
                            Effect::WarnReadonly { request } => {
                                warnings += 1;
                                editor.handle(Event::ReadonlyWarningDone {
                                    request,
                                    interrupted: false,
                                })
                            }
                            Effect::LoadFile { request, .. } => {
                                reads += 1;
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
                assert_eq!(reads, count);
                assert_eq!(warnings, usize::from(readonly));
                let mut expected = Vec::new();
                for row in 0..count.max(3) {
                    expected.push(if row < count {
                        format!("a{row:02}")
                    } else {
                        format!("L{row:02}")
                    });
                    if row < count {
                        expected.push("added".into());
                    }
                }
                assert_eq!(editor.buffer().text(), expected.join("\n"));
                assert_eq!(editor.buffer().undo_sequence(), 1);
                if readonly || count as i64 > report {
                    let output = editor.history_output().expect("one hit-enter report");
                    let mut messages = Vec::new();
                    if readonly {
                        messages.push(":g/^a/read other".into());
                    }
                    messages.push(format!(
                        "\"other\"{} 1L, 6B",
                        if readonly { " [readonly]" } else { "" }
                    ));
                    if count as i64 > report {
                        messages.push(format!(
                            "{count} more line{}",
                            if count == 1 { "" } else { "s" }
                        ));
                    }
                    assert_eq!(
                        output.lines(),
                        messages,
                        "ro={readonly} count={count} report={report}"
                    );
                    assert!(!output.more());
                    editor.handle(Event::Key(Key::Enter));
                } else {
                    assert!(editor.history_output().is_none());
                    assert!(editor.message().is_none());
                }
                editor.handle(Event::Key(Key::Char('u')));
                assert_eq!(editor.buffer().text(), original);
            }
        }
    }
}
