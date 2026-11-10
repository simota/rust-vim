use rv_engine::{Editor, Effect, Event, Key, MessageAcknowledgement, OptionValue};
use std::rc::Rc;

fn check_reports(interrupted: bool) {
    for report in [0, 1, 2, 3, 10, i64::MAX] {
        for (text, changes, lines) in [("ROWa", 1, 1), ("ROWaaa", 3, 1), ("ROWaa\nba", 3, 2)] {
            for source in ["typed", "mapped", "global", "mapped-global"] {
                let mut editor =
                    Editor::with_text(text.into()).with_ex_handler(Rc::new(rv_ex::Executor));
                editor.set_option("ro", OptionValue::Bool(true)).unwrap();
                editor
                    .set_option("report", OptionValue::Int(report))
                    .unwrap();
                let command = if source.contains("global") {
                    "g/a/s/a/A/g"
                } else {
                    "%s/a/A/g"
                };
                let effects = if source.starts_with("mapped") {
                    editor.execute_ex(&format!("nnoremap Q :{command}<CR>"));
                    editor.handle(Event::Key(Key::Char('Q')))
                } else {
                    for key in format!(":{command}").chars() {
                        assert!(editor.handle(Event::Key(Key::Char(key))).is_empty());
                    }
                    editor.handle(Event::Key(Key::Enter))
                };
                let requests: Vec<_> = effects
                    .iter()
                    .filter_map(|effect| match effect {
                        Effect::WarnReadonly { request } => Some(*request),
                        Effect::ContinueInput => None,
                        other => panic!("{other:?}"),
                    })
                    .collect();
                assert_eq!(requests.len(), 1);
                let request = requests[0];
                assert_eq!(editor.buffer().text(), text);
                let registers = editor.registers();
                editor.handle(Event::ReadonlyWarningDone {
                    request,
                    interrupted,
                });
                let (changes, lines) = if interrupted {
                    (text.lines().next().unwrap().matches('a').count() as i64, 1)
                } else {
                    (changes, lines)
                };
                let should_report =
                    changes > report && (source == "typed" || lines > 1 || report == 0);
                let mut expected = if should_report {
                    format!(
                        "{changes} {} on {lines} {}",
                        if changes == 1 {
                            "substitution"
                        } else {
                            "substitutions"
                        },
                        if lines == 1 { "line" } else { "lines" }
                    )
                } else {
                    "W10: Warning: Changing a readonly file".into()
                };
                if interrupted {
                    expected = if should_report {
                        format!("(Interrupted) {expected}")
                    } else {
                        "Interrupted".into()
                    };
                }
                assert_eq!(
                    editor.message(),
                    Some(expected.as_str()),
                    "{source} report={report} text={text:?}"
                );
                assert_eq!(
                    editor.message_acknowledgement(),
                    if interrupted {
                        Some(MessageAcknowledgement::ReadonlyInterrupt)
                    } else {
                        (should_report || source.contains("global"))
                            .then_some(MessageAcknowledgement::ReadonlySubstitute)
                    }
                );
                assert_eq!(
                    editor.buffer().text(),
                    if interrupted {
                        text.into()
                    } else {
                        text.replace('a', "A")
                    }
                );
                assert_eq!(editor.buffer().undo_sequence(), 1);
                assert_eq!(editor.registers(), registers);
                if interrupted || should_report || source.contains("global") {
                    editor.handle(Event::Key(Key::Enter));
                }
                assert!(!editor.command_is_pending());
            }
        }
    }
}

#[test]
fn readonly_substitute_report_uses_threshold_input_source_and_changed_lines() {
    check_reports(false);
}

#[test]
fn interrupted_readonly_substitute_reports_the_pending_first_row_without_applying_it() {
    check_reports(true);
}
