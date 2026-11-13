use rv_core::ByteText;
use rv_engine::{CommandLineCompletion, Editor, Effect, Event, ExHandler, Key};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
struct Legacy(Cell<usize>);
impl ExHandler for Legacy {
    fn execute(&self, _: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        Ok(Vec::new())
    }
    fn complete_command_line(&self, _: &Editor, _: &str) -> CommandLineCompletion {
        self.0.set(self.0.get() + 1);
        CommandLineCompletion::Literal
    }
}
#[test]
fn legacy_completion_receives_unicode_but_never_silently_decodes_raw_bytes() {
    let editor = Editor::default();
    let handler = Legacy(Cell::new(0));
    assert_eq!(
        handler.complete_command_line_text(&editor, &"e ÿ".into()),
        CommandLineCompletion::Literal
    );
    assert_eq!(
        handler.complete_command_line_text(&editor, &ByteText::from_bytes(b"e \xff")),
        CommandLineCompletion::Unavailable
    );
    assert_eq!(handler.0.get(), 1);
}
struct BytesHandler(Rc<RefCell<Vec<ByteText>>>);
impl ExHandler for BytesHandler {
    fn execute(&self, _: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        Ok(Vec::new())
    }
    fn complete_command_line(&self, _: &Editor, _: &str) -> CommandLineCompletion {
        panic!("byte callback required")
    }
    fn complete_command_line_text(&self, _: &Editor, command: &ByteText) -> CommandLineCompletion {
        self.0.borrow_mut().push(command.clone());
        if command.has_raw_bytes() {
            CommandLineCompletion::Literal
        } else {
            CommandLineCompletion::Matches {
                start: 2,
                matches: vec![ByteText::from_bytes(b"bad\xff")],
            }
        }
    }
}
#[test]
fn input_completion_delivers_original_bytes_after_editing_a_unique_raw_candidate() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut editor = Editor::default().with_ex_handler(Rc::new(BytesHandler(seen.clone())));
    for c in ":e ba\t\t".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    assert_eq!(
        seen.borrow()
            .iter()
            .map(|v| v.to_bytes())
            .collect::<Vec<_>>(),
        vec![b"e ba".to_vec(), b"e bad\xff".to_vec()]
    );
    assert_eq!(
        editor.command_line_text().unwrap().to_bytes(),
        b"e bad\xff\t"
    );
}
