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
fn native_global_read_report_keeps_raw_filename_and_command_echo() {
    let cases: &[(&str, &[u8], bool, &str)] = include!("fixtures/native_global_file_reports.rs");
    assert_eq!(cases.len(), 28);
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
            panic!("initial load")
        };
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(loaded()),
        });
        if readonly {
            editor.set_option("ro", OptionValue::Bool(true)).unwrap();
        }
        for ch in ":g/^alpha$/3read %".chars() {
            editor.handle(Event::Key(Key::Char(ch)));
        }
        let mut effects = editor.handle(Event::Key(Key::Enter));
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
        assert!(!editor.global_is_active());
        let output = editor.history_output().expect("global read output");
        let mut expected = Vec::new();
        if readonly {
            expected.push(":g/^alpha$/3read %".to_owned());
        }
        expected.extend([display.to_owned(), "3 more lines".to_owned()]);
        assert_eq!(
            output.lines(),
            expected,
            "{name} readonly={readonly} display"
        );
        let lines = output.message_lines().expect("owned message bytes");
        let mut report = b"\"~/input".to_vec();
        report.extend_from_slice(unit);
        report.extend_from_slice(if readonly {
            b"tail\" [readonly] 3L, 16B"
        } else {
            b"tail\" 3L, 16B"
        });
        assert_eq!(
            lines[lines.len() - 2].bytes(),
            report,
            "{name} readonly={readonly} bytes"
        );
        editor.set_option("more", OptionValue::Bool(false)).unwrap();
        let lines = editor
            .history_output()
            .unwrap()
            .message_lines()
            .expect("bytes after paging option");
        assert_eq!(
            lines[lines.len() - 2].bytes(),
            report,
            "{name} bytes after paging option"
        );
        assert_eq!(
            editor.buffer().text(),
            "alpha\nnext\nlast\nalpha\nnext\nlast"
        );
    }
}
