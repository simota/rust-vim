#[path = "../../rv-engine/tests/support/filter_protocol.rs"]
mod filter_protocol;
use rv_engine::{Editor, Effect, Event, FilterResult, Key, OptionValue};
use std::{os::unix::process::ExitStatusExt, rc::Rc};
#[test]
fn pipe_read_uses_last_address_for_undo_and_preserves_operation_columns() {
    let mut e =
        Editor::with_text("  aaa\nbbb\nccc\nddd".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex("yank");
    e.execute_ex("set nostmp");
    let effects = e.execute_ex("1,2r !printf X");
    let [
        Effect::RunFilter {
            request, shell_io, ..
        },
    ] = &effects[..]
    else {
        panic!("{effects:?}")
    };
    assert!(!shell_io.temporary);
    e.handle(Event::FilterDone {
        request: *request,
        result: Ok(FilterResult {
            no_eol: false,
            file_options: None,
            status: std::process::ExitStatus::from_raw(0),
            output: Some("X".into()),
        }),
    });
    assert_eq!(e.buffer().text(), "  aaa\nbbb\nX\nccc\nddd");
    assert_eq!(
        e.buffer().native_byte_column(e.mark(']').unwrap()),
        Some(i32::MAX as usize - 1)
    );
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.cursor(), (1, 0));
    e.handle(Event::Key(Key::Char('\x12')));
    assert_eq!(e.cursor(), (1, 0));
}
#[test]
fn backend_boolean_is_resettable_and_owned_by_the_request() {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    assert_eq!(e.option("stmp"), Some(&OptionValue::Bool(true)));
    e.execute_ex("set nostmp");
    let effects = e.execute_ex("w !cat");
    let [Effect::RunFilter { shell_io, .. }] = &effects[..] else {
        panic!("{effects:?}")
    };
    e.set_option("stmp", OptionValue::Bool(true)).unwrap();
    assert!(!shell_io.temporary);
    e.reset_option("stmp").unwrap();
    assert_eq!(e.option("stmp"), Some(&OptionValue::Bool(true)));
}
#[test]
fn an_empty_pipe_read_still_sets_the_change_mark() {
    let mut e = Editor::with_text("aaa\nbbb\nccc".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex("set nostmp");
    let effects = e.execute_ex("2r !true");
    let [Effect::RunFilter { request, .. }] = &effects[..] else {
        panic!("{effects:?}")
    };
    e.handle(Event::FilterDone {
        request: *request,
        result: Ok(FilterResult {
            no_eol: false,
            file_options: None,
            status: std::process::ExitStatus::from_raw(0),
            output: None,
        }),
    });
    assert_eq!(e.mark('.'), Some(rv_core::Pos { line: 2, byte: 0 }));
    assert!(!e.is_modified());
}
#[test]
fn pipe_filter_undo_restores_the_last_range_line() {
    let mut e =
        Editor::with_text("aaa\nbbb\nccc\nddd".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex("set nostmp");
    let effects = e.execute_ex("2,3!cat");
    let [Effect::RunFilter { request, .. }] = &effects[..] else {
        panic!("{effects:?}")
    };
    e.handle(Event::FilterDone {
        request: *request,
        result: Ok(FilterResult {
            no_eol: false,
            file_options: None,
            status: std::process::ExitStatus::from_raw(0),
            output: Some("bbb\nccc".into()),
        }),
    });
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.cursor(), (2, 0));
    e.handle(Event::Key(Key::Char('\x12')));
    assert_eq!(e.cursor(), (2, 0));
}
#[test]
fn a_zero_address_empty_read_keeps_column_zero_in_both_backends() {
    for temporary in [true, false] {
        let mut e =
            Editor::with_text("  aaa\nbbb".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        e.set_option("stmp", OptionValue::Bool(temporary)).unwrap();
        let effects = e.execute_ex("0r !true");
        let effects = filter_protocol::complete(&mut e, effects);
        let [Effect::RunFilter { request, .. }] = &effects[..] else {
            panic!("{effects:?}")
        };
        e.handle(Event::FilterDone {
            request: *request,
            result: Ok(FilterResult {
                no_eol: false,
                file_options: None,
                status: std::process::ExitStatus::from_raw(0),
                output: None,
            }),
        });
        assert_eq!(e.cursor(), (0, 0));
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.cursor(), (0, 2));
    }
}
