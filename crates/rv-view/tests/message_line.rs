use rv_engine::{Editor, Effect, Event, ExHandler, Key, MessageLine};
use rv_view::{Frame, Renderer};
use std::rc::Rc;
struct Query {
    leading: bool,
}
impl ExHandler for Query {
    fn execute(&self, editor: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        let logical = "  shellcmdflag= \u{301}x";
        let display = if self.leading {
            "  shellcmdflag= \u{301} x"
        } else {
            logical
        };
        editor.report_text_cursor_message_lines(vec![MessageLine::new(
            logical.as_bytes().to_vec(),
            display.into(),
        )]);
        Ok(Vec::new())
    }
}
#[test]
fn the_same_logical_message_can_own_distinct_physical_cell_positions() {
    for leading in [false, true] {
        let mut editor =
            Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(Query { leading }));
        let mut renderer = Renderer::default();
        let mut frame = Frame::new(80, 24);
        for c in ":query\r".chars() {
            editor.handle(Event::Key(if c == '\r' {
                Key::Enter
            } else {
                Key::Char(c)
            }));
            renderer.prepare_interactive(&mut editor);
            renderer.render(&editor, &mut frame);
        }
        assert_eq!(
            editor.message_bytes(),
            Some("  shellcmdflag= \u{301}x".as_bytes())
        );
        assert_eq!(
            frame.cell(if leading { 17 } else { 16 }, 23).unwrap().text,
            "x"
        );
        assert_eq!(frame.cursor(), Some((0, 0)));
    }
}
