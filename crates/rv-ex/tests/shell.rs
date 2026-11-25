#[path = "../../rv-engine/tests/support/filter_protocol.rs"]
mod filter_protocol;
use rv_engine::{Editor, Effect, Event, Key, OptionValue, RequestId};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn status(code: i32) -> std::process::ExitStatus {
    use std::os::unix::process::ExitStatusExt;
    std::process::ExitStatus::from_raw(code << 8)
}
fn request(e: &mut Editor, text: &str) -> RequestId {
    let effects = e.execute_ex(text);
    let [Effect::RunShell { request, .. }] = effects.as_slice() else {
        panic!("{effects:?} {:?}", e.message())
    };
    *request
}

#[test]
fn bang_history_retains_whitespace_at_the_start_of_the_command() {
    let mut editor = editor();
    for (text, expected) in [("!  printf hi", "  printf hi"), ("!! -l", "  printf hi -l")] {
        let effects = editor.execute_ex(text);
        let [
            Effect::RunShell {
                request, command, ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        assert_eq!(command, expected);
        editor.handle(Event::ShellDone {
            request: *request,
            result: Ok(status(0)),
        });
    }
}

#[test]
fn bang_history_quotes_the_next_bang_with_a_trailing_backslash() {
    for (seed, repeat, expected) in [
        (r"printf A\", "!!!", "printf A!"),
        (r"printf A\", "!before !! after", "before printf A! after"),
        (r"printf A\\", "!!!!", r"printf A\!!"),
        (r"printf A\", r"!!!\!", "printf A!!"),
        ("printf A", "!!!", "printf Aprintf A"),
        (r"printf A\!", "!!!", "printf A!printf A!"),
        ("printf A", r"!\!!!", "!!printf A"),
    ] {
        let mut e = editor();
        let request = request(&mut e, &format!("!{seed}"));
        e.handle(Event::ShellDone {
            request,
            result: Ok(status(0)),
        });
        for text in [repeat, "!!"] {
            let effects = e.execute_ex(text);
            let [
                Effect::RunShell {
                    request, command, ..
                },
            ] = effects.as_slice()
            else {
                panic!("{text}: {effects:?}");
            };
            assert_eq!(command, expected, "{seed}, {text}");
            e.handle(Event::ShellDone {
                request: *request,
                result: Ok(status(0)),
            });
        }
    }
}

#[test]
fn escaped_bang_protects_the_adjacent_bang_without_history() {
    let mut e = editor();
    let effects = e.execute_ex(r"!\!!");
    assert!(
        matches!(
            effects.as_slice(),
            [Effect::RunShell { command, .. }] if command == "!!"
        ),
        "{effects:?}"
    );
}

#[test]
fn shell_io_uses_the_same_bang_quoting_boundary() {
    for command in ["1!!!", "0r !!!", "1w !!!"] {
        let mut e = editor();
        let request = request(&mut e, r"!printf A\");
        e.handle(Event::ShellDone {
            request,
            result: Ok(status(0)),
        });
        let effects = e.execute_ex(command);
        let effects = filter_protocol::complete(&mut e, effects);
        assert!(
            matches!(
                effects.as_slice(),
                [Effect::RunFilter { command, .. }] if command == "printf A!"
            ),
            "{command}: {effects:?}"
        );
    }
}

#[test]
fn shell_newline_continues_ex_after_the_matching_request() {
    let mut e = editor();
    let effects = e.execute_ex("!printf A\\\nprintf B\n\nset number");
    let [
        Effect::RunShell {
            request, command, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}");
    };
    assert_eq!(command, "printf A\nprintf B");
    e.handle(Event::ShellDone {
        request: RequestId(request.0 + 1),
        result: Ok(status(0)),
    });
    assert_eq!(e.option("number"), Some(&OptionValue::Bool(false)));
    e.handle(Event::ShellDone {
        request: *request,
        result: Ok(status(7)),
    });
    assert_eq!(e.option("number"), Some(&OptionValue::Bool(true)));
    e.execute_ex("set nonumber");
    e.handle(Event::ShellDone {
        request: *request,
        result: Ok(status(0)),
    });
    assert_eq!(e.option("number"), Some(&OptionValue::Bool(false)));
}

#[test]
fn silent_shell_suppresses_the_modified_warning_and_exit_report() {
    for modifier in ["silent", "silent!"] {
        let mut e = editor();
        for key in [Key::Char('i'), Key::Char('x'), Key::Escape] {
            e.handle(Event::Key(key));
        }
        assert!(e.is_modified());
        let effects = e.execute_ex(&format!("{modifier} !exit 4"));
        let [
            Effect::RunShell {
                request,
                warn_modified,
                ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?} {:?}", e.message());
        };
        assert!(!warn_modified);
        e.handle(Event::ShellDone {
            request: *request,
            result: Ok(status(4)),
        });
        assert_eq!(e.message(), None);
        assert!(!e.command_needs_response());
        assert_eq!(e.buffer().text(), "xabcdef");
    }
}

#[test]
fn silent_filter_applies_output_without_a_status_report() {
    let mut e = editor();
    let effects = e.execute_ex("silent 1!printf replaced");
    let effects = filter_protocol::complete(&mut e, effects);
    let [
        Effect::RunFilter {
            request,
            lines,
            shell_io,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?} {:?}", e.message());
    };
    assert_eq!(*lines, 0..1);
    assert_eq!(shell_io.silence, rv_engine::ExSilence::Messages);
    e.handle(Event::FilterDone {
        request: *request,
        result: Ok(rv_engine::FilterResult {
            status: status(4),
            output: Some("replaced".into()),
            no_eol: false,
            file_options: None,
        }),
    });
    assert_eq!(e.buffer().text(), "replaced");
    assert_eq!(e.message(), None);
    assert!(!e.command_needs_response());
}
#[test]
fn shell_effect_owns_settings_at_request_time() {
    let mut e = editor();
    e.execute_ex("set sh=/bin/sh shcf=-ec shq=' sxq=( sxe=x");
    let effects = e.execute_ex("!printf x | cat");
    let [
        Effect::RunShell {
            command,
            shell,
            command_flag,
            shellquote,
            xquote,
            xescape,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(command, "printf x | cat");
    assert_eq!(shell, std::path::Path::new("/bin/sh"));
    assert_eq!(command_flag, "-ec");
    assert_eq!(shellquote, "'");
    assert_eq!(xquote, "(");
    assert_eq!(xescape, "x");
}
#[test]
fn matching_shell_completion_releases_queued_input_once() {
    let mut e = editor();
    let id = request(&mut e, "!true");
    assert!(e.command_is_pending());
    assert!(e.handle(Event::Key(Key::Char('x'))).is_empty());
    assert_eq!(e.buffer().text(), "abcdef");
    e.handle(Event::ShellDone {
        request: RequestId(id.0 + 1),
        result: Ok(status(0)),
    });
    assert_eq!(e.buffer().text(), "abcdef");
    e.handle(Event::ShellDone {
        request: id,
        result: Ok(status(0)),
    });
    assert_eq!(e.buffer().text(), "bcdef");
    assert!(!e.command_is_pending());
    e.handle(Event::ShellDone {
        request: id,
        result: Ok(status(0)),
    });
    assert_eq!(e.buffer().text(), "bcdef");
}
#[test]
fn normal_tail_waits_until_the_shell_has_returned() {
    let mut e = editor();
    let effects = e.execute_ex("normal! :!true\rxx");
    assert!(effects.contains(&Effect::ContinueInput));
    let effects = e.handle(Event::ContinueInput);
    let [Effect::RunShell { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let id = *request;
    assert_eq!(e.buffer().text(), "abcdef");
    e.handle(Event::ShellDone {
        request: id,
        result: Ok(status(0)),
    });
    assert_eq!(e.buffer().text(), "cdef");
}
#[test]
fn shell_failure_is_reported_without_changing_the_buffer() {
    let mut e = editor();
    let id = request(&mut e, "!false");
    e.handle(Event::ShellDone {
        request: id,
        result: Ok(status(7)),
    });
    assert!(e.message().unwrap().contains('7'));
    assert_eq!(e.buffer().text(), "abcdef");
    let id = request(&mut e, "!true");
    e.handle(Event::ShellDone {
        request: id,
        result: Err(rv_core::IoError("spawn failed".into())),
    });
    assert_eq!(e.message(), Some("spawn failed"));
    assert!(!e.command_is_pending());
}
#[test]
fn shell_history_repeats_and_escaped_bang_is_literal() {
    let mut e = editor();
    for command in ["!!", "!echo !"] {
        assert!(e.execute_ex(command).is_empty());
        assert_eq!(e.message(), Some("E34: No previous command"));
    }
    let id = request(&mut e, "!printf x");
    e.handle(Event::ShellDone {
        request: id,
        result: Ok(status(0)),
    });
    let effects = e.execute_ex("!!");
    assert!(matches!(&effects[0],Effect::RunShell {command,..} if command=="printf x"));
    let Effect::RunShell { request, .. } = effects[0] else {
        unreachable!()
    };
    e.handle(Event::ShellDone {
        request,
        result: Ok(status(0)),
    });
    let effects = e.execute_ex(r"!printf \!");
    assert!(matches!(&effects[0],Effect::RunShell {command,..} if command=="printf !"));
}

#[test]
fn empty_shell_command_replaces_history_and_can_be_repeated() {
    for previous in [None, Some("!printf old")] {
        let mut editor = editor();
        if let Some(previous) = previous {
            let request = request(&mut editor, previous);
            editor.handle(Event::ShellDone {
                request,
                result: Ok(status(0)),
            });
        }
        for command in ["!", "!!"] {
            let effects = editor.execute_ex(command);
            let [
                Effect::RunShell {
                    request, command, ..
                },
            ] = effects.as_slice()
            else {
                panic!("{effects:?} {:?}", editor.message());
            };
            assert!(command.is_empty());
            editor.handle(Event::ShellDone {
                request: *request,
                result: Ok(status(0)),
            });
        }
    }
}
#[test]
fn shell_settings_can_change_without_mutating_the_pending_effect() {
    let mut e = editor();
    let effects = e.execute_ex("!true");
    e.set_option("shell", OptionValue::Str("changed".into()))
        .unwrap();
    assert!(
        matches!(&effects[0],Effect::RunShell {shell,..} if shell==std::path::Path::new("/bin/sh"))
    );
}

#[test]
fn ranged_shell_is_not_silently_executed_without_filtering() {
    let mut e = editor();
    let effects = e.execute_ex("1!cat");
    let effects = filter_protocol::complete(&mut e, effects);
    let [
        Effect::RunFilter {
            snapshot,
            lines,
            command,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?} {:?}", e.message())
    };
    assert_eq!(snapshot.text(), "abcdef");
    assert_eq!(lines, &(0..1));
    assert_eq!(command, "cat");
    assert_eq!(e.message(), None);
    assert!(e.command_is_pending());
    assert_eq!(e.buffer().text(), "abcdef");
}

#[test]
fn shell_exit_diagnostics_use_native_messages() {
    use std::os::unix::process::ExitStatusExt;
    for (raw, expected) in [
        (0, None),
        (7 << 8, Some("shell returned 7")),
        (255 << 8, Some("shell returned 255")),
        (2, Some("Command terminated")),
        (15, Some("Command terminated")),
    ] {
        let mut e = editor();
        let id = request(&mut e, "!true");
        e.handle(Event::ShellDone {
            request: id,
            result: Ok(std::process::ExitStatus::from_raw(raw)),
        });
        assert_eq!(e.message(), expected, "wait status {raw}");
    }
}

#[test]
fn shell_reserved_exec_failure_uses_the_requested_shell() {
    let mut e = editor();
    e.set_option("shell", OptionValue::Str("/requested/shell".into()))
        .unwrap();
    let id = request(&mut e, "!true");
    e.set_option("shell", OptionValue::Str("/changed/shell".into()))
        .unwrap();
    e.handle(Event::ShellDone {
        request: id,
        result: Ok(status(122)),
    });
    assert_eq!(e.message(), Some("Cannot execute shell /requested/shell"));
}

#[test]
fn shell_warning_follows_the_modified_state_and_warn_option_at_issue_time() {
    for (command, modified, expected) in [
        ("!echo x", false, false),
        ("!echo x", true, true),
        ("set nowarn | !echo x", true, false),
        ("set nowarn | set warn& | !echo x", true, true),
    ] {
        let mut e = editor();
        if modified {
            for key in [Key::Char('i'), Key::Char('x'), Key::Escape] {
                e.handle(Event::Key(key));
            }
        }
        assert_eq!(e.is_modified(), modified);
        let effects = e.execute_ex(command);
        assert!(
            matches!(effects.as_slice(), [Effect::RunShell { warn_modified, .. }] if *warn_modified == expected),
            "{command}: {effects:?}"
        );
    }
}
