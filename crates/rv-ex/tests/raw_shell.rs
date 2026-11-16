#[path = "../../rv-engine/tests/support/filter_protocol.rs"]
mod filter_protocol;
use rv_engine::{ByteText, Editor, Effect, Event, RequestId, ResolvedFilename};
use std::{os::unix::ffi::OsStrExt, rc::Rc};

fn editor() -> Editor {
    Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}

#[test]
fn literal_shell_arguments_preserve_raw_bytes_for_each_io_mode() {
    for prefix in ["!", "%!", "read !", "read! ", "write !", "read ++bin !"] {
        let mut editor = editor();
        let mut bytes = prefix.as_bytes().to_vec();
        bytes.extend_from_slice(b"printf '\xff\xfe' | cat");
        let effects = editor.execute_ex_text(&ByteText::from_bytes(&bytes));
        let effects = filter_protocol::complete(&mut editor, effects);
        let command = effects.iter().find_map(|effect| match effect {
            Effect::RunShell { command, .. } | Effect::RunFilter { command, .. } => Some(command),
            _ => None,
        });
        assert_eq!(
            command.map(|command| command.as_bytes()),
            Some(b"printf '\xff\xfe' | cat".as_slice()),
            "{prefix}: {effects:?} {:?}",
            editor.message()
        );
        assert_eq!(editor.buffer().text(), "alpha\nnext\nlast");
    }
}

#[test]
fn raw_shell_literals_remain_distinct_from_unicode_and_escaped_tokens() {
    for bytes in [
        b"!printf '\xff'".as_slice(),
        "!printf 'ÿ'".as_bytes(),
        b"!printf '\xc0\xaf'".as_slice(),
        b"!printf '\\%\xff\\#'".as_slice(),
    ] {
        let mut editor = editor();
        let effects = editor.execute_ex_text(&ByteText::from_bytes(bytes));
        let [Effect::RunShell { command, .. }] = effects.as_slice() else {
            panic!("{effects:?} {:?}", editor.message())
        };
        let expected = if bytes.contains(&b'%') {
            b"printf '%\xff#'".as_slice()
        } else {
            &bytes[1..]
        };
        assert_eq!(command.as_bytes(), expected);
    }
}

fn named_editor() -> Editor {
    let mut editor = editor();
    let [Effect::LoadFile { request, .. }] =
        editor.open_file("body.txt".into()).as_slice().to_vec()[..]
    else {
        panic!("load")
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: "alpha\nnext\nlast".into(),
            options: Default::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    editor
}

#[test]
fn filename_io_continuation_retains_raw_shell_text_and_request_ownership() {
    let mut editor = named_editor();
    let effects = editor.execute_ex_text(&ByteText::from_bytes(b"!printf '\xff' %:p:t '\xfe'"));
    let [Effect::ModifyFilename { request, .. }] = effects.as_slice() else {
        panic!("{effects:?} {:?}", editor.message())
    };
    let request = *request;
    let resolved = || ResolvedFilename {
        value: "/work/body.txt".into(),
        absolute: "/work/body.txt".into(),
    };
    assert!(
        editor
            .handle(Event::FilenameResolved {
                request: RequestId(request.0 + 1),
                result: Ok(resolved()),
            })
            .is_empty()
    );
    let effects = editor.handle(Event::FilenameResolved {
        request,
        result: Ok(resolved()),
    });
    let [Effect::RunShell { command, .. }] = effects.as_slice() else {
        panic!("{effects:?} {:?}", editor.message())
    };
    assert_eq!(command.as_bytes(), b"printf '\xff' body.txt '\xfe'");
    assert!(
        editor
            .handle(Event::FilenameResolved {
                request,
                result: Ok(resolved()),
            })
            .is_empty()
    );
}

#[test]
fn raw_filename_modifiers_use_native_replacement_bytes_in_shell_commands() {
    let mut editor = named_editor();
    let before = editor.buffer().text();
    let effects = editor.execute_ex_text(&ByteText::from_bytes(b"!printf %:s/body/\xff/"));
    let [Effect::RunShell { command, .. }] = effects.as_slice() else {
        panic!("{effects:?} {:?}", editor.message())
    };
    assert_eq!(command.as_bytes(), b"printf \xc3\xbf.txt");
    assert_eq!(editor.buffer().text(), before);
}
