use rv_engine::{Editor, Effect, Event, ExHandler, Key};
use rv_view::{Frame, Renderer};
use std::rc::Rc;
struct Message {
    raw: bool,
    text: String,
}
impl ExHandler for Message {
    fn execute(&self, editor: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        if self.raw {
            editor.report_raw_text_cursor_message(self.text.clone());
        } else {
            editor.report_text_cursor_message(self.text.clone());
        }
        Ok(Vec::new())
    }
}
#[test]
fn raw_c1_message_preserves_the_command_cells_it_skips() {
    for (raw, command, text, expected) in [
        (true, ":nmap\r", "n  \u{80}          x", "n  ap          x"),
        (
            false,
            ":set <Char-128>?\r",
            "     <\u{80}>        CUSTOM",
            "     <  >        CUSTOM",
        ),
    ] {
        let mut editor = Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(Message {
            raw,
            text: text.into(),
        }));
        let mut renderer = Renderer::default();
        let mut frame = Frame::new(80, 24);
        for c in command.chars() {
            editor.handle(Event::Key(if c == '\r' {
                Key::Enter
            } else {
                Key::Char(c)
            }));
            renderer.prepare_interactive(&mut editor);
            renderer.render(&editor, &mut frame);
        }
        let footer: String = (0..80)
            .map(|column| frame.cell(column, 23).unwrap().text.as_str())
            .collect();
        assert_eq!(footer.trim_end(), expected);
        assert_eq!(frame.cursor(), Some((0, 0)));
    }
}
