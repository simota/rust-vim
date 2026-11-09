use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key, RequestId};
use std::rc::Rc;
fn loaded() -> Loaded {
    Loaded {
        readonly: true,
        text: "abcdef\nnext\nlast".into(),
        options: FileOptions::default(),
        meta: Some(FileMeta {
            modified: None,
            len: 17,
        }),
        recovery: None,
        roundtrip_warning: false,
    }
}
fn editor() -> (Editor, RequestId) {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = e.open_file("source".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(loaded()),
    });
    let mut effects = e.execute_ex(r"g/^a/read %:s/\(/X/");
    for _ in 0..4 {
        if let Some(request) = effects.iter().find_map(|effect| match effect {
            Effect::WarnReadonly { request } => Some(*request),
            _ => None,
        }) {
            return (e, request);
        }
        assert!(effects.contains(&Effect::ContinueInput), "{effects:?}");
        effects = e.handle(Event::ContinueInput);
    }
    panic!("readonly warning missing")
}
#[test]
fn global_read_finishes_aggregation_before_its_single_acknowledgement() {
    let (mut e, request) = editor();
    let effects = e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(loaded()),
    });
    assert!(!e.global_is_active());
    assert_eq!(
        e.readonly_history_messages().unwrap(),
        ["\"source\" [readonly] 3L, 17B", "3 more lines"]
    );
    assert!(e.message_acknowledgement().is_some());
    e.handle(Event::Key(Key::Enter));
    assert!(!e.command_is_pending());
    assert_eq!(e.buffer().text(), "abcdef\nabcdef\nnext\nlast\nnext\nlast");
}
#[test]
fn interrupted_global_read_keeps_its_interrupted_line_after_the_warning() {
    let (mut e, request) = editor();
    e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    assert!(!e.global_is_active());
    assert_eq!(e.readonly_history_messages().unwrap(), ["Interrupted"]);
    e.handle(Event::Key(Key::Enter));
    assert!(!e.command_is_pending());
    assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
}
