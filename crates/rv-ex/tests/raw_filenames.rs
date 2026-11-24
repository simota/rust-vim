use rv_engine::{ByteText, Editor, Effect, Event, RequestId, ResolvedFilename};
use std::{
    ffi::OsString,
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

#[test]
fn file_argument_unquotes_separators_before_path_escapes() {
    for (input, name) in [
        (
            b"write! raw\xff\\\\|tail|set nu".as_slice(),
            b"raw\xff|tail".as_slice(),
        ),
        (b"write! raw\xff\\\\\ntail|set nu", b"raw\xff\ntail"),
        (b"write! raw\xff\\\\\"tail|set nu", b"raw\xff\"tail"),
        (b"write! raw\xff\x16|tail|set nu", b"raw\xff\x16|tail"),
        (b"write! raw\xff\\", b"raw\xff\\"),
    ] {
        let mut editor = editor();
        let effects = editor.execute_ex_text(&ByteText::from_bytes(input));
        let [Effect::SaveFile { path, .. }] = effects.as_slice() else {
            panic!("{input:?}: {effects:?} {:?}", editor.message());
        };
        assert_eq!(path.as_os_str().as_bytes(), name, "{input:?}");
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

#[test]
fn file_commands_expand_cursor_tokens_and_keep_their_modifier_policy() {
    for (body, command, expected) in [
        ("(target.txt)", "edit <cfile>", "target.txt"),
        ("dir/old.txt", "read <cfile>:h/new.txt", "dir/new.txt"),
        ("target", "write! <cword>:r.txt", "target:r.txt"),
        ("target.txt", "wq! <cfile><.backup", "target.backup"),
        ("[target].txt", "edit <cWORD>", "[target].txt"),
        ("word\\ space.txt", "read <cfile>", "word\\ space.txt"),
        ("target.txt", "read \\<cfile>", "<cfile>"),
    ] {
        let mut editor = Editor::with_text(body.into()).with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = editor.execute_ex(command);
        let path = effects.iter().find_map(|effect| match effect {
            Effect::LoadFile { path, .. } | Effect::SaveFile { path, .. } => Some(path),
            _ => None,
        });
        assert_eq!(
            path.map(|path| path.as_os_str().as_bytes()),
            Some(expected.as_bytes()),
            "{command} {effects:?} {:?}",
            editor.message()
        );
    }
}

#[test]
fn cursor_filename_expansion_uses_isfname_and_does_not_rescan_metacharacters() {
    let mut editor =
        Editor::with_text("@file[1]#%.txt\nnext".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_ex("set isfname+=@-@,91,93");
    let effects = editor.execute_ex("read <cfile>");
    let [Effect::LoadFile { path, .. }] = effects.as_slice() else {
        panic!("{effects:?} {:?}", editor.message());
    };
    assert_eq!(path.as_os_str().as_bytes(), b"@file[1]#%.txt");
}

#[test]
fn missing_cursor_tokens_prevent_file_operations_and_following_commands() {
    for (token, expected) in [
        ("<cfile>", "E446: No file name under cursor"),
        ("<cword>", "E348: No string under cursor"),
        ("<cWORD>", "E348: No string under cursor"),
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = editor.execute_ex(&format!("read {token} | set number"));
        assert!(effects.is_empty(), "{effects:?}");
        assert_eq!(editor.message(), Some(expected));
        assert_eq!(
            editor.option("number"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
    }
}

#[test]
fn cursor_path_modifiers_reject_an_empty_result_before_appending_a_suffix() {
    for (body, command) in [
        (".hidden", "edit <cfile><.txt"),
        ("target", "read <cfile>:e.txt"),
    ] {
        let mut editor = Editor::with_text(body.into()).with_ex_handler(Rc::new(rv_ex::Executor));
        assert!(editor.execute_ex(command).is_empty());
        assert_eq!(editor.message(), Some("E500: Evaluates to an empty string"));
        assert_eq!(editor.buffer().text(), body);
    }
}

#[test]
fn a_cursor_token_keeps_undecoded_filename_bytes() {
    let mut editor = editor();
    let [Effect::LoadFile { request, .. }] =
        editor.open_file("body".into()).as_slice().to_vec()[..]
    else {
        panic!("expected file request");
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: ByteText::from_bytes(b"raw\xff.txt\n"),
            options: Default::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    let effects = editor.execute_ex("read <cfile>");
    let [Effect::LoadFile { path, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert_eq!(path.as_os_str().as_bytes(), b"raw\xff.txt");
}

#[test]
fn empty_oldfiles_indices_abort_both_file_and_shell_commands() {
    for prefix in ["read ", "!", "read !"] {
        for (token, index) in [
            ("#<1", 1),
            ("#<+02.txt", 2),
            ("#<-1", -1),
            ("#< 1", 1),
            ("#<4294967297", 1),
            ("#<-2147483649", 2147483647),
        ] {
            let mut editor = editor();
            let effects = editor.execute_ex(&format!("{prefix}{token}"));
            let error = format!("E684: list index out of range: {index}");
            assert!(effects.is_empty(), "{prefix}{token}: {effects:?}");
            assert_eq!(editor.message(), Some(error.as_str()));
        }
    }
}

#[test]
fn oldfiles_references_keep_bytes_and_consume_vims_index_syntax() {
    for (command, expected) in [
        ("read #<1", b"directory/raw\xff.txt".as_slice()),
        ("read #<-1", b"two space.txt"),
        ("read #<+1", b"directory/raw\xff.txt+1"),
        ("read #< 1", b"directory/raw\xff.txt 1"),
        ("read #<1:t", b"raw\xff.txt"),
        ("read #<1<.bak", b"directory/raw\xff.bak"),
    ] {
        let mut editor = editor();
        editor.set_oldfiles(
            [
                b"directory/raw\xff.txt".as_slice(),
                b"two space.txt",
                b"three.txt",
            ]
            .map(|name| OsString::from_vec(name.to_vec()).into())
            .to_vec(),
        );
        let effects = editor.execute_ex(command);
        let [Effect::LoadFile { path, .. }] = effects.as_slice() else {
            panic!("{command}: {effects:?}");
        };
        assert_eq!(path.as_os_str().as_bytes(), expected);
    }
}

#[test]
fn an_empty_argument_list_is_distinct_from_an_unset_alternate_file() {
    for command in ["read ##", "write ##", "!echo ##"] {
        let mut editor = editor();
        assert!(editor.execute_ex(command).is_empty(), "{command}");
        assert_eq!(
            editor.message(),
            Some("E500: Evaluates to an empty string"),
            "{command}"
        );
    }
}

#[test]
fn startup_arguments_are_inserted_as_one_file_operand_and_quoted_for_shell() {
    let arguments = [b"dir/a b.txt".as_slice(), b"raw\xff[1]!.txt"]
        .map(|bytes| OsString::from_vec(bytes.to_vec()).into());
    for (command, expected) in [
        ("read ##", b"dir/a b.txt raw\xff[1]!.txt".as_slice()),
        ("read ##:t", b"dir/a b.txt raw\xff[1]!.txt:t"),
        ("read ##<.bak", b"dir/a b.txt raw\xff[1]!.bak"),
    ] {
        let mut editor = editor();
        editor.set_startup_arguments(arguments.to_vec());
        let effects = editor.execute_ex(command);
        let [Effect::LoadFile { path, .. }] = effects.as_slice() else {
            panic!("{command}: {effects:?}");
        };
        assert_eq!(path.as_os_str().as_bytes(), expected);
    }

    let mut editor = editor();
    editor.set_startup_arguments(arguments.to_vec());
    let effects = editor.execute_ex("!echo ##");
    let [Effect::RunShell { command, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert_eq!(command.as_bytes(), b"echo dir/a\\ b.txt raw\xff[1]!.txt");
}

#[test]
fn startup_argument_environment_is_resolved_before_single_file_unquoting() {
    let mut editor = editor();
    editor.set_startup_arguments(vec!["$ROOT/file name.txt".into()]);
    let effects = editor.execute_ex("read ##<.bak");
    let [Effect::ExpandFilenameEnvironment { request, path, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert_eq!(path.as_os_str().as_bytes(), b"$ROOT/file\\ name");
    let expanded = OsString::from_vec(b"raw\xff/file\\ name".to_vec());
    let effects = editor.handle(Event::FilenameResolved {
        request: *request,
        result: Ok(ResolvedFilename::from(std::path::PathBuf::from(expanded))),
    });
    let [Effect::LoadFile { path, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert_eq!(path.as_os_str().as_bytes(), b"raw\xff/file name.bak");
}

#[test]
fn replacement_wildcards_join_an_explicit_glob_without_starting_one_on_their_own() {
    let name = b"raw\xff[1]?*";
    let mut literal = editor();
    literal.set_oldfiles(vec![OsString::from_vec(name.to_vec()).into()]);
    let effects = literal.execute_ex("read #<1");
    let [Effect::LoadFile { path, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert_eq!(path.as_os_str().as_bytes(), name);

    let mut explicit = editor();
    explicit.set_oldfiles(vec![OsString::from_vec(name.to_vec()).into()]);
    let effects = explicit.execute_ex("read #<1*.txt");
    let [Effect::ExpandFilename { pattern, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert_eq!(pattern.as_os_str().as_bytes(), b"raw\xff[1]?**.txt");
}
