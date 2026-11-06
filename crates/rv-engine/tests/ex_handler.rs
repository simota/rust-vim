use std::cell::RefCell;
use std::rc::Rc;

use rv_engine::{
    Editor, Effect, Event, ExHandler, Key, KeySource, Register, RegisterKind, RegisterName,
};

fn keys(editor: &mut Editor, input: &str) -> Vec<Effect> {
    let mut effects = Vec::new();
    for c in input.chars() {
        effects.extend(editor.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        })));
    }
    effects
}

#[derive(Default)]
struct Handler {
    calls: RefCell<Vec<(String, Option<KeySource>)>>,
}
impl ExHandler for Handler {
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        self.calls
            .borrow_mut()
            .push((command.into(), editor.input_context().map(|key| key.source)));
        match command {
            "outer" => Ok(editor.execute_ex("inner")),
            "inner" | "quit" => Ok(vec![Effect::Quit]),
            "fail" => Err("Ex失敗".into()),
            _ => Ok(Vec::new()),
        }
    }
}

#[test]
fn injected_handler_receives_the_original_command_and_returns_effects() {
    let handler = Rc::new(Handler::default());
    let mut editor = Editor::default().with_ex_handler(handler.clone());
    assert_eq!(keys(&mut editor, ":quit\r"), vec![Effect::Quit]);
    assert_eq!(
        *handler.calls.borrow(),
        vec![("quit".into(), Some(KeySource::Typed))]
    );
    assert!(editor.command_line().is_none());
}

#[test]
fn the_same_handler_can_reenter_without_disappearing_or_borrowing_it_mutably() {
    let handler = Rc::new(Handler::default());
    let mut editor = Editor::default().with_ex_handler(handler.clone());
    assert_eq!(editor.execute_ex("outer"), vec![Effect::Quit]);
    assert_eq!(
        *handler.calls.borrow(),
        vec![("outer".into(), None), ("inner".into(), None)]
    );
    assert_eq!(editor.execute_ex("inner"), vec![Effect::Quit]);
    assert_eq!(handler.calls.borrow().len(), 3);
}

#[test]
fn an_error_discards_the_macro_tail_and_preserves_following_typed_input() {
    let handler = Rc::new(Handler::default());
    let mut editor = Editor::with_text("abc".into()).with_ex_handler(handler);
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: ":fail\riX\x1b".into(),
            kind: RegisterKind::Charwise,
        },
    );
    keys(&mut editor, "@a");
    assert_eq!(editor.message(), Some("Ex失敗"));
    keys(&mut editor, "iT\x1b");
    assert_eq!(editor.buffer().text(), "Tabc");
}

#[test]
fn only_typed_command_entry_updates_the_command_register() {
    let handler = Rc::new(Handler::default());
    let mut editor = Editor::default().with_ex_handler(handler.clone());
    keys(&mut editor, ":typed\r");
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: ":macro\r".into(),
            kind: RegisterKind::Charwise,
        },
    );
    keys(&mut editor, "@a");
    assert_eq!(
        editor
            .register(RegisterName::new(':').unwrap())
            .unwrap()
            .text
            .as_str(),
        "typed"
    );
    assert_eq!(
        handler.calls.borrow()[1],
        ("macro".into(), Some(KeySource::Macro))
    );
}

#[test]
fn a_successful_empty_result_does_not_abort_the_macro_after_an_earlier_error() {
    let handler = Rc::new(Handler::default());
    let mut editor = Editor::with_text("abc".into()).with_ex_handler(handler);
    editor.execute_ex("fail");
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: ":ok\riX\x1b".into(),
            kind: RegisterKind::Charwise,
        },
    );
    keys(&mut editor, "@a");
    assert_eq!(editor.buffer().text(), "Xabc");
}
