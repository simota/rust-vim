use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, OptionValue};
use std::rc::Rc;
fn loaded() -> Loaded {
    Loaded {
        text: "alpha\nnext\nlast".into(),
        readonly: true,
        options: FileOptions::default(),
        meta: Some(FileMeta {
            len: 16,
            modified: None,
        }),
        recovery: None,
        roundtrip_warning: false,
    }
}
#[test]
fn startup_read_reports_keep_the_native_total_count_after_filename_diagnostics() {
    let cases: &[(bool, &str)] = include!("fixtures/native_startup_read_counts.rs");
    assert_eq!(cases.len(), 2);
    for &(diagnostic, expected) in cases {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor.set_home_directory(Some("/home/fixture".into()));
        editor.arm_startup_argument("/home/fixture/source".into());
        editor.set_option("ro", OptionValue::Bool(true)).unwrap();
        let mut effects = editor.execute_ex(if diagnostic {
            r"read %:s/\(/X/"
        } else {
            "read %"
        });
        for _ in 0..16 {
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
        let actual = if let Some(lines) = editor.readonly_history_message_lines() {
            lines[0].bytes().to_vec()
        } else {
            editor
                .take_file_read_report_text()
                .expect("read report")
                .to_bytes()
        };
        assert_eq!(actual, expected.as_bytes(), "diagnostic={diagnostic}");
        assert_eq!(
            editor.buffer().text(),
            "alpha\nalpha\nnext\nlast\nnext\nlast"
        );
    }
}
