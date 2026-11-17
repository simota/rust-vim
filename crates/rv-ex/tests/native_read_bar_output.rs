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
struct Case {
    name: &'static str,
    unit: &'static [u8],
    readonly: bool,
    display: &'static str,
    tail: &'static str,
    output: &'static str,
}
#[test]
fn read_report_and_following_output_share_one_acknowledgement() {
    let cases: &[Case] = include!("fixtures/native_read_bar_output.rs");
    assert_eq!(cases.len(), 4);
    for &Case {
        name,
        unit,
        readonly,
        display,
        tail,
        output,
    } in cases
    {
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
        let command = format!(":$read %|{tail}");
        for ch in command.chars() {
            editor.handle(Event::Key(Key::Char(ch)));
        }
        assert_eq!(editor.command_line_display_rows(), 1);
        let mut effects = editor.handle(Event::Key(Key::Enter));
        assert_eq!(
            editor.wrapped_file_read_scroll(),
            0,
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
        let mut report = b"\"~/input".to_vec();
        report.extend_from_slice(unit);
        report.extend_from_slice(if readonly {
            b"tail\" [readonly] 3L, 16B"
        } else {
            b"tail\" 3L, 16B"
        });
        let history = editor
            .history_output()
            .expect("file report and tail output need one ACK");
        assert_eq!(history.lines(), &[display, output]);
        assert_eq!(history.message_lines().unwrap()[0].bytes(), report);
        editor.handle(Event::Key(Key::Enter));
        assert!(editor.history_output().is_none());
        assert_eq!(
            editor.buffer().text(),
            "alpha\nnext\nlast\nalpha\nnext\nlast"
        );
    }
}
