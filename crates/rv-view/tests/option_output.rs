use rv_engine::{Editor, Effect, Event, ExHandler, Key, OptionValue};
use rv_view::{Frame, Renderer};
use std::rc::Rc;
struct Query;
impl ExHandler for Query {
    fn execute(&self, editor: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        editor.report_text_cursor_lines(vec!["  shiftwidth=8".into(), "nonumber".into()]);
        editor
            .set_option("number", OptionValue::Bool(true))
            .unwrap();
        Ok(Vec::new())
    }
}
#[test]
fn query_ack_keeps_the_visible_body_until_redraw() {
    let mut editor = Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(Rc::new(Query));
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    for c in ":set sw? nu? nu\r".chars() {
        editor.handle(Event::Key(if c == '\r' {
            Key::Enter
        } else {
            Key::Char(c)
        }));
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
    }
    for _ in 0..2 {
        let first: String = (0..80)
            .map(|x| frame.cell(x, 0).unwrap().text.as_str())
            .collect();
        assert_eq!(first.trim_end(), "last");
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
    }
    editor.handle(Event::Key(Key::Enter));
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    let first: String = (0..80)
        .map(|x| frame.cell(x, 0).unwrap().text.as_str())
        .collect();
    assert_eq!(first.trim_end(), "  1 abcdef");
}
