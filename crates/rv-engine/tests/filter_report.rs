use rv_engine::{Editor, Effect, Event, FilterResult, OptionValue};
use std::os::unix::process::ExitStatusExt;

#[test]
fn successful_writable_filter_reports_the_original_range_above_two_lines() {
    for temporary in [true, false] {
        for count in 1..=4 {
            let mut editor = Editor::with_text("abcdef\nnext\nlast\nend".into());
            editor
                .set_option("shelltemp", OptionValue::Bool(temporary))
                .unwrap();
            let mut effects = editor.execute_filter_os("cat".as_ref(), 0..count).unwrap();
            if let [Effect::PrepareFilter { request, .. }] = effects.as_slice() {
                effects = editor.handle(Event::FilterPrepared {
                    request: *request,
                    result: Ok(()),
                });
            }
            let [Effect::RunFilter { request, .. }] = effects.as_slice() else {
                panic!("{effects:?}");
            };
            editor.handle(Event::FilterDone {
                request: *request,
                result: Ok(FilterResult {
                    no_eol: false,
                    status: std::process::ExitStatus::from_raw(0),
                    output: Some("replacement".into()),
                    file_options: None,
                }),
            });
            let report = (count > 2).then(|| format!("{count} lines filtered"));
            assert_eq!(editor.message(), report.as_deref());
            if report.is_some() {
                assert!(editor.message_keeps_text_cursor());
            }
            assert!(editor.message_acknowledgement().is_none());
            assert!(!editor.command_is_pending());
            assert_eq!(editor.buffer().undo_sequence(), 1);
            let mut expected = vec!["replacement"];
            expected.extend(["abcdef", "next", "last", "end"].into_iter().skip(count));
            assert_eq!(editor.buffer().text(), expected.join("\n"));
        }
    }
}

struct TypedFilter;
impl rv_engine::ExHandler for TypedFilter {
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        assert_eq!(command, "%!cat");
        editor.execute_filter_os("cat".as_ref(), 0..editor.buffer().line_count())
    }
}

#[test]
fn a_short_typed_filter_preserves_its_displayed_command_without_moving_the_cursor() {
    for temporary in [true, false] {
        for count in 1..=4 {
            let text = ["abcdef", "next", "last", "end"][..count].join("\n");
            let mut editor = Editor::with_text(text).with_ex_handler(std::rc::Rc::new(TypedFilter));
            editor.handle(Event::Resize { cols: 80, rows: 24 });
            editor
                .set_option("shelltemp", OptionValue::Bool(temporary))
                .unwrap();
            for ch in ":%!cat".chars() {
                editor.handle(Event::Key(rv_engine::Key::Char(ch)));
            }
            let mut effects = editor.handle(Event::Key(rv_engine::Key::Enter));
            if let [Effect::PrepareFilter { request, .. }] = effects.as_slice() {
                effects = editor.handle(Event::FilterPrepared {
                    request: *request,
                    result: Ok(()),
                });
            }
            let [Effect::RunFilter { request, .. }] = effects.as_slice() else {
                panic!("{effects:?}");
            };
            editor.handle(Event::FilterDone {
                request: *request,
                result: Ok(FilterResult {
                    no_eol: false,
                    status: std::process::ExitStatus::from_raw(0),
                    output: Some("replacement".into()),
                    file_options: None,
                }),
            });
            let message = if count > 2 {
                format!("{count} lines filtered")
            } else {
                ":%!cat".into()
            };
            assert_eq!(editor.message(), Some(message.as_str()));
            assert!(editor.message_keeps_text_cursor());
            assert!(editor.message_acknowledgement().is_none());
            assert_eq!(editor.buffer().text(), "replacement");
            assert_eq!(editor.buffer().undo_sequence(), 1);
            assert!(!editor.command_is_pending());
            editor.handle(Event::Key(rv_engine::Key::Char('l')));
            assert_eq!(editor.message(), None);
        }
    }
}

#[test]
fn writable_filter_uses_the_current_report_threshold_and_original_range() {
    for temporary in [true, false] {
        for report in [0, 1, 2, 3, 10, i64::MAX] {
            for count in 1..=4 {
                let mut editor = Editor::with_text("abcdef\nnext\nlast\nend".into());
                editor
                    .set_option("shelltemp", OptionValue::Bool(temporary))
                    .unwrap();
                editor
                    .set_option("report", OptionValue::Int(report))
                    .unwrap();
                let mut effects = editor.execute_filter_os("cat".as_ref(), 0..count).unwrap();
                if let [Effect::PrepareFilter { request, .. }] = effects.as_slice() {
                    effects = editor.handle(Event::FilterPrepared {
                        request: *request,
                        result: Ok(()),
                    });
                }
                let [Effect::RunFilter { request, .. }] = effects.as_slice() else {
                    panic!("{effects:?}")
                };
                editor.handle(Event::FilterDone {
                    request: *request,
                    result: Ok(FilterResult {
                        no_eol: false,
                        status: std::process::ExitStatus::from_raw(0),
                        output: Some("replacement".into()),
                        file_options: None,
                    }),
                });
                let expected = ((count as i64) > report).then(|| format!("{count} lines filtered"));
                assert_eq!(
                    editor.message(),
                    expected.as_deref(),
                    "temporary={temporary} report={report} count={count}"
                );
                assert!(editor.message_acknowledgement().is_none());
                assert_eq!(editor.buffer().undo_sequence(), 1);
                assert!(!editor.command_is_pending());
            }
        }
    }
}
