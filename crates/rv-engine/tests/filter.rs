#[path = "support/filter_protocol.rs"]
mod filter_protocol;
use rv_engine::{Editor, Effect, Event, FilterResult, Key, RequestId};
use std::{ffi::OsStr, os::unix::process::ExitStatusExt};
fn status(code: i32) -> std::process::ExitStatus {
    std::process::ExitStatus::from_raw(code << 8)
}
fn request(e: &mut Editor) -> RequestId {
    let effects = e.execute_filter_os(OsStr::new("cat"), 1..3).unwrap();
    let effects = filter_protocol::complete(e, effects);
    let [
        Effect::RunFilter {
            request,
            snapshot,
            lines,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(snapshot.text(), "aaa\nbbb\nccc\nddd");
    assert_eq!(lines, &(1..3));
    *request
}
fn done(id: RequestId, text: Option<&str>) -> Event {
    Event::FilterDone {
        request: id,
        result: Ok(FilterResult {
            no_eol: false,
            file_options: None,
            status: status(0),
            output: text.map(Into::into),
        }),
    }
}
#[test]
fn filter_result_replaces_only_the_requested_lines_and_preserves_marks() {
    let mut e = Editor::with_text("aaa\nbbb\nccc\nddd".into());
    e.set_mark('b', rv_core::Pos { line: 1, byte: 0 });
    e.set_mark('c', rv_core::Pos { line: 2, byte: 0 });
    let id = request(&mut e);
    assert!(e.command_is_pending());
    e.handle(done(id, Some("  X")));
    assert_eq!(e.buffer().text(), "aaa\n  X\nddd");
    assert_eq!(e.cursor(), (1, 2));
    assert_eq!(e.mark('b'), Some(rv_core::Pos { line: 1, byte: 0 }));
    assert_eq!(e.mark('c'), None);
    assert!(!e.command_is_pending());
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.buffer().text(), "aaa\nbbb\nccc\nddd");
    e.handle(Event::Key(Key::Char('\x12')));
    assert_eq!(e.buffer().text(), "aaa\n  X\nddd");
}
#[test]
fn filter_ignores_stale_and_wrong_completion_events_and_drains_typed_keys_once() {
    let mut e = Editor::with_text("aaa\nbbb\nccc\nddd".into());
    let id = request(&mut e);
    e.handle(Event::Key(Key::Char('x')));
    e.handle(done(RequestId(id.0 + 1), Some("bad")));
    e.handle(Event::ShellDone {
        request: id,
        result: Ok(status(0)),
    });
    assert_eq!(e.buffer().text(), "aaa\nbbb\nccc\nddd");
    assert!(e.command_is_pending());
    e.handle(done(id, Some("XX")));
    assert_eq!(e.buffer().text(), "aaa\nX\nddd");
    e.handle(done(id, Some("bad")));
    assert_eq!(e.buffer().text(), "aaa\nX\nddd");
}
#[test]
fn filter_distinguishes_zero_output_from_one_empty_output_line() {
    for (output, expected) in [(None, "aaa\nddd"), (Some(""), "aaa\n\nddd")] {
        let mut e = Editor::with_text("aaa\nbbb\nccc\nddd".into());
        let id = request(&mut e);
        e.handle(done(id, output));
        assert_eq!(e.buffer().text(), expected);
    }
}
#[test]
fn nonzero_filter_output_is_applied_but_io_failure_keeps_original_text() {
    let mut e = Editor::with_text("aaa\nbbb\nccc\nddd".into());
    let id = request(&mut e);
    e.handle(Event::FilterDone {
        request: id,
        result: Ok(FilterResult {
            no_eol: false,
            file_options: None,
            status: status(7),
            output: Some("partial".into()),
        }),
    });
    assert_eq!(e.buffer().text(), "aaa\npartial\nddd");
    assert_eq!(e.message(), Some("shell returned 7"));
    let effects = e.execute_filter_os(OsStr::new("cat"), 1..2).unwrap();
    let effects = filter_protocol::complete(&mut e, effects);
    let Effect::RunFilter { request, .. } = effects[0] else {
        panic!("filter")
    };
    e.handle(Event::FilterDone {
        request,
        result: Err(rv_core::IoError("cannot read output".into())),
    });
    assert_eq!(e.buffer().text(), "aaa\npartial\nddd");
    assert_eq!(e.message(), Some("cannot read output"));
}
#[test]
fn empty_result_at_eof_removes_the_preceding_separator_and_whole_filter_becomes_empty() {
    for (lines, expected) in [(2..4, "aaa\nbbb"), (0..4, "")] {
        let mut e = Editor::with_text("aaa\nbbb\nccc\nddd".into());
        let effects = e.execute_filter_os(OsStr::new("true"), lines).unwrap();
        let effects = filter_protocol::complete(&mut e, effects);
        let Effect::RunFilter { request, .. } = effects[0] else {
            panic!("filter")
        };
        e.handle(done(request, None));
        assert_eq!(e.buffer().text(), expected);
        if expected.is_empty() {
            assert!(e.buffer().is_empty_buffer());
        }
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), "aaa\nbbb\nccc\nddd");
    }
}

#[test]
fn an_empty_expanded_filter_command_does_not_run_or_change_the_buffer() {
    let mut e = Editor::with_text("aaa\nbbb\nccc\nddd".into());
    assert!(
        e.execute_filter_os(OsStr::new(""), 1..3)
            .unwrap()
            .is_empty()
    );
    assert!(
        e.execute_filter_os(OsStr::new("!"), 1..3)
            .unwrap()
            .is_empty()
    );
    assert!(!e.command_is_pending());
    assert_eq!(e.cursor(), (0, 0));
    assert_eq!(e.buffer().undo_sequence(), 0);
}
#[test]
fn a_pending_shell_rejects_an_empty_filter_without_clearing_history() {
    let mut e = Editor::default();
    let effects = e.execute_shell("echo first").unwrap();
    let Effect::RunShell { request, .. } = effects[0] else {
        panic!("shell")
    };
    assert!(e.execute_filter_os(OsStr::new(""), 0..1).is_err());
    e.handle(Event::ShellDone {
        request,
        result: Ok(status(0)),
    });
    assert!(
        matches!(&e.execute_shell("!").unwrap()[0],Effect::RunShell {command,..} if command=="echo first")
    );
}
