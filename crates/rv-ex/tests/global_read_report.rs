use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use std::rc::Rc;

fn loaded(text: &str, bytes: u64) -> Loaded {
    Loaded {
        readonly: true,
        text: text.into(),
        options: FileOptions::default(),
        meta: Some(FileMeta {
            modified: None,
            len: bytes,
        }),
        recovery: None,
        roundtrip_warning: false,
    }
}

#[test]
fn global_file_read_reports_net_lines_at_the_configured_threshold() {
    for removed in [0, 3] {
        for diagnostic in [false, true] {
            for report in [0, 1, 2, 3, 10, i64::MAX] {
                for count in 1..=4 {
                    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
                    editor.handle(Event::Resize { cols: 80, rows: 24 });
                    let effects = editor.open_file("source".into());
                    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
                        panic!("{effects:?}")
                    };
                    editor.handle(Event::FileLoaded {
                        request: *request,
                        result: Ok(loaded("abcdef\nnext\nlast", 17)),
                    });
                    editor
                        .set_option("report", OptionValue::Int(report))
                        .unwrap();
                    let command = if diagnostic {
                        r"g/^a/read %:s/\(/X/"
                    } else {
                        "g/^a/read other"
                    };
                    let mut effects = editor.execute_ex(&format!(
                        "{command}{}",
                        if removed == 0 { "" } else { "|1,3delete" }
                    ));
                    let warning = loop {
                        if let Some(request) = effects.iter().find_map(|effect| match effect {
                            Effect::WarnReadonly { request } => Some(*request),
                            _ => None,
                        }) {
                            break request;
                        }
                        assert!(effects.contains(&Effect::ContinueInput), "{effects:?}");
                        effects = editor.handle(Event::ContinueInput);
                    };
                    assert_eq!(editor.buffer().text(), "abcdef\nnext\nlast");
                    let effects = editor.handle(Event::ReadonlyWarningDone {
                        request: warning,
                        interrupted: false,
                    });
                    let request = effects
                        .iter()
                        .find_map(|effect| match effect {
                            Effect::LoadFile { request, .. } => Some(*request),
                            _ => None,
                        })
                        .expect("read after warning");
                    let inserted = vec!["added"; count].join("\n");
                    editor.handle(Event::FileLoaded {
                        request,
                        result: Ok(loaded(&inserted, (count * 6) as u64)),
                    });
                    assert!(!editor.global_is_active());
                    let mut expected = vec![format!(
                        "\"{}\" [readonly] {count}L, {}B",
                        if diagnostic { "source" } else { "other" },
                        count * 6
                    )];
                    let applied_removed = if diagnostic { 0 } else { removed };
                    let delta = count as i64 - applied_removed as i64;
                    if delta.unsigned_abs() > report as u64 {
                        expected.push(match delta {
                            1 => "1 more line".into(),
                            -1 => "1 line less".into(),
                            n if n > 0 => format!("{n} more lines"),
                            n => format!("{} fewer lines", -n),
                        });
                    }
                    let actual = editor
                        .readonly_history_messages()
                        .map(|lines| lines.to_vec())
                        .or_else(|| {
                            editor
                                .history_output()
                                .map(|output| output.lines().to_vec())
                        })
                        .expect("read report");
                    assert_eq!(
                        actual, expected,
                        "diagnostic={diagnostic} report={report} count={count}"
                    );
                    assert_eq!(
                        editor.buffer().text(),
                        format!("abcdef\n{inserted}\nnext\nlast")
                            .lines()
                            .skip(applied_removed)
                            .collect::<Vec<_>>()
                            .join("\n")
                    );
                    assert_eq!(editor.buffer().undo_sequence(), 1);
                    editor.handle(Event::Key(Key::Enter));
                    assert!(!editor.command_is_pending());
                }
            }
        }
    }
}
