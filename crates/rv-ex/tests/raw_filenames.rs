use rv_engine::{ByteText, Editor, Effect, Event, RequestId, ResolvedFilename};
use std::{
    os::unix::ffi::{OsStrExt, OsStringExt},
    rc::Rc,
};

fn editor() -> Editor {
    Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}

#[test]
fn file_commands_own_the_original_filename_bytes() {
    for command in ["edit ", "read ", "write! ", "wq! ", "edit ++bin "] {
        for name in [
            b"raw\xff.txt".as_slice(),
            "rawÿ.txt".as_bytes(),
            b"raw\xc0\xaf.txt",
        ] {
            let mut editor = editor();
            let mut bytes = command.as_bytes().to_vec();
            bytes.extend_from_slice(name);
            let effects = editor.execute_ex_text(&ByteText::from_bytes(&bytes));
            let path = effects.iter().find_map(|effect| match effect {
                Effect::LoadFile { path, .. }
                | Effect::LoadFileConfigured { path, .. }
                | Effect::SaveFile { path, .. } => Some(path),
                _ => None,
            });
            assert_eq!(
                path.map(|path| path.as_os_str().as_bytes()),
                Some(name),
                "{bytes:?}: {effects:?} {:?}",
                editor.message()
            );
        }
    }
}

#[test]
fn escaping_and_expansion_keep_filename_byte_origin() {
    for (input, expected, expansion) in [
        (
            b"write! raw\\ space\xff".as_slice(),
            b"raw space\xff".as_slice(),
            false,
        ),
        (b"write! \\~raw\xff", b"~raw\xff", false),
        (b"write! +raw\xff", b"+raw\xff", false),
        (b"write! raw\xff*", b"raw\xff*", true),
        (b"write! $ROOT/raw\xff", b"$ROOT/raw\xff", true),
    ] {
        let mut editor = editor();
        let effects = editor.execute_ex_text(&ByteText::from_bytes(input));
        let path = match effects.as_slice() {
            [Effect::SaveFile { path, .. }] if !expansion => path,
            [Effect::ExpandFilename { pattern, .. }] if expansion => pattern,
            _ => panic!("{effects:?} {:?}", editor.message()),
        };
        assert_eq!(path.as_os_str().as_bytes(), expected);
    }
}

fn named_editor() -> Editor {
    let mut editor = editor();
    for name in [b"dir/old\xff.txt".as_slice(), b"dir/current\xfe.txt"] {
        let path = std::ffi::OsString::from_vec(name.to_vec()).into();
        let [Effect::LoadFile { request, .. }] = editor.open_file(path).as_slice().to_vec()[..]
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
    }
    editor
}

#[test]
fn filename_variables_and_lexical_modifiers_keep_non_utf8_names() {
    let initial = named_editor();
    let alternate = initial
        .buffer_number(initial.ex_filename_buffer('#').unwrap())
        .unwrap();
    let current = initial
        .buffer_number(initial.ex_filename_buffer('%').unwrap())
        .unwrap();
    for (argument, expected) in [
        ("%:t.copy".to_owned(), b"current\xfe.txt.copy".as_slice()),
        ("#:t.copy".to_owned(), b"old\xff.txt.copy"),
        ("#0:t.copy".to_owned(), b"old\xff.txt.copy"),
        (format!("#{alternate}:t.copy"), b"old\xff.txt.copy"),
        (format!("#{current}:t.copy"), b"current\xfe.txt.copy"),
    ] {
        let mut editor = named_editor();
        let effects = editor.execute_ex(&format!("write! {argument}"));
        let [Effect::SaveFile { path, .. }] = effects.as_slice() else {
            panic!("{effects:?} {:?}", editor.message())
        };
        assert_eq!(path.as_os_str().as_bytes(), expected, "{argument}");
    }
}

#[test]
fn filename_path_resolution_preserves_raw_suffix_and_request_ownership() {
    let mut editor = named_editor();
    let effects = editor.execute_ex_text(&ByteText::from_bytes(b"write! %:p:t.copy\xff"));
    let [Effect::ResolveFilename { request, path }] = effects.as_slice() else {
        panic!("{effects:?} {:?}", editor.message())
    };
    assert_eq!(path.as_os_str().as_bytes(), b"dir/current\xfe.txt");
    let request = *request;
    let resolved = || {
        let path = std::ffi::OsString::from_vec(b"/work/dir/current\xfe.txt".to_vec());
        ResolvedFilename {
            value: path.clone().into(),
            absolute: path.into(),
        }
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
    assert_eq!(path.as_os_str().as_bytes(), b"current\xfe.txt.copy\xff");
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
fn raw_file_encoding_and_plus_commands_keep_owned_bytes_until_load() {
    for bytes in [
        b"edit ++enc=raw\xff target".as_slice(),
        b"edit +raw\xff target",
    ] {
        let mut editor = named_editor();
        let effects = editor.execute_ex_text(&ByteText::from_bytes(bytes));
        let (request, path, encoding) = match effects.as_slice() {
            [
                Effect::LoadFileConfigured {
                    request,
                    path,
                    options,
                },
            ] => {
                let encoding = options.encoding.clone().unwrap();
                assert_eq!(encoding.name_bytes(), b"raw\xff");
                (*request, path, Some(encoding))
            }
            [Effect::LoadFile { request, path }] => (*request, path, None),
            _ => panic!("{effects:?}"),
        };
        assert_eq!(path.as_os_str().as_bytes(), b"target");
        assert!(editor.command_is_pending());
        let mut effects = editor.handle(Event::FileLoaded {
            request,
            result: Ok(rv_core::Loaded {
                readonly: false,
                text: if encoding.is_some() {
                    ""
                } else {
                    "foo\nnext\nlast"
                }
                .into(),
                options: rv_core::FileOptions {
                    encoding: encoding.clone().unwrap_or(rv_core::Encoding::Utf8),
                    ..Default::default()
                },
                meta: None,
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        for _ in 0..100 {
            if !effects.contains(&Effect::ContinueInput) {
                break;
            }
            effects = editor.handle(Event::ContinueInput);
        }
        if encoding.is_some() {
            assert!(editor.buffer().text().is_empty());
            assert_eq!(editor.file_options().encoding.name_bytes(), b"raw\xff");
            assert!(!editor.command_is_pending());
            continue;
        }
        assert_eq!(editor.buffer().text(), "foo\nnext\nlast");
        assert_eq!(editor.cursor(), (0, 0));
        assert_eq!(
            editor.option("report"),
            Some(&rv_engine::OptionValue::Int(2))
        );
        assert!(
            editor
                .message_bytes()
                .unwrap()
                .ends_with(b"E492: Not an editor command: raw\xff")
        );
        assert!(!editor.command_is_pending());
    }
}
