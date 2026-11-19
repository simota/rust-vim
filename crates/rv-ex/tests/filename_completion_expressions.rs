use rv_engine::{ByteText, Editor, Effect, Event, ExHandler, Key, OptionValue};
use std::{ffi::OsString, os::unix::ffi::OsStringExt, rc::Rc};
fn load(editor: &mut Editor, name: &[u8]) {
    let effects = editor.open_file(OsString::from_vec(name.to_vec()).into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: "alpha second\n".into(),
            options: Default::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
}
fn editor() -> Editor {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    load(&mut e, b"alternate.txt");
    load(&mut e, b"dir space/raw\xff.rs");
    e
}
#[test]
fn pure_completion_variable_resolution_preserves_names_and_buffer_numbers() {
    let e = editor();
    let alternate = e.buffer_number(e.ex_filename_buffer('#').unwrap()).unwrap();
    let current = e.buffer_number(e.ex_filename_buffer('%').unwrap()).unwrap();
    for (pattern, expected, used) in [
        ("%:p".to_owned(), b"dir space/raw\xff.rs".as_slice(), 1),
        ("#0:r".to_owned(), b"alternate.txt", 2),
        (
            format!("#{alternate}:h"),
            b"alternate.txt",
            1 + alternate.to_string().len(),
        ),
        (
            format!("#{current}"),
            b"dir space/raw\xff.rs",
            1 + current.to_string().len(),
        ),
    ] {
        let expression = rv_ex::Executor
            .completion_filename_expression(&e, &pattern.into())
            .unwrap();
        assert_eq!(expression.value.to_bytes(), expected);
        assert_eq!(expression.used, used);
        assert!(!expression.unnamed);
        assert!(expression.allow_modifiers);
    }
    for pattern in ["prefix%", "\\%", "#99999", "<unknown>"] {
        assert!(
            rv_ex::Executor
                .completion_filename_expression(&e, &pattern.into())
                .is_none(),
            "{pattern}"
        );
    }
}
#[test]
fn pure_completion_cursor_tokens_keep_their_modifier_policy() {
    let e = editor();
    for (pattern, used, allow_modifiers) in [
        ("<cword>:r", 7, false),
        ("<cWORD>", 7, false),
        ("<cfile>:r", 7, true),
    ] {
        let expression = rv_ex::Executor
            .completion_filename_expression(&e, &pattern.into())
            .unwrap();
        assert_eq!(expression.value.to_bytes(), b"alpha");
        assert_eq!(expression.used, used);
        assert_eq!(expression.allow_modifiers, allow_modifiers);
    }
    let unnamed = Editor::default();
    assert!(
        rv_ex::Executor
            .completion_filename_expression(&unnamed, &"%".into())
            .unwrap()
            .unnamed
    );
    assert!(
        rv_ex::Executor
            .completion_filename_expression(&unnamed, &"#".into())
            .is_none()
    );
}

#[test]
fn argument_list_completion_preserves_globs_and_literal_modifier_suffixes() {
    let mut e = editor();
    for pattern in ["##*", "#<1*"] {
        assert!(
            rv_ex::Executor
                .completion_filename_expression(&e, &pattern.into())
                .is_none()
        );
    }
    e.set_startup_arguments(
        [b"a b".as_slice(), b"raw\xff[1].txt"]
            .map(|name| OsString::from_vec(name.to_vec()).into())
            .to_vec(),
    );
    for (pattern, expected) in [
        ("##*", b"a\\ b raw\xff[1].txt*".as_slice()),
        ("##:t*", b"a\\ b raw\xff[1].txt:t*"),
        ("##<.bak*", b"a\\ b raw\xff[1].bak*"),
    ] {
        let pattern = ByteText::from(pattern);
        let expression = rv_ex::Executor
            .completion_filename_expression(&e, &pattern)
            .unwrap();
        let value = rv_ex::expand_completion_filename_pattern(
            &pattern,
            Some(&expression),
            false,
            |_, _| panic!("argument list expansion does not require a path modifier"),
        );
        assert_eq!(value, expected);
    }
}
#[test]
fn shell_quote_in_completion_uses_the_requested_shell() {
    let mut e = editor();
    load(&mut e, b"left\\right.txt");
    e.set_option("shell", OptionValue::Str("/bin/fish".into()))
        .unwrap();
    let effects = ":e %:S\t"
        .chars()
        .flat_map(|c| e.handle(Event::Key(Key::Char(c))))
        .collect::<Vec<_>>();
    let [
        Effect::CompleteFilename {
            pattern, context, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}");
    };
    e.set_option("shell", OptionValue::Str("/bin/sh".into()))
        .unwrap();
    let expanded = rv_ex::expand_completion_filename_pattern_with_shell(
        pattern,
        context.expression.as_ref(),
        context.ignore_case,
        context.shell.as_os_str(),
        |_, _| panic!("shell quoting does not require a path modifier"),
    );
    assert_eq!(expanded, b"'left\\\\right.txt'");
}

#[test]
fn real_input_requests_own_the_expression_home_and_substitution_case_setting() {
    let mut e = editor();
    e.set_home_directory(Some("/fixture/home".into()));
    e.set_option("ic", OptionValue::Bool(true)).unwrap();
    let effects = ":e %:p\t"
        .chars()
        .flat_map(|c| e.handle(Event::Key(Key::Char(c))))
        .collect::<Vec<_>>();
    let [
        Effect::CompleteFilename {
            pattern, context, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(pattern, &ByteText::from("%:p"));
    e.set_home_directory(Some("/later".into()));
    e.set_option("ic", OptionValue::Bool(false)).unwrap();
    assert_eq!(
        context.expression.as_ref().unwrap().value.to_bytes(),
        b"dir space/raw\xff.rs"
    );
    assert_eq!(
        context.home_directory.as_deref(),
        Some(std::path::Path::new("/fixture/home"))
    );
    assert!(context.ignore_case);
}
