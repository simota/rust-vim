use rv_core::Pos;
use rv_engine::{Editor, Effect, Event, OptionValue, ShellIoMode};
fn editor(readonly: bool) -> Editor {
    let mut e = Editor::with_text("abcdef\nnext\nlast".into());
    e.set_option("ro", OptionValue::Bool(readonly)).unwrap();
    e.set_mark('[', Pos { line: 1, byte: 1 });
    e.set_mark(']', Pos { line: 2, byte: 2 });
    e
}
#[test]
fn every_temporary_filter_prepares_before_creating_undo_or_changing_operation_marks() {
    for readonly in [false, true] {
        for mode in [ShellIoMode::Read, ShellIoMode::Replace, ShellIoMode::Write] {
            let mut e = editor(readonly);
            let marks = [e.mark('['), e.mark(']')];
            let lines = if mode == ShellIoMode::Read {
                0..0
            } else {
                0..1
            };
            let effects = e
                .execute_shell_io_os("cat".as_ref(), lines, mode, None)
                .unwrap();
            assert!(
                matches!(effects.as_slice(), [Effect::PrepareFilter { .. }]),
                "{readonly} {mode:?}: {effects:?}"
            );
            assert_eq!(e.buffer().undo_sequence(), 0);
            assert_eq!([e.mark('['), e.mark(']')], marks);
            assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
        }
    }
}
#[test]
fn a_tempname_failure_preserves_the_previous_marks_without_consuming_the_warning() {
    let mut e = editor(true);
    let marks = [e.mark('['), e.mark(']')];
    let effects = e.execute_filter_os("cat".as_ref(), 0..1).unwrap();
    let [Effect::PrepareFilter { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let effects = e.handle(Event::FilterPrepared {
        request: *request,
        result: Err(rv_core::IoError("E483: Can't get temp file name".into()).into()),
    });
    assert_eq!([e.mark('['), e.mark(']')], marks);
    assert_eq!(e.buffer().undo_sequence(), 0);
    assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
    assert!(effects.is_empty());
    assert!(!e.command_is_pending());
    assert_eq!(e.message(), Some("E483: Can't get temp file name"));
    assert!(e.message_keeps_text_cursor());
    let effects = e.execute_filter_os("cat".as_ref(), 0..1).unwrap();
    let [Effect::PrepareFilter { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let effects = e.handle(Event::FilterPrepared {
        request: *request,
        result: Ok(()),
    });
    assert!(matches!(effects.as_slice(), [Effect::WarnReadonly { .. }]));
}
