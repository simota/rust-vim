use rv_engine::{Editor, Effect, Event, RequestId};
use std::{path::PathBuf, rc::Rc};
fn load(e: &mut Editor, path: PathBuf) {
    let [Effect::LoadFile { request, .. }] = e.open_file(path).as_slice().to_vec()[..] else {
        panic!("load")
    };
    e.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            text: "foo/path.txt word".into(),
            options: Default::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
}
fn editor() -> Editor {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    load(&mut e, "alternate.txt".into());
    load(&mut e, "two !words.tar.gz".into());
    e
}
fn shell(e: &mut Editor, command: &str) -> (RequestId, std::ffi::OsString) {
    let effects = e.execute_ex(command);
    let [
        Effect::RunShell {
            request, command, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?} {:?}", e.message())
    };
    (*request, command.clone())
}
#[test]
fn shell_filenames_are_literal_insertions_before_history_expansion() {
    let mut e = editor();
    let (id, command) = shell(&mut e, "!printf % # #0 #1 #2");
    assert_eq!(
        command,
        "printf two !words.tar.gz alternate.txt alternate.txt alternate.txt two !words.tar.gz"
    );
    use std::os::unix::process::ExitStatusExt;
    e.handle(Event::ShellDone {
        request: id,
        result: Ok(std::process::ExitStatus::from_raw(0)),
    });
    load(&mut e, "changed.txt".into());
    assert_eq!(shell(&mut e, "!!").1, command);
}
#[test]
fn shell_filename_modifiers_preserve_quotes_and_unknown_suffixes() {
    for (input, expected) in [
        ("%:h", "."),
        ("%:t:r", "two !words.tar"),
        ("%:e", "gz"),
        ("%:S", "'two !words.tar.gz'"),
        ("%:notamod", "two !words.tar.gz:notamod"),
        (r"\%", "%"),
        (r"\\%", r"\%"),
        (r"\\\%", r"\\%"),
    ] {
        let mut e = editor();
        assert_eq!(
            shell(&mut e, &format!("!printf {input}")).1,
            format!("printf {expected}").as_str(),
            "{input}"
        );
    }
}
#[test]
fn shell_absolute_modifiers_resume_each_operand_before_running() {
    let mut e = editor();
    let effects = e.execute_ex("!printf %:p:h #:p:t");
    let [
        Effect::ModifyFilename {
            request,
            path,
            modifiers,
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(path, &PathBuf::from("two !words.tar.gz"));
    assert_eq!(modifiers, ":p");
    let effects = e.handle(Event::FilenameResolved {
        request: *request,
        result: Ok(rv_engine::ResolvedFilename {
            value: "/dir/two !words.tar.gz".into(),
            absolute: "/dir/two !words.tar.gz".into(),
        }),
    });
    let [
        Effect::ModifyFilename {
            request,
            path,
            modifiers,
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(path, &PathBuf::from("alternate.txt"));
    assert_eq!(modifiers, ":p");
    let effects = e.handle(Event::FilenameResolved {
        request: *request,
        result: Ok(rv_engine::ResolvedFilename {
            value: "/dir/alternate.txt".into(),
            absolute: "/dir/alternate.txt".into(),
        }),
    });
    assert!(
        matches!(&effects[0],Effect::RunShell {command,..} if command=="printf /dir alternate.txt")
    );
}
#[test]
fn shell_expansion_preserves_non_utf8_names_and_does_not_rescan_markers() {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let mut e = editor();
    load(
        &mut e,
        std::ffi::OsString::from_vec(b"raw\xff!%#.txt".to_vec()).into(),
    );
    let (_, command) = shell(&mut e, "!printf %:r");
    assert_eq!(command.as_bytes(), b"printf raw\xff!%#");
}
#[test]
fn shell_cursor_tokens_and_unavailable_context_have_distinct_results() {
    for (input, expected) in [
        ("<cfile>", "foo/path.txt"),
        ("<cword>", "foo"),
        ("<cWORD>", "foo/path.txt"),
        (r"\<cfile>", "<cfile>"),
    ] {
        let mut e = editor();
        assert_eq!(
            shell(&mut e, &format!("!printf {input}")).1,
            format!("printf {expected}").as_str()
        );
    }
    let mut e = editor();
    assert!(e.execute_ex("!printf <afile>").is_empty());
    assert!(e.message().is_some());
}

#[test]
fn shell_word_tokens_keep_modifier_text_but_file_tokens_consume_it() {
    for (input, expected) in [
        ("<cword>:r", "foo:r"),
        ("<cword>:S", "foo:S"),
        ("<cWORD>:r", "foo/path.txt:r"),
        ("<cfile>:r", "foo/path"),
        ("<cfile>:S", "'foo/path.txt'"),
    ] {
        let mut e = editor();
        assert_eq!(
            shell(&mut e, &format!("!printf {input}")).1,
            format!("printf {expected}").as_str()
        );
    }
}

#[test]
fn shell_cursor_tokens_follow_native_character_classes_and_filename_punctuation() {
    for (text, token, expected) in [
        ("日本foo", "<cword>", "日本"),
        ("foo日本", "<cword>", "foo"),
        ("!!!", "<cword>", "!!!"),
        ("   ???", "<cword>", "???"),
        ("foo:bar.txt", "<cfile>", "foo"),
        ("/tmp/name.txt,", "<cfile>", "/tmp/name.txt"),
        ("file..", "<cfile>", "file.."),
        (
            "http://example.com:80?q=x&y=z",
            "<cfile>",
            "http://example.com:80?q=x&y=z",
        ),
        (r"foo\ bar.txt", "<cfile>", r"foo\ bar.txt"),
    ] {
        let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = e.open_file("input".into());
        let Effect::LoadFile { request, .. } = effects[0] else {
            panic!("load")
        };
        e.handle(Event::FileLoaded {
            request,
            result: Ok(rv_core::Loaded {
                text: text.into(),
                options: Default::default(),
                meta: None,
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        assert_eq!(
            shell(&mut e, &format!("!echo {token}")).1,
            format!("echo {expected}").as_str(),
            "{text} {token}"
        );
    }
}

#[test]
fn cancelled_or_stale_shell_filename_completion_cannot_launch_a_child() {
    let mut e = editor();
    let effects = e.execute_ex("!echo %:p");
    let Effect::ModifyFilename { request, .. } = effects[0] else {
        panic!("modify")
    };
    let completion = |id| Event::FilenameResolved {
        request: id,
        result: Ok(rv_engine::ResolvedFilename {
            value: "/dir/name".into(),
            absolute: "/dir/name".into(),
        }),
    };
    assert!(e.handle(completion(RequestId(request.0 + 1))).is_empty());
    assert!(
        e.handle(Event::TerminalKey(rv_engine::Key::Char('\x03')))
            .iter()
            .all(|effect| !matches!(effect, Effect::RunShell { .. }))
    );
    assert!(!e.command_is_pending());
    assert!(e.handle(completion(request)).is_empty());
    assert_eq!(e.buffer().text(), "foo/path.txt word");
}

#[test]
fn an_unnamed_current_or_numbered_buffer_uses_path_and_head_modifiers() {
    for token in ["%", "#1"] {
        let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = e.execute_ex(&format!("!printf {token}:p:h"));
        let [
            Effect::ModifyFilename {
                request,
                path,
                modifiers,
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?} {:?}", e.message())
        };
        assert_eq!(path, &PathBuf::new());
        assert_eq!(modifiers, ":p");
        let effects = e.handle(Event::FilenameResolved {
            request: *request,
            result: Ok(rv_engine::ResolvedFilename {
                value: "/work/nested/".into(),
                absolute: "/work/nested/".into(),
            }),
        });
        assert!(
            matches!(&effects[..],[Effect::RunShell {command,..}] if command=="printf /work/nested")
        );
        assert_eq!(e.ex_filename('%'), None);
    }
}
#[test]
fn incomplete_unnamed_modifiers_and_missing_buffers_never_launch_a_shell() {
    for token in [
        "%", "%:p", "%:h", "%:h:p", "%:p:t:h", "%<", "#", "#:p:h", "#999:p:h",
    ] {
        let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        assert!(
            e.execute_ex(&format!("!printf {token}")).is_empty(),
            "{token}"
        );
        assert!(e.message().is_some(), "{token}");
        assert!(!e.command_is_pending(), "{token}");
    }
}
#[test]
fn legacy_extension_truncation_leaves_later_modifiers_literal() {
    for (token, expected) in [
        ("%<", "two !words.tar"),
        ("%<:p", "two !words.tar:p"),
        ("%<:S", "two !words.tar:S"),
        ("#<", "alternate"),
    ] {
        let mut e = editor();
        assert_eq!(
            shell(&mut e, &format!("!printf {token}")).1,
            std::ffi::OsString::from(format!("printf {expected}")),
            "{token}"
        );
    }
    let mut e = editor();
    load(&mut e, ".hidden".into());
    assert!(e.execute_ex("!printf %<").is_empty());
    assert!(e.message().is_some());
}
#[test]
fn linux_short_name_after_heads_is_consumed_once_before_the_tail() {
    for (token, expected) in [("%:h:8:t", "."), ("%:h:8:8:t", ".:8:t"), ("%:h:8:S", "'.'")] {
        let mut e = editor();
        assert_eq!(
            shell(&mut e, &format!("!printf {token}")).1,
            std::ffi::OsString::from(format!("printf {expected}")),
            "{token}"
        );
    }
}
#[test]
fn the_first_edit_names_the_initial_buffer_and_records_it_as_the_alternate() {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let initial = e.ex_filename_buffer('%').unwrap();
    let effects = e.execute_ex("edit first.txt");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: "body".into(),
            options: Default::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert_eq!(e.ex_filename_buffer('%'), Some(initial));
    assert_eq!(e.ex_filename_buffer('#'), Some(initial));
    assert_eq!(e.ex_filename('#'), Some(std::path::Path::new("first.txt")));
    let mut startup = Editor::default();
    load(&mut startup, "first.txt".into());
    assert_eq!(startup.ex_filename_buffer('#'), None);
}
#[test]
fn an_unavailable_oldfiles_reference_never_falls_back_to_the_alternate() {
    let mut e = editor();
    assert!(e.execute_ex("!printf #<1").is_empty());
    assert!(e.message().is_some());
    assert!(!e.command_is_pending());
}

#[test]
fn shell_filename_substitutions_repeat_modifier_groups_and_keep_history_literal() {
    for (token, expected) in [
        ("%:s/words/part/", "two !part.tar.gz"),
        ("%:gs/a/A/", "two !words.tAr.gz"),
        ("%:s/words/part/:t:r", "two !part.tar"),
        ("%:s/words/part/:s/part/changed/:S", "'two !changed.tar.gz'"),
        ("%:s/words/~/", "two !~.tar.gz"),
        ("%:s/missing/new/", "two !words.tar.gz"),
        ("%:s/words/part", "two !words.tar.gz:s/words/part"),
    ] {
        let mut e = editor();
        assert_eq!(
            shell(&mut e, &format!("!printf {token}")).1,
            std::ffi::OsString::from(format!("printf {expected}")),
            "{token}"
        );
    }
}
#[test]
fn a_filename_substitution_can_request_path_io_after_lexical_modifiers() {
    let mut e = editor();
    let effects = e.execute_ex("!printf %:s/words/new/:p:h:S");
    let [
        Effect::ModifyFilename {
            request,
            path,
            modifiers,
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(path, &PathBuf::from("two !new.tar.gz"));
    assert_eq!(modifiers, ":p");
    let effects = e.handle(Event::FilenameResolved {
        request: *request,
        result: Ok(rv_engine::ResolvedFilename {
            value: "/work/two !new.tar.gz".into(),
            absolute: "/work/two !new.tar.gz".into(),
        }),
    });
    assert!(matches!(&effects[..],[Effect::RunShell {command,..}] if command=="printf '/work'"));
}
#[test]
fn unnamed_filename_validity_accumulates_across_substitution_rounds() {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = e.execute_ex(r"!printf %:h:s/\./foo/:p");
    let [
        Effect::ModifyFilename {
            request,
            path,
            modifiers,
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?} {:?}", e.message())
    };
    assert_eq!(path, &PathBuf::from("foo"));
    assert_eq!(modifiers, ":p");
    let effects = e.handle(Event::FilenameResolved {
        request: *request,
        result: Ok(rv_engine::ResolvedFilename {
            value: "/work/foo".into(),
            absolute: "/work/foo".into(),
        }),
    });
    assert!(matches!(&effects[..],[Effect::RunShell {command,..}] if command=="printf /work/foo"));
    assert_eq!(e.ex_filename('%'), None);
}
#[test]
fn normal_file_commands_share_the_substitution_modifier_pipeline() {
    for (token, expected) in [
        ("%:s/words/part/", "two !part.tar.gz"),
        ("%:s/words/日/:t", "two !日.tar.gz"),
    ] {
        let mut e = editor();
        let effects = e.execute_ex(&format!("edit {token}"));
        assert!(
            matches!(&effects[..],[Effect::LoadFile {path,..}] if path==&PathBuf::from(expected)),
            "{effects:?} {:?}",
            e.message()
        );
    }
}
