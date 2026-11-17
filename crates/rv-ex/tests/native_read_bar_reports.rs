use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use std::{os::unix::ffi::OsStringExt, rc::Rc};
fn loaded() -> Loaded {
    Loaded {
        text: "alpha\nnext\nlast".into(),
        readonly: false,
        options: FileOptions::default(),
        recovery: None,
        roundtrip_warning: false,
        meta: Some(FileMeta {
            len: 16,
            modified: None,
        }),
    }
}
#[test]
fn read_report_survives_a_nonreporting_bar_continuation() {
    let cases: &[(&str, &[u8], bool, &str)] = include!("fixtures/native_read_bar_reports.rs");
    assert_eq!(cases.len(), 6);
    for &(name, unit, readonly, display) in cases {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        editor.set_home_directory(Some("/home/fixture".into()));
        let mut path = b"/home/fixture/input".to_vec();
        path.extend_from_slice(unit);
        path.extend_from_slice(b"tail");
        let Effect::LoadFile { request, .. } =
            editor.open_startup_file(std::ffi::OsString::from_vec(path).into(), None)[0]
        else {
            panic!("load")
        };
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(loaded()),
        });
        if readonly {
            editor.set_option("ro", OptionValue::Bool(true)).unwrap();
        }
        let command = format!(":{}$read %|set number", " ".repeat(85));
        for ch in command.chars() {
            editor.handle(Event::Key(Key::Char(ch)));
        }
        assert_eq!(editor.command_line_display_rows(), 2);
        let mut effects = editor.handle(Event::Key(Key::Enter));
        assert_eq!(
            editor.wrapped_file_read_scroll(),
            1,
            "{name} readonly={readonly} must retain the suspended command scroll"
        );
        for _ in 0..10 {
            if effects.is_empty() {
                break;
            }
            effects = effects
                .into_iter()
                .flat_map(|effect| match effect {
                    Effect::ContinueInput => editor.handle(Event::ContinueInput),
                    Effect::WarnReadonly { request } => editor.handle(Event::ReadonlyWarningDone {
                        request,
                        interrupted: false,
                    }),
                    Effect::LoadFile { request, .. }
                    | Effect::LoadFileConfigured { request, .. } => {
                        editor.handle(Event::FileLoaded {
                            request,
                            result: Ok(loaded()),
                        })
                    }
                    other => panic!("{other:?}"),
                })
                .collect();
        }
        assert!(effects.is_empty());
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
        let mut report = b"\"~/input".to_vec();
        report.extend_from_slice(unit);
        report.extend_from_slice(if readonly {
            b"tail\" [readonly] 3L, 16B"
        } else {
            b"tail\" 3L, 16B"
        });
        if readonly {
            let out = editor
                .history_output()
                .expect("one ACK after the wrapped warning and read");
            assert!(!out.more());
            assert_eq!(out.lines(), &[display]);
            assert_eq!(out.message_lines().unwrap()[0].bytes(), report);
            editor.handle(Event::Key(Key::Enter));
            assert!(editor.history_output().is_none());
        } else {
            assert!(editor.history_output().is_none());
            assert_eq!(editor.presentation_message(), Some(display));
            assert_eq!(editor.message_bytes(), Some(report.as_slice()));
        }
        assert_eq!(
            editor.buffer().text(),
            "alpha\nnext\nlast\nalpha\nnext\nlast"
        );
    }
}
