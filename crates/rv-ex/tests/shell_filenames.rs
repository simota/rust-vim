#[path = "../../rv-engine/tests/support/filter_protocol.rs"]
mod filter_protocol;
use rv_engine::{Editor, Effect, Event, ExHandler, RequestId};
use std::{path::PathBuf, rc::Rc};
fn load(e: &mut Editor, path: PathBuf) {
    let [Effect::LoadFile { request, .. }] = e.open_file(path).as_slice().to_vec()[..] else {
        panic!("load")
    };
    e.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            readonly: false,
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
fn numeric_filename_references_follow_native_long_conversion_and_token_scanning() {
    for (argument, expected) in [
        ("#4294967296:tail", "alternate.txtail"),
        ("#4294967297:unknown", "alternate.txt:unknown"),
        ("#-4294967294:t", "two !words.tar.gz"),
        ("#-9223372036854775809:t", "alternate.txt"),
        ("#+1:t", "alternate.txt+1:t"),
        ("# 1:t", "alternate.txt 1:t"),
        ("#-:t", "alternate.txt-:t"),
    ] {
        let pattern = rv_engine::ByteText::from(argument);
        let mut e = editor();
        let expression = rv_ex::Executor
            .completion_filename_expression(&e, &pattern)
            .expect(argument);
        assert_eq!(
            rv_ex::expand_completion_filename_pattern(
                &pattern,
                Some(&expression),
                false,
                |_, _| { panic!("unexpected filename lookup") }
            ),
            expected.as_bytes(),
            "{argument}"
        );
        assert_eq!(
            shell(&mut e, &format!("!printf {argument}")).1,
            format!("printf {expected}").as_str(),
            "{argument}"
        );
        let mut e = editor();
        let effects = e.execute_ex(&format!("write! {argument}.copy"));
        let [Effect::SaveFile { path, .. }] = effects.as_slice() else {
            panic!("{argument}: {effects:?}, {:?}", e.message());
        };
        assert_eq!(path, &PathBuf::from(format!("{expected}.copy")));
    }
    for argument in ["#-1:t", "#9223372036854775808:t"] {
        let mut e = editor();
        assert!(e.execute_ex(&format!("write {argument}")).is_empty());
        assert_eq!(
            e.message(),
            Some("E194: No alternate file name to substitute for '#'")
        );
        assert!(
            rv_ex::Executor
                .completion_filename_expression(&e, &argument.into())
                .is_none()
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
            ..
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
            ..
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
                readonly: false,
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
                ..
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
            readonly: false,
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
            ..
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
            ..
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

#[test]
fn invalid_filename_regex_keeps_the_name_and_diagnostic_through_shell_success() {
    use std::os::unix::process::ExitStatusExt;
    let mut e = editor();
    let (id, command) = shell(&mut e, r"!printf %:s/\(/X/");
    assert_eq!(command, "printf two !words.tar.gz");
    assert!(e.message().is_some());
    e.handle(Event::ShellDone {
        request: id,
        result: Ok(std::process::ExitStatus::from_raw(0)),
    });
    assert!(e.message().is_some());
}
#[test]
fn filename_regex_diagnostic_survives_substitution_and_path_io() {
    use std::os::unix::process::ExitStatusExt;
    let mut e = editor();
    let effects = e.execute_ex(r"!printf %:s/words/part/:s/\(/X/:p:h:S");
    let [
        Effect::ModifyFilename {
            request,
            path,
            modifiers,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?} {:?}", e.message())
    };
    assert_eq!(path, &PathBuf::from("two !part.tar.gz"));
    assert_eq!(modifiers, ":p");
    let effects = e.handle(Event::FilenameResolved {
        request: *request,
        result: Ok(rv_engine::ResolvedFilename {
            value: "/dir/two !part.tar.gz".into(),
            absolute: "/dir/two !part.tar.gz".into(),
        }),
    });
    let [
        Effect::RunShell {
            request, command, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(command, "printf '/dir'");
    assert!(e.message().is_some());
    e.handle(Event::ShellDone {
        request: *request,
        result: Ok(std::process::ExitStatus::from_raw(0)),
    });
    assert!(e.message().is_some());
}
#[test]
fn non_ascii_filename_substitution_separator_is_left_literal_when_native_cannot_find_it() {
    let mut e = editor();
    assert_eq!(
        shell(&mut e, "!printf %:s日words日X日").1,
        "printf two !words.tar.gz:s日words日X日"
    );
    assert!(e.message().is_none());
}
#[test]
fn ordinary_edit_preserves_the_filename_regex_diagnostic_after_loading() {
    let mut e = editor();
    let effects = e.execute_ex(r"edit %:s/words/part/:s/\(/X/");
    let [Effect::LoadFile { request, path, .. }] = effects.as_slice() else {
        panic!("{effects:?} {:?}", e.message())
    };
    assert_eq!(path, &PathBuf::from("two !part.tar.gz"));
    let effects = e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: "target".into(),
            options: Default::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    let _ = effects;
    assert_eq!(e.buffer().text(), "target");
    assert!(e.message().is_some());
}
#[test]
fn ordinary_edit_keeps_an_unconsumed_non_ascii_substitution_suffix() {
    let mut e = editor();
    let effects = e.execute_ex("edit %:s日words日X日");
    assert!(
        matches!(effects.as_slice(),[Effect::LoadFile {path,..}] if path==&PathBuf::from("two !words.tar.gz:s日words日X日")),
        "{effects:?}"
    );
}
#[test]
fn filter_keeps_the_filename_regex_diagnostic_after_a_successful_result() {
    use std::os::unix::process::ExitStatusExt;
    let mut e = editor();
    let effects = e.execute_ex(r"%!cat %:s/\(/X/");
    let effects = filter_protocol::complete(&mut e, effects);
    let [
        Effect::RunFilter {
            request, command, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?} {:?}", e.message())
    };
    assert_eq!(command, "cat two !words.tar.gz");
    e.handle(Event::FilterDone {
        request: *request,
        result: Ok(rv_engine::FilterResult {
            no_eol: false,
            file_options: None,
            status: std::process::ExitStatus::from_raw(0),
            output: Some("filtered".into()),
        }),
    });
    assert_eq!(e.buffer().text(), "filtered");
    assert!(e.message().is_some());
}
#[test]
fn filename_diagnostic_stops_read_write_tails_but_keeps_the_edit_tail() {
    for command in ["edit", "read", "write!"] {
        let mut e = editor();
        let effects = e.execute_ex(&format!(r"{command} %:s/\(/X/ | set ignorecase"));
        let request = match effects.as_slice() {
            [Effect::LoadFile { request, .. }] | [Effect::SaveFile { request, .. }] => *request,
            _ => panic!("{effects:?}"),
        };
        let meta = rv_core::FileMeta {
            modified: None,
            len: 2,
        };
        if command == "write!" {
            let version = e.buffer().version();
            e.handle(Event::FileSaved {
                request,
                result: Ok(rv_core::SavedMeta {
                    report: None,
                    new_file: false,
                    meta,
                    version,
                }),
            });
        } else {
            e.handle(Event::FileLoaded {
                request,
                result: Ok(rv_core::Loaded {
                    readonly: false,
                    text: "R".into(),
                    options: Default::default(),
                    meta: Some(meta),
                    recovery: None,
                    roundtrip_warning: false,
                }),
            });
        }
        assert!(
            matches!(e.option("ignorecase"),Some(rv_engine::OptionValue::Bool(value)) if *value==(command=="edit")),
            "{command}"
        );
    }
}
#[test]
fn filename_diagnostic_defers_quit_until_acknowledgement() {
    let mut e = editor();
    let effects = e.execute_ex(r"wq! %:s/\(/X/");
    let [Effect::SaveFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let version = e.buffer().version();
    let effects = e.handle(Event::FileSaved {
        request: *request,
        result: Ok(rv_core::SavedMeta {
            report: None,
            new_file: false,
            meta: rv_core::FileMeta {
                modified: None,
                len: 18,
            },
            version,
        }),
    });
    assert!(!effects.contains(&Effect::Quit));
    assert_eq!(
        e.message_acknowledgement(),
        Some(rv_engine::MessageAcknowledgement::Quit)
    );
    assert!(
        e.handle(Event::Key(rv_engine::Key::Enter))
            .contains(&Effect::Quit)
    );
}
#[test]
fn shell_and_filter_failures_keep_the_filename_regex_diagnostic() {
    use std::os::unix::process::ExitStatusExt;
    for filter in [false, true] {
        let mut e = editor();
        let effects = e.execute_ex(if filter {
            r"%!cat %:s/\(/X/"
        } else {
            r"!true %:s/\(/X/"
        });
        let effects = filter_protocol::complete(&mut e, effects);
        let status = std::process::ExitStatus::from_raw(7 << 8);
        match effects.as_slice() {
            [Effect::RunShell { request, .. }] => {
                e.handle(Event::ShellDone {
                    request: *request,
                    result: Ok(status),
                });
            }
            [Effect::RunFilter { request, .. }] => {
                e.handle(Event::FilterDone {
                    request: *request,
                    result: Ok(rv_engine::FilterResult {
                        no_eol: false,
                        file_options: None,
                        status,
                        output: Some("filtered".into()),
                    }),
                });
            }
            _ => panic!("{effects:?}"),
        }
        assert_eq!(e.message(), Some("括弧が閉じられていません (位置2)"));
    }
}
#[test]
fn filename_diagnostic_discards_generated_keys_but_preserves_typed_keys() {
    use rv_engine::{Key, KeySource, QueuedKey};
    use std::os::unix::process::ExitStatusExt;
    let mut e = editor();
    e.prepend_keys(vec![
        QueuedKey {
            key: Key::Char('i'),
            source: KeySource::Macro,
            remap: true,
        },
        QueuedKey {
            key: Key::Char('Z'),
            source: KeySource::Macro,
            remap: true,
        },
        QueuedKey {
            key: Key::Escape,
            source: KeySource::Macro,
            remap: true,
        },
        QueuedKey::typed(Key::Char('x')),
    ]);
    let (request, _) = shell(&mut e, r"!true %:s/\(/X/");
    assert_eq!(
        e.queued_keys().copied().collect::<Vec<_>>(),
        vec![QueuedKey::typed(Key::Char('x'))]
    );
    e.handle(Event::ShellDone {
        request,
        result: Ok(std::process::ExitStatus::from_raw(0)),
    });
    assert_eq!(e.buffer().text(), "oo/path.txt word");
}
#[test]
fn unsupported_native_posix_filename_patterns_cannot_quietly_launch_the_child() {
    for name in [
        "ident",
        "keyword",
        "fname",
        "tab",
        "escape",
        "return",
        "backspace",
    ] {
        let mut e = editor();
        let effects = e.execute_ex(&format!("!true %:s/[[:{name}:]]/X/"));
        assert!(effects.is_empty(), "{name}: {effects:?}");
        assert!(
            e.message()
                .is_some_and(|message| message.contains("未対応"))
        );
    }
}
