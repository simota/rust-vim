use rv_engine::{Editor, Effect, OptionValue};
use std::{ffi::OsString, rc::Rc};
fn editor() -> Editor {
    Editor::default().with_ex_handler(Rc::new(rv_ex::Executor))
}
#[test]
fn set_shell_supports_aliases_operators_and_runtime_default() {
    let mut e = editor();
    e.set_option_default("shell", OptionValue::Str("/runtime/sh".into()))
        .unwrap();
    for (command, expected) in [
        ("set sh=/bin/sh", "/bin/sh"),
        ("set shell+=-suffix", "/bin/sh-suffix"),
        ("set sh^=pre-", "pre-/bin/sh-suffix"),
        ("set sh-=pre-", "/bin/sh-suffix"),
        ("set sh&", "/runtime/sh"),
        (r"set sh=/path\ with\ space/sh", "/path with space/sh"),
    ] {
        assert!(e.execute_ex(command).is_empty());
        assert_eq!(
            e.option("shell"),
            Some(&OptionValue::Str(OsString::from(expected))),
            "{command}: {:?}",
            e.message()
        );
    }
}
#[test]
fn expansion_effect_captures_shell_at_request_time() {
    let mut e = editor();
    let effects = e.execute_ex("set sh=/custom/sh | w *.rs");
    let [Effect::ExpandFilename { shell, .. }] = effects.as_slice() else {
        panic!("{effects:?} {:?}", e.message())
    };
    e.set_option("sh", OptionValue::Str("/later/sh".into()))
        .unwrap();
    assert_eq!(shell, std::path::Path::new("/custom/sh"));
}
#[test]
fn invalid_set_aborts_chain_but_keeps_previous_assignments() {
    let mut e = editor();
    assert!(
        e.execute_ex("set sh=/custom/sh unknown=x | w *.rs")
            .is_empty()
    );
    assert!(e.message().is_some());
    assert_eq!(e.option("sh"), Some(&OptionValue::Str("/custom/sh".into())));
}

#[test]
fn shell_query_reports_the_canonical_name_and_wrong_types_are_rejected() {
    let mut e = editor();
    e.execute_ex("set sh=/bin/sh | set sh?");
    assert_eq!(e.message(), Some("  shell=/bin/sh"));
    assert!(e.set_option("sh", OptionValue::Bool(true)).is_err());
    assert_eq!(e.option("sh"), Some(&OptionValue::Str("/bin/sh".into())));
}

#[test]
fn synchronous_set_chain_does_not_recurse() {
    let mut e = editor();
    let command = vec!["set sh=/bin/sh"; 10_000].join(" | ");
    assert!(e.execute_ex(&command).is_empty());
    assert!(e.message().is_none());
    assert_eq!(e.option("sh"), Some(&OptionValue::Str("/bin/sh".into())));
}

#[test]
fn runtime_shell_default_preserves_non_utf8_bytes() {
    use std::os::unix::ffi::OsStringExt;
    let mut e = editor();
    let raw = OsString::from_vec(b"/raw-\xff/sh".to_vec());
    e.set_option_default("shell", OptionValue::Str(raw.clone()))
        .unwrap();
    e.execute_ex("set sh=/other/sh | set sh&");
    let effects = e.execute_ex("w *.rs");
    let [Effect::ExpandFilename { shell, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(shell.as_os_str(), raw);
}

#[test]
fn silent_expansion_skip_resumes_tail_once_and_ignores_stale_ids() {
    use rv_engine::{Event, RequestId};
    let mut e = editor();
    let effects = e.execute_ex("w `false` | set sh=/later/sh | q!");
    let [Effect::ExpandFilename { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let request = *request;
    assert!(
        e.handle(Event::FilenameExpansionSkipped {
            request: RequestId(request.0 + 1)
        })
        .is_empty()
    );
    assert_eq!(
        e.handle(Event::FilenameExpansionSkipped { request }),
        vec![Effect::Quit]
    );
    assert_eq!(e.option("sh"), Some(&OptionValue::Str("/later/sh".into())));
    assert!(
        e.handle(Event::FilenameExpansionSkipped { request })
            .is_empty()
    );
}

#[test]
fn interrupted_expansion_skip_does_not_run_tail() {
    use rv_engine::{Event, Key};
    let mut e = editor();
    let effects = e.execute_ex("w `false` | q!");
    let [Effect::ExpandFilename { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let request = *request;
    assert_eq!(
        e.handle(Event::Key(Key::Char('\x03'))),
        vec![Effect::CancelFilename { request }]
    );
    assert!(
        e.handle(Event::FilenameExpansionSkipped { request })
            .is_empty()
    );
}

#[test]
fn command_flags_are_settable_and_captured_with_shell_requests() {
    let mut e = editor();
    let effects = e.execute_ex(r"set shcf=-c\ -e | w `true`");
    let [Effect::ExpandFilename { command_flag, .. }] = effects.as_slice() else {
        panic!("{effects:?} {:?}", e.message())
    };
    assert_eq!(command_flag, "-c -e");
    // 保留中のExとは独立したAPI更新でも発行済み要求は変わらない。
    e.set_option("shcf", OptionValue::Str("-ec".into()))
        .unwrap();
    assert_eq!(command_flag, "-c -e");
}

#[test]
fn escaped_tab_in_a_typed_set_value_reaches_the_option_parser() {
    use rv_engine::{Event, Key};
    let mut e = editor();
    for c in ":set shcf=-c\\\t-e\r".chars() {
        e.handle(Event::Key(if c == '\r' {
            Key::Enter
        } else {
            Key::Char(c)
        }));
    }
    assert_eq!(e.option("shcf"), Some(&OptionValue::Str("-c\t-e".into())));
}

#[test]
fn shell_quote_options_are_stored_and_expansion_quotes_are_captured() {
    let mut e = editor();
    let effects = e.execute_ex("set shq=x sxq=( sxe=> | w `true`");
    let [
        Effect::ExpandFilename {
            shell_xquote,
            shell_xescape,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?} {:?}", e.message())
    };
    assert_eq!(shell_xquote, "(");
    assert_eq!(shell_xescape, ">");
    assert_eq!(e.option("shq"), Some(&OptionValue::Str("x".into())));
    e.set_option("sxq", OptionValue::Str("other".into()))
        .unwrap();
    assert_eq!(shell_xquote, "(");
}

#[test]
fn tab_in_shell_value_is_not_inserted_as_a_literal_flag_tab() {
    use rv_engine::{Event, Key};
    let mut e = editor();
    for c in ":set sh=\\ \\\t/bin/sh".chars() {
        for effect in e.handle(Event::Key(Key::Char(c))) {
            let Effect::CompleteFilename {
                request, pattern, ..
            } = effect
            else {
                panic!("unexpected completion effect: {effect:?}")
            };
            assert_eq!(pattern.to_bytes(), b"\\ \\");
            assert!(
                e.handle(Event::FilenameCompletionDone {
                    request,
                    result: Ok(Vec::new())
                })
                .is_empty()
            );
        }
    }
    assert_eq!(e.command_line(), Some("set sh=\\ \\/bin/sh"));
}

#[test]
fn expanding_option_assignment_trims_leading_white_but_prepend_preserves_it() {
    let mut e = editor();
    e.execute_ex(r"set sh=\ ");
    assert_eq!(e.option("sh"), Some(&OptionValue::Str("".into())));
    e.execute_ex(r"set sh=\ /bin/sh");
    assert_eq!(e.option("sh"), Some(&OptionValue::Str("/bin/sh".into())));
    e.execute_ex(r"set sh= | set sh^=\ ");
    assert_eq!(e.option("sh"), Some(&OptionValue::Str(" ".into())));
}

#[test]
fn macro_tab_in_shell_value_remains_literal() {
    use rv_engine::{Event, Key, KeySource, QueuedKey};
    let mut e = editor();
    let keys = ":set sh=/bin/sh\\\t-e\r"
        .chars()
        .map(|c| QueuedKey {
            key: if c == '\r' { Key::Enter } else { Key::Char(c) },
            source: KeySource::Macro,
            remap: false,
        })
        .collect();
    e.handle(Event::Input(keys));
    assert_eq!(
        e.option("sh"),
        Some(&OptionValue::Str("/bin/sh\t-e".into()))
    );
}
