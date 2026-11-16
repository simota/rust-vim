#![cfg(unix)]
use rust_vim::config::{ConfigEntry, Startup};
use rv_engine::{Editor, Effect, Event};
use serde_json::Value;
use std::os::unix::ffi::OsStringExt;

#[test]
fn diagnostics_before_open_do_not_decode_the_following_filename_report() {
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../rv-engine/tests/fixtures/native_file_reports.json"
    ))
    .unwrap();
    for name in [
        "ff",
        "surrogate",
        "above",
        "five",
        "six",
        "unicode",
        "ascii",
    ] {
        let case = cases
            .iter()
            .find(|case| case["name"] == name && case["cols"] == 80)
            .unwrap();
        let unit: Vec<u8> = serde_json::from_value(case["unit"].clone()).unwrap();
        let directory = tempfile::tempdir().unwrap();
        let mut basename = b"input".to_vec();
        basename.extend_from_slice(&unit);
        basename.extend_from_slice(b"tail");
        let path = directory
            .path()
            .join(std::ffi::OsString::from_vec(basename));
        let original = b"alpha\nnext\nlast\n";
        std::fs::write(&path, original).unwrap();
        let mut editor = Editor::default();
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        editor.set_home_directory(Some(directory.path().into()));
        let mut startup = Startup::new(
            "init.vim".into(),
            vec![ConfigEntry::Diagnostic {
                line: 1,
                message: "diagnostic".into(),
            }],
            Some(path.clone()),
        );
        let effects = startup.poll(&mut editor);
        let request = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::LoadFile { request, .. } => Some(*request),
                _ => None,
            })
            .unwrap();
        startup.handle(
            &mut editor,
            Event::FileLoaded {
                request,
                result: rust_vim::fileio::load_file(&path),
            },
        );
        assert!(startup.is_complete());
        let output = editor.history_output().unwrap();
        assert_eq!(
            output.lines().last().unwrap(),
            case["footer"].as_str().unwrap(),
            "{name} display"
        );
        let mut expected = b"\"~/input".to_vec();
        expected.extend(unit);
        expected.extend_from_slice(b"tail\" 3L, 16B");
        assert_eq!(
            output.message_lines().unwrap().last().unwrap().bytes(),
            expected,
            "{name} bytes"
        );
        assert_eq!(std::fs::read(path).unwrap(), original);
        assert_eq!(editor.buffer().text(), "alpha\nnext\nlast");
    }
}
