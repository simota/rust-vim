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
fn native_read_diagnostic_reports_keep_warning_cells_and_filename_bytes() {
    let cases: &[(&str, &[u8], bool, &str)] =
        include!("fixtures/native_read_diagnostic_reports.rs");
    assert_eq!(cases.len(), 28);
    for &(name, unit, global, display) in cases {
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
        editor.set_option("ro", OptionValue::Bool(true)).unwrap();
        let command = if global {
            r":g/^alpha$/3read %:s/\(/X/"
        } else {
            r":$read %:s/\(/X/"
        };
        for ch in command.chars() {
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
        assert!(editor.readonly_read_report_complete());
        let lines = editor
            .readonly_history_message_lines()
            .expect("readonly reports");
        assert_eq!(
            lines[0].display(),
            display,
            "{name} global={global} display"
        );
        let mut report = b"\"~/input".to_vec();
        report.extend_from_slice(unit);
        report.extend_from_slice(b"tail\" [readonly] 3L, 16B");
        assert_eq!(lines[0].bytes(), report, "{name} global={global} bytes");
        assert_eq!(
            editor.readonly_history_messages().unwrap()[0],
            String::from_utf8_lossy(&report),
            "{name} legacy text"
        );
        assert_eq!(
            editor.buffer().text(),
            "alpha\nnext\nlast\nalpha\nnext\nlast"
        );
        editor.handle(Event::Key(Key::Enter));
        assert!(editor.readonly_history_message_lines().is_none());
    }
}
