use rv_engine::{Editor, Event, Key};
use rv_view::{Frame, Renderer};
#[test]
fn command_line_cursor_uses_the_edited_position_in_display_cells() {
    let mut e = Editor::default();
    for c in ":界abc".chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
    e.handle(Event::Key(Key::Left));
    e.handle(Event::Key(Key::Left));
    let mut frame = Frame::new(80, 24);
    let mut renderer = Renderer::default();
    renderer.prepare(&mut e);
    renderer.render(&e, &mut frame);
    assert_eq!(frame.cursor(), Some((4, 23)));
    let text: String = (0..80)
        .map(|c| frame.cell(c, 23).unwrap().text.as_str())
        .collect();
    assert_eq!(text.trim_end(), ":界abc");
}

#[test]
fn dot_insert_clears_a_rendered_undo_footer_without_an_intermediate_insert_frame() {
    let mut e = Editor::with_text("abcdef".into());
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    let footer = |frame: &Frame| -> String {
        (0..80)
            .map(|c| frame.cell(c, 23).unwrap().text.as_str())
            .collect::<String>()
            .trim_end()
            .into()
    };
    for key in [
        Key::Char('i'),
        Key::Char('X'),
        Key::Right,
        Key::Alt('a'),
        Key::Escape,
        Key::Char('u'),
    ] {
        e.handle(Event::Key(key));
        renderer.prepare_interactive(&mut e);
        renderer.render(&e, &mut frame);
    }
    assert!(footer(&frame).contains("before #2"));
    e.handle(Event::Key(Key::Char('.')));
    assert_eq!(e.message(), None);
    renderer.prepare_interactive(&mut e);
    renderer.render(&e, &mut frame);
    assert_eq!(footer(&frame), "");
    assert_eq!(e.buffer().text(), "Xaábcdef");
}
