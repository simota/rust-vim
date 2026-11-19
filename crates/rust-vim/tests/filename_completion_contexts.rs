use rust_vim::fileio::{ExpansionControl, complete_filename_candidates};
use rv_core::ByteText;
use rv_engine::{CommandLineCompletion, Editor, ExHandler, FilenameCompletionContext, OptionValue};
use std::{fs, os::unix::ffi::OsStringExt};
#[test]
fn filename_completion_contexts_match_all_native_isfname_and_quote_cases() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/filename_context_files.json")).unwrap();
    let dir = tempfile::tempdir().unwrap();
    for (name, entry) in fixture.as_object().unwrap() {
        let bytes: Vec<u8> = name
            .as_bytes()
            .chunks_exact(2)
            .map(|s| u8::from_str_radix(std::str::from_utf8(s).unwrap(), 16).unwrap())
            .collect();
        let path = dir.path().join(std::ffi::OsString::from_vec(bytes));
        if entry["directory"].as_bool().unwrap() {
            fs::create_dir_all(path).unwrap();
        } else {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"fixture\n").unwrap();
        }
    }
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/filename_completion_contexts.json")).unwrap();
    assert_eq!(cases.len(), 532);
    let mut mismatches = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let mut e = Editor::default();
        e.set_option(
            "isfname",
            OptionValue::Str(case["isfname"].as_str().unwrap().into()),
        )
        .unwrap();
        let command = case["command"].as_str().unwrap();
        let completion = rv_ex::Executor.complete_command_line_text(&e, &command.into());
        let actual = match completion {
            CommandLineCompletion::Files { start, pattern } => {
                assert_eq!(
                    ByteText::from(command)
                        .slice(start..command.len())
                        .to_bytes(),
                    pattern.to_bytes()
                );
                let context = FilenameCompletionContext {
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
                    expression: None,
                    home_directory: None,
                    ignore_case: false,
                };
                complete_filename_candidates(
                    &pattern,
                    dir.path(),
                    &context,
                    ExpansionControl::default(),
                )
                .map(|v| v.into_iter().map(|s| s.to_bytes()).collect::<Vec<_>>())
            }
            _ => Ok(Vec::new()),
        };
        let expected: Vec<Vec<u8>> = case["expected"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                row.as_array()
                    .unwrap()
                    .iter()
                    .map(|n| n.as_u64().unwrap() as u8)
                    .collect()
            })
            .collect();
        assert_eq!(case["error"], "");
        if actual.as_ref().ok() != Some(&expected) {
            mismatches.push((index, command, actual, expected));
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:#?}");
}
