use rust_vim::fileio::{ExpansionControl, complete_filename_candidates};
use rv_core::ByteText;
use rv_engine::{FilenameCompletionContext, FilenameCompletionExpression};
use std::{
    ffi::OsString,
    fs,
    os::unix::ffi::{OsStrExt, OsStringExt},
};

#[test]
fn native_leading_variables_and_modifiers_preserve_original_candidate_bytes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/filename_completion_expressions.json"
    ))
    .unwrap();
    let bytes = |v: &serde_json::Value| {
        v.as_array()
            .unwrap()
            .iter()
            .map(|b| b.as_u64().unwrap() as u8)
            .collect::<Vec<_>>()
    };
    let base = tempfile::tempdir().unwrap();
    let cwd = base.path().join("expression-fixture");
    fs::create_dir(&cwd).unwrap();
    for name in fixture["names"].as_array().unwrap() {
        let path = cwd.join(OsString::from_vec(bytes(&name["relative_bytes"])));
        if name["directory"].as_bool().unwrap() {
            fs::create_dir_all(path).unwrap();
        } else {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"alpha second\n").unwrap();
        }
    }
    for sibling in ["expression.vim", "expression-fixtures.json"] {
        fs::write(base.path().join(sibling), b"fixture").unwrap();
    }
    let native_root = bytes(&fixture["root_bytes"]);
    let portable = |value: Vec<u8>| match value.strip_prefix(native_root.as_slice()) {
        Some(tail) => [base.path().as_os_str().as_bytes(), tail].concat(),
        None => value,
    };
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 196);
    for case in cases {
        let pattern = case["pattern"].as_str().unwrap();
        let expression = if pattern.starts_with('%') {
            Some((bytes(&case["current"]), 1, true))
        } else if pattern.starts_with('#') && !pattern.starts_with("##") {
            let used = 1 + pattern[1..].bytes().take_while(u8::is_ascii_digit).count();
            let number = pattern[1..used].parse::<i64>().unwrap_or(0);
            if number == 0 && case["alternate_number"].as_i64().unwrap() >= 0
                || number != 0 && case["alternate_number"] == number
            {
                Some((bytes(&case["alternate"]), used, true))
            } else if number != 0 && case["current_number"] == number {
                Some((bytes(&case["current"]), used, true))
            } else {
                None
            }
        } else if let Some(token) = ["<cword>", "<cWORD>", "<cfile>"]
            .iter()
            .find(|token| pattern.starts_with(**token))
        {
            Some((b"alpha".to_vec(), token.len(), *token == "<cfile>"))
        } else if pattern.starts_with("<sfile>") {
            Some((
                [native_root.as_slice(), b"/expression.vim"].concat(),
                7,
                true,
            ))
        } else {
            None
        };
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
            wildignore: "".into(),
            wildignorecase: false,
            fileignorecase: false,
            suffixes: ".bak,~,.o,.h,.info,.swp,.obj".into(),
            home_directory: None,
            ignore_case: false,
            expression: expression.map(|(value, used, allow_modifiers)| {
                FilenameCompletionExpression {
                    unnamed: value.is_empty(),
                    value: ByteText::from_bytes(&portable(value)),
                    used,
                    allow_modifiers,
                }
            }),
        };
        let actual = complete_filename_candidates(
            &pattern.into(),
            &cwd,
            &context,
            ExpansionControl::default(),
        )
        .unwrap();
        let expected = case["bytes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| rv_ex::escape_completion_filename(&ByteText::from_bytes(&portable(bytes(v)))))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected, "Native case {}: {pattern}", case["case"]);
    }
}

#[test]
fn native_home_forms_and_escaped_tilde_keep_their_command_line_meaning() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/filename_completion_home.json")).unwrap();
    let base = tempfile::tempdir().unwrap();
    let home = base.path().join("home");
    let cwd = base.path().join("cwd");
    fs::create_dir_all(home.join("project")).unwrap();
    fs::create_dir_all(cwd.join("~dir")).unwrap();
    for name in ["Cargo.toml", "Cargo.lock"] {
        fs::write(home.join("project").join(name), b"fixture").unwrap();
    }
    for name in ["source", "~literal", "~ spaced", "~.o", "~dir/file"] {
        fs::write(cwd.join(name), b"fixture").unwrap();
    }
    let native_home = fixture["home"].as_str().unwrap().as_bytes();
    let repo = fixture["repo_relative"].as_str().unwrap();
    let portable = |value: Vec<u8>| {
        if let Some(tail) = value.strip_prefix(native_home) {
            let tail = String::from_utf8(tail.to_vec())
                .unwrap()
                .replace(repo, "project");
            [home.as_os_str().as_bytes(), tail.as_bytes()].concat()
        } else if let Some(tail) = value.strip_prefix(format!("~/{repo}").as_bytes()) {
            [b"~/project".as_slice(), tail].concat()
        } else {
            value
        }
    };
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
        home_directory: Some(home.clone()),
        ignore_case: false,
        expression: None,
    };
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 14);
    for case in cases {
        let pattern = case["pattern"].as_str().unwrap().replace(repo, "project");
        context.expression =
            case["current_repo"]
                .as_bool()
                .unwrap()
                .then(|| FilenameCompletionExpression {
                    value: ByteText::from_bytes(
                        home.join("project/Cargo.toml").as_os_str().as_bytes(),
                    ),
                    used: 1,
                    unnamed: false,
                    allow_modifiers: true,
                });
        let actual = complete_filename_candidates(
            &pattern.as_str().into(),
            &cwd,
            &context,
            ExpansionControl::default(),
        )
        .unwrap();
        let expected = case["bytes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| {
                let bytes = value
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|b| b.as_u64().unwrap() as u8)
                    .collect();
                let mut quoted =
                    rv_ex::escape_completion_filename(&ByteText::from_bytes(&portable(bytes)))
                        .to_bytes();
                if pattern.starts_with("\\~") && quoted.starts_with(b"~") {
                    quoted.insert(0, b'\\');
                }
                ByteText::from_bytes(&quoted)
            })
            .collect::<Vec<_>>();
        assert_eq!(
            actual, expected,
            "Native home case {}: {pattern}",
            case["case"]
        );
    }
    context.expression = None;
    assert_eq!(
        complete_filename_candidates(
            &"\\~dir/".into(),
            &cwd,
            &context,
            ExpansionControl::default()
        )
        .unwrap(),
        vec![ByteText::from("\\~dir/file")]
    );
}
