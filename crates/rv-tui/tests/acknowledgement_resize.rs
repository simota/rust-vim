use rv_engine::{Editor, Event, Key};
use rv_view::{Frame, Renderer};
#[test]
fn resizing_a_retained_acknowledgement_preserves_a_clipped_wide_cell() {
    let mut e = Editor::default();
    let mut renderer = Renderer::default();
    e.show_output(vec![format!("{}{}", "x".repeat(22), "界".repeat(40))]);
    let mut frame = Frame::new(80, 24);
    renderer.render(&e, &mut frame);
    let mut parser = vt100::Parser::new(24, 80, 0);
    let mut bytes = Vec::new();
    rv_tui::draw(&mut bytes, None, &frame).unwrap();
    parser.process(&bytes);
    for cols in [41, 80, 40, 80] {
        parser.set_size(24, cols);
        let expected = parser.screen().contents();
        let previous = frame.clone();
        e.handle(Event::Resize { cols, rows: 24 });
        renderer.render(&e, &mut frame);
        bytes.clear();
        rv_tui::draw(&mut bytes, Some(&previous), &frame).unwrap();
        parser.process(&bytes);
        assert_eq!(parser.screen().contents(), expected);
    }
    let previous = frame.clone();
    e.handle(Event::Key(Key::Enter));
    renderer.render(&e, &mut frame);
    bytes.clear();
    rv_tui::draw(&mut bytes, Some(&previous), &frame).unwrap();
    parser.process(&bytes);
    let mut expected = vt100::Parser::new(24, 80, 0);
    bytes.clear();
    rv_tui::draw(&mut bytes, None, &frame).unwrap();
    expected.process(&bytes);
    assert_eq!(parser.screen().contents(), expected.screen().contents());
}
