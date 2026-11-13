use rv_engine::{Editor, Effect, Event, Key, OptionValue, RequestId};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::default().with_ex_handler(Rc::new(rv_ex::Executor))
}
#[test]
fn expanded_option_is_applied_before_remaining_words_and_ex() {
    let mut e = editor();
    let effects = e.execute_ex("set sh? sh=$SHELL shcf=-ec sh? | w *.rs");
    let [Effect::ExpandOption { request, value, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(value, "$SHELL");
    let effects = e.handle(Event::OptionExpanded {
        request: *request,
        result: Ok("/custom/sh".into()),
    });
    assert!(
        matches!(effects.as_slice(), [Effect::ExpandFilename { shell, command_flag, .. }] if shell == std::path::Path::new("/custom/sh") && command_flag == "-ec")
    );
}
#[test]
fn queries_in_one_set_survive_asynchronous_expansion() {
    let mut e = editor();
    let effects = e.execute_ex("set sh? sh=$SHELL sh?");
    let [Effect::ExpandOption { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert!(
        e.handle(Event::OptionExpanded {
            request: *request,
            result: Ok("/custom/sh".into())
        })
        .is_empty()
    );
    assert_eq!(e.message(), Some("  shell=/bin/sh\n  shell=/custom/sh"));
}
#[test]
fn stale_and_cancelled_option_replies_do_not_apply_or_resume() {
    let mut e = editor();
    let effects = e.execute_ex("set sh=$SHELL shcf=-ec");
    let [Effect::ExpandOption { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let request = *request;
    assert!(
        e.handle(Event::OptionExpanded {
            request: RequestId(request.0 + 1),
            result: Ok("bad".into())
        })
        .is_empty()
    );
    assert_eq!(
        e.handle(Event::Key(Key::Char('\x03'))),
        vec![Effect::CancelFilename { request }]
    );
    assert!(
        e.handle(Event::OptionExpanded {
            request,
            result: Ok("bad".into())
        })
        .is_empty()
    );
    assert_eq!(e.option("sh"), Some(&OptionValue::Str("/bin/sh".into())));
    assert_eq!(e.option("shcf"), Some(&OptionValue::Str("-c".into())));
}

#[test]
fn failed_expansion_preserves_old_value_and_discards_generated_tail() {
    use rv_engine::{KeySource, QueuedKey};
    let mut e = Editor::with_text("XY".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = e.execute_ex("set sh=$SHELL shcf=-ec");
    let [Effect::ExpandOption { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let request = *request;
    e.handle(Event::Input(vec![
        QueuedKey {
            key: Key::Char('x'),
            source: KeySource::Macro,
            remap: false,
        },
        QueuedKey::typed(Key::Char('l')),
    ]));
    assert!(
        e.handle(Event::OptionExpanded {
            request,
            result: Err(rv_core::IoError("lookup failed".into()))
        })
        .is_empty()
    );
    assert_eq!(e.buffer().text(), "XY");
    assert_eq!(e.cursor(), (0, 1));
    assert_eq!(e.option("sh"), Some(&OptionValue::Str("/bin/sh".into())));
    assert_eq!(e.option("shcf"), Some(&OptionValue::Str("-c".into())));
}
