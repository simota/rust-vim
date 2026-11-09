use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use std::rc::Rc;
fn editor(rhs: &str) -> Editor {
    let mut e =
        Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.set_option("ro", OptionValue::Bool(true)).unwrap();
    e.execute_ex(&format!("nnoremap <silent> Q {rhs}"));
    e
}
#[test]
fn silent_mapping_does_not_suppress_the_warning_for_a_prepared_shell_read() {
    for command in ["read !true", "0read !true", "read !printf X", "%!true"] {
        let mut e = editor(&format!(":{command}<CR>"));
        let effects = e.handle(Event::Key(Key::Char('Q')));
        let [Effect::PrepareFilter { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        let effects = e.handle(Event::FilterPrepared {
            request: *request,
            result: Ok(()),
        });
        let [Effect::WarnReadonly { request }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        assert_eq!(e.buffer().undo_sequence(), 0);
        assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
        let effects = e.handle(Event::ReadonlyWarningDone {
            request: *request,
            interrupted: false,
        });
        assert!(matches!(effects.as_slice(), [Effect::RunFilter { .. }]));
        assert_eq!(e.buffer().undo_sequence(), 1);
    }
}
#[test]
fn silent_normal_and_substitute_mappings_warn_before_editing() {
    for rhs in ["x", "i<Esc>", ":%s/a/A/g<CR>"] {
        let mut e = editor(rhs);
        let effects = e.handle(Event::Key(Key::Char('Q')));
        assert!(
            effects
                .iter()
                .any(|effect| matches!(effect, Effect::WarnReadonly { .. })),
            "{rhs}: {effects:?}"
        );
        assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
        assert_eq!(e.buffer().undo_sequence(), 0);
    }
}
