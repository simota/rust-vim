#![cfg(unix)]
use rv_core::{FileMeta, FileOptions, Loaded, SavedMeta};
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
fn native_range_io_reports_retain_question_and_opening_screen_state() {
    type Case = (&'static str, &'static [u8], &'static str, &'static str);
    let cases: &[Case] = include!("fixtures/native_range_file_reports.rs");
    assert_eq!(cases.len(), 28);
    for &(name, unit, mode, display) in cases {
        for initialized in [false, true] {
            if initialized && mode == "read" {
                continue;
            }
            let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
            editor.handle(Event::Resize { cols: 80, rows: 24 });
            editor.set_home_directory(Some("/home/fixture".into()));
            let mut path_bytes = b"/home/fixture/input".to_vec();
            path_bytes.extend_from_slice(unit);
            path_bytes.extend_from_slice(b"tail");
            let Effect::LoadFile { request, .. } =
                editor.open_startup_file(std::ffi::OsString::from_vec(path_bytes).into(), None)[0]
            else {
                panic!("load")
            };
            editor.handle(Event::FileLoaded {
                request,
                result: Ok(loaded()),
            });
            let command = if mode == "read" {
                ":3,1read %"
            } else {
                ":3,1write!"
            };
            for c in command.chars() {
                editor.handle(Event::Key(Key::Char(c)));
            }
            editor.handle(Event::Key(Key::Enter));
            assert!(editor.range_confirmation_is_pending());
            let effects = editor.handle(Event::Key(Key::Char('y')));
            for effect in effects {
                match effect {
                    Effect::LoadFile { request, .. }
                    | Effect::LoadFileConfigured { request, .. } => {
                        editor.handle(Event::FileLoaded {
                            request,
                            result: Ok(loaded()),
                        });
                    }
                    Effect::SaveFile {
                        request, snapshot, ..
                    } => {
                        if initialized {
                            editor.handle(Event::FileWriteInitialized { request });
                        }
                        editor.handle(Event::FileSaved {
                            request,
                            result: Ok(SavedMeta {
                                meta: FileMeta {
                                    len: 16,
                                    modified: None,
                                },
                                version: snapshot.version(),
                                new_file: false,
                                report: None,
                            }),
                        });
                    }
                    other => panic!("{other:?}"),
                }
            }
            assert_eq!(
                editor.presentation_message(),
                Some(display),
                "{} {mode} initialized={initialized}",
                name
            );
            let mut report = b"\"~/input".to_vec();
            report.extend(unit);
            report.extend_from_slice(b"tail\" 3L, 16B");
            if mode == "write" {
                report.extend_from_slice(b" written")
            };
            assert_eq!(editor.message_bytes(), Some(report.as_slice()));
        }
    }
}
