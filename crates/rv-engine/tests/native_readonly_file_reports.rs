use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, FileCommand, OptionValue};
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
fn native_readonly_read_report_preserves_warning_cells_and_raw_filename() {
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/native_readonly_file_reports.json")).unwrap();
    assert_eq!(cases.len(), 14);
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
            panic!("initial load")
        };
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(loaded()),
        });
        editor.clear_file_report();
        editor.set_option("ro", OptionValue::Bool(true)).unwrap();
        let effects = editor
            .execute_file_command(FileCommand::Read {
                path: None,
                after: 3,
            })
            .unwrap();
        let [Effect::WarnReadonly { request }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        let effects = editor.handle(Event::ReadonlyWarningDone {
            request: *request,
            interrupted: false,
        });
        let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        editor.handle(Event::FileLoaded {
            request: *request,
            result: Ok(loaded()),
        });
        assert_eq!(
            editor.presentation_message(),
            case["display"].as_str(),
            "{}",
            case["name"]
        );
        let mut report = b"\"~/input".to_vec();
        report.extend(unit);
        report.extend_from_slice(b"tail\" [readonly] 3L, 16B");
        assert_eq!(
            editor.message_bytes(),
            Some(report.as_slice()),
            "{} raw bytes",
            case["name"]
        );
        assert_eq!(
            editor.buffer().text(),
            "alpha\nnext\nlast\nalpha\nnext\nlast"
        );
    }
}
