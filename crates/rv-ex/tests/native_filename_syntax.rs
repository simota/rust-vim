use rv_engine::{ByteText, Editor, Effect, Event, ExHandler, RequestId, ResolvedFilename};
use std::{
    ffi::OsString,
    os::unix::ffi::{OsStrExt, OsStringExt},
    rc::Rc,
};

fn editor(name: &[u8]) -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.open_file(OsString::from_vec(name.to_vec()).into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: "body\n".into(),
            options: Default::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    editor
}

#[test]
fn native_raw_filename_replacements_request_the_original_output_path() {
    type Case = (&'static str, &'static [u8], &'static [u8], &'static [u8]);
    let cases: &[Case] = include!("fixtures/native_filename_syntax.rs");
    assert_eq!(cases.len(), 24);
    for &(label, source, command, expected) in cases {
        let mut editor = editor(source);
        let before = editor.buffer().text();
        let effects = editor.execute_ex_text(&ByteText::from_bytes(command));
        let [Effect::SaveFile { path, .. }] = effects.as_slice() else {
            panic!("{label}: {effects:?} {:?}", editor.message())
        };
        assert_eq!(path.as_os_str().as_bytes(), expected, "{label}");
        assert_eq!(editor.buffer().text(), before, "{label}");
    }
}

#[test]
fn native_raw_modifier_bytes_are_shared_with_completion_and_shell_expansion() {
    type Case = (&'static str, &'static [u8], &'static [u8], &'static [u8]);
    let cases: &[Case] = include!("fixtures/native_filename_syntax.rs");
    assert_eq!(cases.len(), 24);
    for &(label, source, command, expected) in cases {
        let pattern = ByteText::from_bytes(command.strip_prefix(b"write! ").unwrap());
        let mut editor = editor(source);
        let expression = rv_ex::Executor
            .completion_filename_expression(&editor, &pattern)
            .unwrap();
        let actual = rv_ex::expand_completion_filename_pattern(
            &pattern,
            Some(&expression),
            false,
            |_, _| panic!("unexpected I/O: {label}"),
        );
        assert_eq!(actual, expected, "{label}");
        let mut shell = b"!printf ".to_vec();
        shell.extend(pattern.to_bytes());
        shell.extend(b":S");
        let effects = editor.execute_ex_text(&ByteText::from_bytes(&shell));
        let [Effect::RunShell { command, .. }] = effects.as_slice() else {
            panic!("{label}: {effects:?} {:?}", editor.message())
        };
        let mut quoted = b"printf '".to_vec();
        quoted.extend(expected);
        quoted.push(b'\'');
        assert_eq!(command.as_os_str().as_bytes(), quoted, "{label}");
    }
}

#[test]
fn raw_modifier_fields_survive_path_resolution_and_ignore_stale_results() {
    let mut editor = editor(b"a.foo");
    let effects = editor.execute_ex_text(&ByteText::from_bytes(b"write! %:p:t:s/a/\xff/"));
    let [Effect::ResolveFilename { request, path }] = effects.as_slice() else {
        panic!("{effects:?} {:?}", editor.message())
    };
    assert_eq!(path.as_os_str().as_bytes(), b"a.foo");
    let request = *request;
    let resolved = || ResolvedFilename {
        value: "/work/a.foo".into(),
        absolute: "/work/a.foo".into(),
    };
    assert!(
        editor
            .handle(Event::FilenameResolved {
                request: RequestId(request.0 + 1),
                result: Ok(resolved())
            })
            .is_empty()
    );
    let effects = editor.handle(Event::FilenameResolved {
        request,
        result: Ok(resolved()),
    });
    let [Effect::SaveFile { path, .. }] = effects.as_slice() else {
        panic!("{effects:?} {:?}", editor.message())
    };
    assert_eq!(path.as_os_str().as_bytes(), b"\xc3\xbf.foo");
    assert!(
        editor
            .handle(Event::FilenameResolved {
                request,
                result: Ok(resolved())
            })
            .is_empty()
    );
}

#[test]
fn raw_modifier_delimiters_save_the_native_literal_suffix_and_finish_the_request() {
    let mut editor = editor(b"a.foo");
    let before = editor.buffer().text();
    let effects = editor.execute_ex_text(&ByteText::from_bytes(b"write! %:s\xffa\xffX\xff"));
    let [
        Effect::SaveFile {
            request,
            path,
            snapshot,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?} {:?}", editor.message());
    };
    assert_eq!(path.as_os_str().as_bytes(), b"a.foo:s\xffa\xffX\xff");
    assert_eq!(editor.buffer().text(), before);
    assert!(editor.command_is_pending());
    editor.handle(Event::FileSaved {
        request: *request,
        result: Ok(rv_core::SavedMeta {
            report: None,
            new_file: true,
            meta: rv_core::FileMeta {
                len: snapshot.byte_text().to_bytes().len() as u64,
                modified: None,
            },
            version: snapshot.version(),
        }),
    });
    assert!(!editor.command_is_pending());
    assert_eq!(editor.buffer().text(), before);
    assert_eq!(
        editor.ex_filename('%').unwrap().as_os_str().as_bytes(),
        b"a.foo"
    );
}
