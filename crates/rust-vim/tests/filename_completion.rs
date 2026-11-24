use rust_vim::fileio::{ExpansionControl, ExpansionRegistry, complete_filename_candidates};
use rv_core::ByteText;
use rv_engine::{FilenameCompletionContext, RequestId};
use std::{
    ffi::OsString,
    fs,
    os::unix::ffi::{OsStrExt, OsStringExt},
    time::Duration,
};
fn context() -> FilenameCompletionContext {
    FilenameCompletionContext {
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
    }
}
#[test]
fn filesystem_completion_orders_default_suffixes_and_adds_directory_slashes() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["alpha.o", "alpine", "alpha.bak", "alpha"] {
        fs::write(dir.path().join(name), b"x").unwrap();
    }
    fs::create_dir(dir.path().join("al-dir")).unwrap();
    let values = complete_filename_candidates(
        &"al".into(),
        dir.path(),
        &context(),
        ExpansionControl::default(),
    )
    .unwrap();
    assert_eq!(
        values.iter().map(|v| v.as_str()).collect::<Vec<_>>(),
        ["al-dir/", "alpha", "alpine", "alpha.bak", "alpha.o"]
    );
}
#[test]
fn filesystem_completion_returns_quoted_original_filename_bytes() {
    let dir = tempfile::tempdir().unwrap();
    for name in [b"a b".as_slice(), b"bad\xff".as_slice()] {
        fs::write(dir.path().join(OsString::from_vec(name.to_vec())), b"x").unwrap();
    }
    let values = complete_filename_candidates(
        &"a".into(),
        dir.path(),
        &context(),
        ExpansionControl::default(),
    )
    .unwrap();
    assert_eq!(values[0].to_bytes(), b"a\\ b");
    let values = complete_filename_candidates(
        &"bad".into(),
        dir.path(),
        &context(),
        ExpansionControl::default(),
    )
    .unwrap();
    assert_eq!(values[0].to_bytes(), b"bad\xff");
    let actual = dir.path().join(OsString::from_vec(values[0].to_bytes()));
    assert_eq!(actual.file_name().unwrap().as_bytes(), b"bad\xff");
    assert_eq!(fs::read(actual).unwrap(), b"x");
}

#[test]
fn special_shell_patterns_keep_dollars_literal_during_completion() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("alpha-expanded"), b"x").unwrap();
    let literal = dir.path().join("${PWD}");
    fs::create_dir(&literal).unwrap();
    fs::write(literal.join("alpha-literal"), b"x").unwrap();

    let candidate = rv_ex::escape_completion_filename(&"${PWD}/alpha-literal".into());
    let values = complete_filename_candidates(
        &"${PWD}/al".into(),
        dir.path(),
        &context(),
        ExpansionControl::default(),
    )
    .unwrap();
    assert_eq!(values, [candidate]);
}
#[test]
fn cancelled_expansion_lease_cannot_return_partial_candidates() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("alpha"), b"x").unwrap();
    let registry = ExpansionRegistry::default();
    let id = RequestId(35);
    let lease = registry.begin(id).unwrap();
    registry.cancel(id);
    assert!(
        complete_filename_candidates(
            &ByteText::from("al"),
            dir.path(),
            &context(),
            lease.control(Duration::from_secs(10))
        )
        .is_err()
    );
}

#[test]
fn native_filename_policies_preserve_byte_order() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/filename_completion_options.json")).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let bytes = |v: &serde_json::Value| {
        v.as_array()
            .unwrap()
            .iter()
            .map(|b| b.as_u64().unwrap() as u8)
            .collect::<Vec<_>>()
    };
    for name in fixture["names"].as_array().unwrap() {
        let path = dir
            .path()
            .join(OsString::from_vec(bytes(&name["relative_bytes"])));
        if name["directory"].as_bool().unwrap() {
            fs::create_dir_all(path).unwrap();
        } else {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"x").unwrap();
        }
    }
    let mut count = 0;
    for (index, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let mut context = context();
        context.wildignorecase = case["wildignorecase"].as_bool().unwrap();
        context.wildignore = case["wildignore"].as_str().unwrap().into();
        if let Some(value) = case["suffixes"].as_str() {
            context.suffixes = value.into();
        }
        let actual = complete_filename_candidates(
            &case["pattern"].as_str().unwrap().into(),
            dir.path(),
            &context,
            ExpansionControl::default(),
        )
        .unwrap();
        let expected = case["expected"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| rv_ex::escape_completion_filename(&ByteText::from_bytes(&bytes(v))))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected, "Native case {index}: {case}");
        count += 1;
    }
    assert_eq!(count, 260);
}

#[test]
fn native_ignore_diagnostics_retain_candidates_and_do_not_stop_later_regex_filters() {
    use rust_vim::fileio::complete_filename_candidates_with_diagnostics;
    let dir = tempfile::tempdir().unwrap();
    for name in ["alpha", "alpine", "alpha.bak", "alpha.o"] {
        fs::write(dir.path().join(name), b"fixture").unwrap();
    }
    fs::create_dir(dir.path().join("al-dir")).unwrap();
    let all = vec!["al-dir/", "alpha", "alpine", "alpha.bak", "alpha.o"];
    for (pattern, expected, message, count) in [
        ("{", all.clone(), "E220: Missing }.", 5),
        ("{,*.o", all, "E220: Missing }.", 5),
        (
            "[z-a],*.o",
            vec!["al-dir/", "alpha", "alpine", "alpha.bak"],
            "E944: Reverse range in character class",
            5,
        ),
        (
            "[z-a],*",
            vec![],
            "E944: Reverse range in character class",
            5,
        ),
        ("*,{", vec![], "", 0),
    ] {
        let mut context = context();
        context.wildignore = pattern.into();
        let result = complete_filename_candidates_with_diagnostics(
            &"al".into(),
            dir.path(),
            &context,
            ExpansionControl::default(),
        )
        .unwrap();
        assert_eq!(
            result
                .candidates
                .iter()
                .map(ByteText::as_str)
                .collect::<Vec<_>>(),
            expected,
            "{pattern}"
        );
        assert_eq!(
            result.diagnostics,
            vec![message.to_owned(); count],
            "{pattern}"
        );
    }
}

#[test]
fn fileignorecase_controls_matching_filtering_and_suffix_order_independently() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["Albanana.txt", "ALP.o", "alpha.O", "alpine.c", "Ärger.txt"] {
        fs::write(dir.path().join(name), b"x").unwrap();
    }
    let mut context = context();
    context.suffixes = ".o".into();
    context.fileignorecase = true;
    let complete = |prefix: &str, context: &FilenameCompletionContext| {
        complete_filename_candidates(
            &prefix.into(),
            dir.path(),
            context,
            ExpansionControl::default(),
        )
        .unwrap()
        .into_iter()
        .map(|candidate| candidate.as_str().to_owned())
        .collect::<Vec<_>>()
    };
    assert_eq!(
        complete("a", &context),
        ["Albanana.txt", "alpine.c", "ALP.o", "alpha.O"]
    );
    assert_eq!(complete("ä", &context), ["Ärger.txt"]);
    context.wildignore = "*.o".into();
    assert_eq!(complete("a", &context), ["Albanana.txt", "alpine.c"]);
    context.fileignorecase = false;
    context.wildignorecase = true;
    assert_eq!(
        complete("a", &context),
        ["Albanana.txt", "alpha.O", "alpine.c"]
    );
}
