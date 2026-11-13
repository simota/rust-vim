use rv_engine::{CommandLineCompletion, Editor, Effect, Event, ExHandler, Key};
use rv_view::{Frame, Renderer};
use std::rc::Rc;
struct Handler;
impl ExHandler for Handler {
    fn execute(&self, _: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        Ok(Vec::new())
    }
    fn complete_command_line(&self, _: &Editor, _: &str) -> CommandLineCompletion {
        CommandLineCompletion::LiteralWithDiagnostic(
            "E944: Reverse range in character class".into(),
        )
    }
}
fn row(frame: &Frame, y: u16) -> String {
    (0..80)
        .map(|x| frame.cell(x, y).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .to_owned()
}
#[test]
fn completion_diagnostic_scrolls_and_survives_escape_redraw_without_an_acknowledgement() {
    let mut editor =
        Editor::with_text("alpha\nnext\nlast\n".into()).with_ex_handler(Rc::new(Handler));
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    for c in ":nmap [z-a]\t".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), "last");
    assert_eq!(row(&frame, 21), ":nmap [z-a]...");
    assert_eq!(row(&frame, 22), "E944: Reverse range in character class");
    assert_eq!(row(&frame, 23), ":nmap [z-a]^I");
    assert_eq!(frame.cursor(), Some((13, 23)));
    editor.handle(Event::Key(Key::Escape));
    editor.handle(Event::Key(Key::Char('\x0c')));
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), "last");
    assert_eq!(row(&frame, 21), ":nmap [z-a]...");
    assert_eq!(row(&frame, 22), "E944: Reverse range in character class");
    assert_eq!(row(&frame, 23), "");
    assert_eq!(frame.cursor(), Some((0, 23)));
    assert!(editor.history_output().is_none());
}
