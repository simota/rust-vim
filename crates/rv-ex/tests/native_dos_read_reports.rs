use rv_core::{FileFormat, FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use std::rc::Rc;
fn loaded() -> Loaded {
    Loaded {
        text: "alpha\nnext\nlast".into(),
        readonly: false,
        options: FileOptions {
            format: FileFormat::Dos,
            ..FileOptions::default()
        },
        recovery: None,
        roundtrip_warning: false,
        meta: Some(FileMeta {
            len: 19,
            modified: None,
        }),
    }
}
#[test]
fn native_dos_read_reports_preserve_format_flags_in_global_and_diagnostics() {
    let cases: &[(&str, &str)] = include!("fixtures/native_dos_read_reports.rs");
    assert_eq!(cases.len(), 4);
    for &(context, display) in cases {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        editor.set_home_directory(Some("/home/fixture".into()));
        let Effect::LoadFile { request, .. } =
            editor.open_startup_file("/home/fixture/inputAtail".into(), None)[0]
        else {
            panic!("load")
        };
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(loaded()),
        });
        if context.contains("readonly") {
            editor.set_option("ro", OptionValue::Bool(true)).unwrap();
        }
        let mut command = if context.starts_with("global") {
            ":g/^alpha$/3read %".to_owned()
        } else {
            ":$read %".to_owned()
        };
        if context.contains("diagnostic") {
            command.push_str(r":s/\(/X/");
        }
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
        let lines = editor
            .readonly_history_message_lines()
            .or_else(|| editor.history_output().and_then(|out| out.message_lines()))
            .expect("read output");
        let caption = lines
            .iter()
            .find(|line| line.bytes().starts_with(b"\"~/inputAtail"))
            .expect("file report");
        assert_eq!(caption.display(), display, "{context} display");
        assert_eq!(caption.bytes(), display.as_bytes(), "{context} bytes");
        assert_eq!(
            editor.buffer().text(),
            "alpha\nnext\nlast\nalpha\nnext\nlast"
        );
        assert_eq!(editor.file_options().format, FileFormat::Dos);
    }
}
