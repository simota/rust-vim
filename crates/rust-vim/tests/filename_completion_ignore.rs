#[path = "support/readdir_ties.rs"]
mod readdir_ties;
use readdir_ties::order_readdir_ties;
use rust_vim::fileio::{ExpansionControl, complete_filename_candidates};
use rv_core::ByteText;
use rv_engine::FilenameCompletionContext;
use std::{ffi::OsString, fs, os::unix::ffi::OsStringExt};
#[test]
fn native_ignore_regular_expressions_errors_and_raw_names() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/filename_completion_ignore.json")).unwrap();
    let bytes = |v: &serde_json::Value| {
        v.as_array()
            .unwrap()
            .iter()
            .map(|b| b.as_u64().unwrap() as u8)
            .collect::<Vec<_>>()
    };
    let cwd = tempfile::tempdir().unwrap();
    for name in fixture["names"].as_array().unwrap() {
        let path = cwd
            .path()
            .join(OsString::from_vec(bytes(&name["relative_bytes"])));
        if name["directory"].as_bool().unwrap() {
            fs::create_dir_all(path).unwrap();
        } else {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"fixture").unwrap();
        }
    }
    let mut context = FilenameCompletionContext {
        identifiers: rv_engine::IdentifierCharacters::default(),
        filename_characters: Default::default(),
        kind: rv_engine::FilenameCompletionKind::Files,
        search_path: None,
        current_file: None,
        alternate_file: None,
        shell: "/bin/sh".into(),
        command_flag: "-c".into(),
        shell_xquote: "".into(),
        shell_xescape: "".into(),
        suffixes: ".bak,~,.o,.h,.info,.swp,.obj".into(),
        wildignore: "".into(),
        wildignorecase: false,
        fileignorecase: false,
        home_directory: None,
        ignore_case: false,
        expression: None,
    };
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 594);
    let mut failures = Vec::new();
    for case in cases {
        context.wildignore = OsString::from_vec(bytes(&case["wildignore_bytes"]));
        let actual = complete_filename_candidates(
            &ByteText::from_bytes(&bytes(&case["pattern_bytes"])),
            cwd.path(),
            &context,
            ExpansionControl::default(),
        )
        .map(|names| names.into_iter().map(|v| v.to_bytes()).collect::<Vec<_>>())
        .map_err(|e| e.0);
        let error = case["error"].as_str().unwrap();
        let expected = if error.is_empty() {
            Ok(case["bytes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| {
                    rv_ex::escape_completion_filename(&ByteText::from_bytes(&bytes(v))).to_bytes()
                })
                .collect::<Vec<_>>())
        } else {
            Err(error.strip_prefix("Vim(let):").unwrap().to_owned())
        };
        let (actual, expected) = (
            actual.map(order_readdir_ties),
            expected.map(order_readdir_ties),
        );
        if actual != expected {
            failures.push(format!(
                "case {} pattern {:?} wildignore {:?}: actual {actual:?}, expected {expected:?}",
                case["case"],
                bytes(&case["pattern_bytes"]),
                bytes(&case["wildignore_bytes"])
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} mismatches:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
