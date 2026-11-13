use rv_core::ByteText;
use rv_engine::{Editor, Effect, Event, OptionValue};
use std::{
    ffi::OsString,
    os::unix::ffi::{OsStrExt, OsStringExt},
    rc::Rc,
};
fn editor() -> Editor {
    Editor::default().with_ex_handler(Rc::new(rv_ex::Executor))
}
fn value(e: &Editor, name: &str) -> Vec<u8> {
    let OptionValue::Str(value) = e.option(name).unwrap() else {
        panic!("string option")
    };
    value.as_bytes().to_vec()
}
fn run(e: &mut Editor, bytes: &[u8]) -> Vec<Effect> {
    e.execute_ex_text(&ByteText::from_bytes(bytes))
}
#[test]
fn raw_option_values_do_not_turn_into_their_literal_unicode_proxies() {
    let mut e = editor();
    run(&mut e, b"set srr=\xff\xc3\xbf\xc0\xaf");
    assert_eq!(value(&e, "srr"), b"\xff\xc3\xbf\xc0\xaf");
    assert_eq!(e.message(), None);
}
#[test]
fn string_option_operators_use_original_bytes_for_append_prepend_and_removal() {
    let mut e = editor();
    run(&mut e, b"set srr=\xff\xc3\xbf");
    run(&mut e, b"set srr+=\x80");
    run(&mut e, b"set srr^=\xfe");
    run(&mut e, b"set srr-=\xff");
    assert_eq!(value(&e, "srr"), b"\xfe\xc3\xbf\x80");
    assert_eq!(e.message(), None);
}
#[test]
fn escaped_set_syntax_and_bars_keep_each_arguments_byte_provenance() {
    let mut e = editor();
    run(&mut e, b"set srr=\xff\\ \\|\\\"\\\\ | set shq=\x80");
    assert_eq!(value(&e, "srr"), b"\xff |\"\\");
    assert_eq!(value(&e, "shq"), b"\x80");
    assert_eq!(e.message(), None);
}
#[test]
fn environment_expansion_rejoins_raw_words_in_the_same_set_command_and_after_a_bar() {
    for command in [
        b"set sh=$TEST srr=\xff".as_slice(),
        b"set sh=$TEST | set srr=\xff",
    ] {
        let mut e = editor();
        let effects = run(&mut e, command);
        let [
            Effect::ExpandOption {
                request,
                value: unexpanded,
                ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?} {:?}", e.message())
        };
        assert_eq!(unexpanded.as_bytes(), b"$TEST");
        let request = *request;
        assert!(
            e.handle(Event::OptionExpanded {
                request: rv_engine::RequestId(request.0 + 1),
                result: Ok("wrong".into())
            })
            .is_empty()
        );
        e.handle(Event::OptionExpanded {
            request,
            result: Ok(OsString::from_vec(b"/tmp/\xfe".to_vec())),
        });
        assert_eq!(value(&e, "shell"), b"/tmp/\xfe");
        assert_eq!(value(&e, "srr"), b"\xff");
        assert_eq!(e.message(), None);
        assert!(
            e.handle(Event::OptionExpanded {
                request,
                result: Ok("duplicate".into())
            })
            .is_empty()
        );
        assert_eq!(value(&e, "shell"), b"/tmp/\xfe");
    }
}
#[test]
fn a_valid_ascii_prefix_does_not_erase_later_raw_set_values() {
    let mut e = editor();
    run(&mut e, b"set report=9 | set srr=\xff | set report=7");
    assert_eq!(e.option("report"), Some(&OptionValue::Int(7)));
    assert_eq!(value(&e, "srr"), b"\xff");
}
#[test]
fn invalid_raw_arguments_keep_native_error_bytes_instead_of_proxy_unicode() {
    for (command, expected) in [
        (
            b"set absent=\xff".as_slice(),
            b"E518: Unknown option: absent=<ff>".as_slice(),
        ),
        (b"set ambw=\xff", b"E474: Invalid argument: ambw=<ff>"),
        (
            b"set report=\xff",
            b"E521: Number required after =: report=<ff>",
        ),
        (b"set nu=\xff", b"E474: Invalid argument: nu=<ff>"),
    ] {
        let mut e = editor();
        run(&mut e, command);
        assert_eq!(e.message_bytes(), Some(expected));
    }
}
#[test]
fn a_print_pager_preserves_raw_set_arguments_while_waiting_for_the_next_page() {
    let text = (0..40)
        .map(|i| format!("L{i:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut e = Editor::with_text(text).with_ex_handler(Rc::new(rv_ex::Executor));
    run(&mut e, b"%print | set srr=\xff");
    assert!(e.history_output().unwrap().more());
    e.handle(Event::Key(rv_engine::Key::Char(' ')));
    assert_eq!(value(&e, "srr"), b"\xff");
}
