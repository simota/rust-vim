use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key};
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
fn native_global_read_print_reports_follow_each_previous_output_row() {
    let cases: &[(&str, &[u8], &str, &[&str])] = include!("fixtures/native_global_read_print.rs");
    assert_eq!(cases.len(), 9);
    for &(name, unit, context, display) in cases {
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
        let command = match context {
            "global-repeat" => ":g/^/read %",
            "global-read-print" => ":g/^/read %|print",
            "global-print-read" => ":g/^/print|read %",
            _ => panic!("context"),
        };
        for ch in command.chars() {
            editor.handle(Event::Key(Key::Char(ch)));
        }
        let mut effects = editor.handle(Event::Key(Key::Enter));
        for _ in 0..32 {
            if effects.is_empty() {
                break;
            }
            effects = effects
                .into_iter()
                .flat_map(|effect| match effect {
                    Effect::ContinueInput => editor.handle(Event::ContinueInput),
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
        let output = editor.history_output().expect("global output");
        assert_eq!(output.lines(), display, "{name} {context} display");
        let mut report = b"\"~/input".to_vec();
        report.extend_from_slice(unit);
        report.extend_from_slice(b"tail\" 3L, 16B");
        let lines = output.message_lines().expect("owned output lines");
        let captions: Vec<_> = lines
            .iter()
            .filter(|line| line.bytes().starts_with(b"\"~/input"))
            .collect();
        assert_eq!(
            captions.len(),
            if context == "global-repeat" { 1 } else { 3 }
        );
        for line in captions {
            assert_eq!(line.bytes(), report, "{name} {context} report bytes");
        }
        assert_eq!(
            editor.buffer().text(),
            "alpha\nalpha\nnext\nlast\nnext\nalpha\nnext\nlast\nlast\nalpha\nnext\nlast"
        );
    }
}
