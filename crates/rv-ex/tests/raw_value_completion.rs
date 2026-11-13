use rv_core::ByteText;
use rv_engine::{Editor, Event, Key, OptionValue};
use std::{
    ffi::OsString,
    os::unix::ffi::{OsStrExt, OsStringExt},
    rc::Rc,
};
fn editor(value: &[u8]) -> Editor {
    let mut editor =
        Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    editor
        .set_option("srr", OptionValue::Str(OsString::from_vec(value.to_vec())))
        .unwrap();
    editor
}
fn input(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
    }
}
fn value(editor: &Editor) -> &[u8] {
    let OptionValue::Str(value) = editor.option("srr").unwrap() else {
        panic!("string")
    };
    value.as_bytes()
}
#[test]
fn current_raw_values_escape_without_losing_byte_provenance_and_execute_unchanged() {
    for bytes in [
        b"\xff".as_slice(),
        b"\x80",
        b"\xc0\xaf",
        b"\xc0\x80",
        b"\xc0\xa0",
        b"\xf4\x90\x80\x80",
        b"\xf8\x88\x80\x80\x80",
        b"\xfd\xbf\xbf\xbf\xbf\xbf",
        b"\xff\xcc\x81",
        b"\xff\xc3\xbf",
        b"\xff \t\\\"|Z",
    ] {
        for command in ["set", "setlocal", "setglobal"] {
            let mut editor = editor(bytes);
            input(&mut editor, &format!(":{command} srr=\t"));
            let mut expected = format!("{command} srr=").into_bytes();
            for &byte in bytes {
                if b" \t\\\"|".contains(&byte) {
                    expected.push(b'\\');
                }
                expected.push(byte);
            }
            assert_eq!(editor.command_line_text().unwrap().to_bytes(), expected);
            assert_eq!(value(&editor), bytes);
            input(&mut editor, "\r");
            assert_eq!(value(&editor), bytes);
            assert_eq!(
                editor
                    .register(rv_engine::RegisterName::new(':').unwrap())
                    .unwrap()
                    .text
                    .to_bytes(),
                expected
            );
        }
    }
}
#[test]
fn raw_completion_supports_edit_cancel_and_recall_without_proxy_normalization() {
    let mut editor = editor(b"\xffY");
    input(&mut editor, ":set srr=\t");
    editor.handle(Event::Key(Key::Left));
    input(&mut editor, "X");
    assert_eq!(
        editor.command_line_text().unwrap().to_bytes(),
        b"set srr=\xffXY"
    );
    input(&mut editor, "\x1b:");
    editor.handle(Event::Key(Key::Up));
    assert_eq!(
        editor.command_line_text().unwrap().to_bytes(),
        b"set srr=\xffXY"
    );
    input(&mut editor, "\r");
    assert_eq!(value(&editor), b"\xffXY");
}
#[test]
fn raw_completion_after_a_bar_preserves_the_tail_and_runs_each_set() {
    let mut editor = editor(b"\xff");
    input(&mut editor, ":set report=7 | set srr=\t | set report=9\r");
    assert_eq!(value(&editor), b"\xff");
    assert_eq!(editor.option("report"), Some(&OptionValue::Int(9)));
    assert_eq!(
        editor
            .register(rv_engine::RegisterName::new(':').unwrap())
            .unwrap()
            .text,
        ByteText::from_bytes(b"set report=7 | set srr=\xff | set report=9")
    );
}

#[test]
fn querying_a_raw_composing_value_keeps_display_spacing_separate_from_report_bytes() {
    let mut editor = editor(b"\xff\xcc\x81Y");
    input(&mut editor, ":set srr?\r");
    assert_eq!(editor.presentation_message(), Some("  shellredir=<ff>́ Y"));
    assert_eq!(
        editor.message_bytes(),
        Some(b"  shellredir=<ff>\xcc\x81Y".as_slice())
    );
}
