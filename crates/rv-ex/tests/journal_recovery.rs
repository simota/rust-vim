use rv_core::Buffer;
use rv_engine::{Editor, Effect, Event, Key};
use rv_ex::Executor;
use std::rc::Rc;

fn editor_with_proposal() -> Editor {
    let mut editor = Editor::with_text("disk".into());
    editor = editor.with_ex_handler(Rc::new(Executor));
    editor.enable_journaling();
    let target = editor.take_edit_journal_target();
    let effects = editor.handle(Event::EditJournalFound {
        target,
        token: 1,
        snapshot: Buffer::new("recovered".into()).snapshot(),
        cursor: Default::default(),
        torn_tail: false,
    });
    assert!(effects.is_empty());
    assert_eq!(editor.buffer().text(), "disk");
    assert!(editor.presentation_message().unwrap().contains(":recover"));
    editor
}

#[test]
fn recovery_applies_only_when_requested_and_is_undoable() {
    let mut editor = editor_with_proposal();
    let effects = editor.execute_ex("recover");
    let [
        Effect::AppendJournal { .. },
        Effect::AcceptEditJournal { token: 1, .. },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(editor.buffer().text(), "recovered");
    assert!(editor.is_modified());
    editor.handle(Event::Key(Key::Char('u')));
    assert_eq!(editor.buffer().text(), "disk");
}

#[test]
fn recovery_preserves_any_edits_made_after_the_proposal() {
    let mut editor = editor_with_proposal();
    editor.handle(Event::Key(Key::Char('x')));
    assert!(editor.execute_ex("recover").is_empty());
    assert_eq!(editor.buffer().text(), "isk");
    assert!(editor.is_modified());
}
