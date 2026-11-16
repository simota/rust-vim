#![cfg(unix)]
use rv_core::{FileMeta, FileOptions, Loaded, SavedMeta};
use rv_engine::{Editor, Effect, Event, FileCommand};
use serde_json::Value;
use std::os::unix::ffi::OsStringExt;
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
fn native_read_write_edit_reports_keep_filename_bytes_and_native_cells() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/native_file_io_reports.json")).unwrap();
    assert_eq!(cases.len(), 42);
    for case in cases {
        let mut editor = Editor::default();
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        editor.set_home_directory(Some("/home/fixture".into()));
        let unit: Vec<u8> = serde_json::from_value(case["unit"].clone()).unwrap();
        let mut name = b"/home/fixture/input".to_vec();
        name.extend(&unit);
        name.extend_from_slice(b"tail");
        let path = std::ffi::OsString::from_vec(name).into();
        let Effect::LoadFile { request, .. } = editor.open_startup_file(path, None)[0] else {
            panic!("load")
        };
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(loaded()),
        });
        editor.clear_file_report();
        let mode = case["mode"].as_str().unwrap();
        let command = match mode {
            "read" => FileCommand::Read {
                path: None,
                after: 3,
            },
            "write" => FileCommand::Write {
                path: None,
                force: true,
                quit: false,
            },
            "edit" => FileCommand::Edit {
                path: None,
                force: true,
            },
            _ => panic!("mode"),
        };
        let effects = editor.execute_file_command(command).unwrap();
        for effect in effects {
            match effect {
                Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. } => {
                    editor.handle(Event::FileLoaded {
                        request,
                        result: Ok(loaded()),
                    });
                }
                Effect::SaveFile {
                    request, snapshot, ..
                } => {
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
            case["display"].as_str(),
            "{} {mode}",
            case["name"]
        );
        let mut report = b"\"~/input".to_vec();
        report.extend(unit);
        report.extend_from_slice(b"tail\" 3L, 16B");
        if mode == "write" {
            report.extend_from_slice(b" written")
        };
        assert_eq!(
            editor.message_bytes(),
            Some(report.as_slice()),
            "{} {mode} bytes",
            case["name"]
        );
        assert_eq!(
            editor.buffer().text(),
            if mode == "read" {
                "alpha\nnext\nlast\nalpha\nnext\nlast"
            } else {
                "alpha\nnext\nlast"
            }
        );
    }
}
