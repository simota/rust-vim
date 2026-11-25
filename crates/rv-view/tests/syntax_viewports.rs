use rv_engine::{Editor, Event, Key};
use rv_view::{Frame, Renderer};

#[test]
fn syntax_viewport_uses_drawn_bytes_on_a_wrapped_line() {
    let mut editor = Editor::with_text("日".repeat(500));
    editor.handle(Event::Resize { cols: 10, rows: 5 });
    editor.handle(Event::Key(Key::Char('$')));
    assert_eq!(editor.cursor(), (0, 1497));
    let mut renderer = Renderer::default();
    renderer.prepare_interactive(&mut editor);
    let mut frame = Frame::new(0, 0);
    frame.track_syntax_viewports(true);
    renderer.render(&editor, &mut frame);
    let [(_, bytes)] = frame.syntax_viewports() else {
        panic!("{:?}", frame.syntax_viewports());
    };
    assert_eq!(bytes.end, 1500);
    assert!(bytes.start >= 1440, "{bytes:?}");
    assert_eq!(bytes.start % 3, 0);
}
