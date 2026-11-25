#[path = "../../rv-engine/tests/support/filter_protocol.rs"]
mod filter_protocol;
use rv_engine::{Editor, Effect, Event, FilterResult, Key, RequestId};
use std::{os::unix::process::ExitStatusExt, rc::Rc};
fn editor() -> Editor {
    Editor::with_text("  aaa\nbbb\nccc\nddd".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn request(e: &mut Editor, command: &str) -> RequestId {
    let effects = e.execute_ex(command);
    let effects = filter_protocol::complete(e, effects);
    let [Effect::RunFilter { request, .. }] = effects.as_slice() else {
        panic!("{effects:?} {:?}", e.message());
    };
    *request
}
fn done(e: &mut Editor, request: RequestId, output: Option<&str>, code: i32) {
    e.handle(Event::FilterDone {
        request,
        result: Ok(FilterResult {
            no_eol: false,
            file_options: None,
            status: std::process::ExitStatus::from_raw(code << 8),
            output: output.map(Into::into),
        }),
    });
}

#[test]
fn shell_read_newline_continues_ex_after_inserting_output() {
    let mut e = editor();
    let id = request(&mut e, "r! ++ff=unix printf X\ns/X/Y/");
    assert_eq!(e.buffer().text(), "  aaa\nbbb\nccc\nddd");
    done(&mut e, id, Some("X"), 7);
    assert_eq!(e.buffer().text(), "  aaa\nY\nbbb\nccc\nddd");
}

#[test]
fn read_shell_inserts_after_address_and_moves_to_last_new_line() {
    for (command, output, text, cursor) in [
        (
            "r !printf x",
            "  X\nY",
            "  aaa\n  X\nY\nbbb\nccc\nddd",
            (2, 0),
        ),
        ("0r !printf x", "X", "X\n  aaa\nbbb\nccc\nddd", (0, 0)),
        ("$r !printf x", "X", "  aaa\nbbb\nccc\nddd\nX", (4, 0)),
        ("r! printf x", "X", "  aaa\nX\nbbb\nccc\nddd", (1, 0)),
    ] {
        let mut e = editor();
        let id = request(&mut e, command);
        done(&mut e, id, Some(output), 0);
        assert_eq!(e.buffer().text(), text, "{command}");
        assert_eq!(e.cursor(), cursor, "{command}");
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), "  aaa\nbbb\nccc\nddd");
        e.handle(Event::Key(Key::Char('\x12')));
        assert_eq!(e.buffer().text(), text);
    }
}
#[test]
fn read_shell_empty_output_still_saves_undo_and_distinguishes_empty_line() {
    for (output, expected, cursor) in [
        (None, "  aaa\nbbb\nccc\nddd", (1, 0)),
        (Some(""), "  aaa\nbbb\n\nccc\nddd", (2, 0)),
    ] {
        let mut e = editor();
        let id = request(&mut e, "2r !true");
        done(&mut e, id, output, 0);
        assert_eq!(e.buffer().text(), expected);
        assert_eq!(e.cursor(), cursor);
        assert_eq!(e.buffer().undo_sequence(), 1);
    }
}
#[test]
fn write_shell_preserves_buffer_cursor_and_undo_but_sets_operation_marks() {
    let mut e = editor();
    e.set_cursor(rv_core::Pos { line: 0, byte: 2 });
    let id = request(&mut e, "2,3w !cat");
    done(&mut e, id, None, 0);
    assert_eq!(e.buffer().text(), "  aaa\nbbb\nccc\nddd");
    assert_eq!(e.cursor(), (0, 2));
    assert_eq!(e.buffer().undo_sequence(), 0);
    assert_eq!(e.mark('['), Some(rv_core::Pos { line: 1, byte: 0 }));
    assert_eq!(e.mark(']'), Some(rv_core::Pos { line: 2, byte: 0 }));
}

#[test]
fn silent_shell_write_preserves_the_range_and_suppresses_exit_status() {
    for modifier in ["silent", "silent!"] {
        for temporary in [false, true] {
            let mut e = editor();
            e.set_option("shelltemp", rv_engine::OptionValue::Bool(temporary))
                .unwrap();
            e.set_cursor(rv_core::Pos { line: 0, byte: 2 });
            let effects = e.execute_ex(&format!("{modifier} 2,3write !cat"));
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
                panic!("{effects:?}");
            };
            assert_eq!(*lines, 1..3);
            assert_eq!(shell_io.temporary, temporary);
            assert_ne!(shell_io.silence, rv_engine::ExSilence::Inherit);
            done(&mut e, *request, None, 4);
            assert_eq!(e.buffer().text(), "  aaa\nbbb\nccc\nddd");
            assert_eq!(e.cursor(), (0, 2));
            assert_eq!(e.buffer().undo_sequence(), 0);
            assert_eq!(e.message(), None);
            assert!(!e.command_needs_response());
        }
    }
}
#[test]
fn read_shell_applies_partial_output_and_rejects_stale_completion() {
    let mut e = editor();
    let id = request(&mut e, "r !false");
    let sequence = e.buffer().undo_sequence();
    done(&mut e, RequestId(id.0 + 1), Some("wrong"), 0);
    assert_eq!(e.buffer().undo_sequence(), sequence);
    assert_eq!(e.buffer().text(), "  aaa\nbbb\nccc\nddd");
    done(&mut e, id, Some("ERR"), 7);
    assert_eq!(e.buffer().text(), "  aaa\nERR\nbbb\nccc\nddd");
    assert_eq!(e.message(), Some("shell returned 7"));
}
#[test]
fn silent_shell_read_keeps_nonzero_output_without_a_status_message() {
    for modifier in ["silent", "silent!"] {
        for temporary in [false, true] {
            let mut e = editor();
            e.set_option("shelltemp", rv_engine::OptionValue::Bool(temporary))
                .unwrap();
            let id = request(&mut e, &format!("{modifier} 2read !printf output"));
            done(&mut e, id, Some("output"), 4);
            assert_eq!(e.buffer().text(), "  aaa\nbbb\noutput\nccc\nddd");
            assert_eq!(e.cursor(), (2, 0));
            assert_eq!(e.message(), None);
            assert!(!e.command_needs_response());
        }
    }
}
#[test]
fn empty_shell_read_write_do_not_repeat_previous_command() {
    for command in ["r !", "w !"] {
        let mut e = editor();
        let effects = e.execute_ex(command);
        assert!(effects.is_empty(), "{command} {effects:?}");
        assert!(!e.command_is_pending());
        assert_eq!(e.buffer().undo_sequence(), 0);
    }
}

#[test]
fn shellquote_makes_empty_filter_commands_executable() {
    for (empty, repeat) in [("1!", "1!!"), ("0r !", "0r !!"), ("1w !", "1w !!")] {
        for (command, use_history) in [(empty, false), (repeat, true)] {
            let mut e = editor();
            e.execute_ex("set shq=Z");
            if use_history {
                let effects = e.execute_ex("!");
                let [
                    Effect::RunShell {
                        request, command, ..
                    },
                ] = effects.as_slice()
                else {
                    panic!("{effects:?}");
                };
                assert!(command.is_empty());
                e.handle(Event::ShellDone {
                    request: *request,
                    result: Ok(std::process::ExitStatus::from_raw(0)),
                });
            }
            let effects = e.execute_ex(command);
            let effects = filter_protocol::complete(&mut e, effects);
            assert!(
                matches!(
                    effects.as_slice(),
                    [Effect::RunFilter { command, shellquote, .. }] if command.is_empty() && shellquote == "Z"
                ),
                "{command}: {effects:?}"
            );
        }
    }
}

#[test]
fn read_before_first_line_undo_uses_first_nonblank_in_each_version() {
    let mut e = editor();
    let id = request(&mut e, "0r !printf ABCDEF");
    done(&mut e, id, Some("ABCDEF"), 0);
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.cursor(), (0, 2));
    e.handle(Event::Key(Key::Char('\x12')));
    assert_eq!(e.cursor(), (0, 0));
}
#[test]
fn read_force_spelling_keeps_a_leading_history_bang_in_its_script() {
    let mut e = editor();
    let id = request(&mut e, "r !printf first");
    done(&mut e, id, None, 0);
    let effects = e.execute_ex("r!!");
    let effects = filter_protocol::complete(&mut e, effects);
    assert!(
        matches!(&effects[..], [Effect::RunFilter { command, .. }] if command == "printf first")
    );
}
#[test]
fn failed_read_restores_cursor_and_keeps_the_reserved_undo_header() {
    let mut e = editor();
    e.set_cursor(rv_core::Pos { line: 0, byte: 2 });
    let id = request(&mut e, "2r !cat");
    e.handle(Event::FilterDone {
        request: id,
        result: Err(rv_core::IoError("cannot read output".into())),
    });
    assert_eq!(e.cursor(), (0, 2));
    assert_eq!(e.buffer().text(), "  aaa\nbbb\nccc\nddd");
    assert_eq!(e.buffer().undo_sequence(), 1);
}
#[test]
fn write_operation_marks_are_set_before_the_child_even_if_it_fails() {
    let mut e = editor();
    let id = request(&mut e, "2,3w !cat");
    assert_eq!(e.mark('['), Some(rv_core::Pos { line: 1, byte: 0 }));
    e.handle(Event::FilterDone {
        request: id,
        result: Err(rv_core::IoError("spawn failed".into())),
    });
    assert_eq!(e.mark(']'), Some(rv_core::Pos { line: 2, byte: 0 }));
    assert_eq!(e.buffer().undo_sequence(), 0);
}
#[test]
fn a_multiaddress_read_saves_the_first_address_but_inserts_after_the_last() {
    let mut e = editor();
    let id = request(&mut e, "1,2r !printf X");
    done(&mut e, id, Some("X"), 0);
    assert_eq!(e.buffer().text(), "  aaa\nbbb\nX\nccc\nddd");
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.cursor(), (2, 0));
    e.handle(Event::Key(Key::Char('\x12')));
    assert_eq!(e.cursor(), (2, 0));
}
