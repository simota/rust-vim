use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use std::rc::Rc;
#[test]
fn global_tempname_error_waits_for_one_acknowledgement_without_undo_or_a_warning() {
    for readonly in [false, true] {
        let mut e = Editor::with_text("abcdef\nnext\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        e.set_option("ro", OptionValue::Bool(readonly)).unwrap();
        let mut effects = e.execute_ex("g/^a/read !true");
        while effects == [Effect::ContinueInput] {
            effects = e.handle(Event::ContinueInput);
        }
        let [Effect::PrepareFilter { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        let mut effects = e.handle(Event::FilterPrepared {
            request: *request,
            result: Err(rv_core::IoError("E483: Can't get temp file name".into()).into()),
        });
        while effects == [Effect::ContinueInput] {
            effects = e.handle(Event::ContinueInput);
        }
        assert!(effects.is_empty());
        assert!(e.history_output().is_some());
        assert!(e.command_is_pending());
        assert_eq!(e.buffer().undo_sequence(), 0);
        assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
        assert!(e.handle(Event::Key(Key::Enter)).is_empty());
        assert!(e.history_output().is_none());
        assert!(!e.command_is_pending());
    }
}
