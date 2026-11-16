#![cfg(unix)]
use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event};
use serde_json::Value;
use std::os::unix::ffi::OsStringExt;

#[test]
fn native_startup_file_report_preserves_raw_names_and_left_truncation() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/native_file_reports.json")).unwrap();
    assert_eq!(cases.len(), 42);
    for case in cases {
        let mut editor = Editor::default();
        editor.handle(Event::Resize {
            cols: case["cols"].as_u64().unwrap() as u16,
            rows: 24,
        });
        editor.set_home_directory(Some("/home/fixture".into()));
        let mut name = b"/home/fixture/input".to_vec();
        if case["long"].as_bool().unwrap() {
            name.extend(std::iter::repeat_n(b'a', 65));
        }
        name.extend(serde_json::from_value::<Vec<u8>>(case["unit"].clone()).unwrap());
        name.extend_from_slice(b"tail");
        let path = std::ffi::OsString::from_vec(name).into();
        let Effect::LoadFile { request, .. } = editor.open_startup_file(path, None)[0] else {
            panic!("load")
        };
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(Loaded {
                text: "alpha\nnext\nlast".into(),
                readonly: false,
                options: FileOptions::default(),
                recovery: None,
                roundtrip_warning: false,
                meta: Some(FileMeta {
                    len: 16,
                    modified: None,
                }),
            }),
        });
        assert_eq!(
            editor.presentation_message(),
            case["footer"].as_str(),
            "{} cols{}",
            case["name"],
            case["cols"]
        );
        assert!(editor.message_keeps_text_cursor());
        assert!(!editor.command_needs_response());
        assert_eq!(editor.cursor(), (0, 0));
        if case["cols"] == 80 {
            let mut report = b"\"~/input".to_vec();
            report.extend(serde_json::from_value::<Vec<u8>>(case["unit"].clone()).unwrap());
            report.extend_from_slice(b"tail\" 3L, 16B");
            assert_eq!(editor.message_bytes(), Some(report.as_slice()));
            assert_eq!(
                editor.take_file_read_report_text().unwrap().to_bytes(),
                report
            );
            assert!(editor.take_file_read_report_text().is_none());
        }
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        assert!(editor.file_message_echo().is_none());
    }
}
