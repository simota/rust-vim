use rv_engine::{Editor, Event, Key};
use rv_view::{Frame, Renderer};

fn input(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(if c == '\r' {
            Key::Enter
        } else {
            Key::Char(c)
        }));
    }
}
fn draw(editor: &mut Editor, renderer: &mut Renderer) -> Frame {
    let mut frame = Frame::new(80, 24);
    renderer.prepare_interactive(editor);
    renderer.render(editor, &mut frame);
    frame
}
fn footer(frame: &Frame) -> String {
    (0..80)
        .map(|col| frame.cell(col, 23).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .into()
}
#[test]
fn a_completed_command_is_cleared_when_the_text_window_scrolls() {
    for length in [1840, 1841, 4000] {
        let mut editor = Editor::with_text(format!("abcdef\n{}\n", "x".repeat(length)));
        let mut renderer = Renderer::default();
        draw(&mut editor, &mut renderer);
        input(&mut editor, ":\r");
        assert_eq!(footer(&draw(&mut editor, &mut renderer)), ":");
        input(&mut editor, "j");
        let frame = draw(&mut editor, &mut renderer);
        assert_eq!(frame.cursor(), Some((0, 0)));
        assert_eq!(footer(&frame), "", "length {length}");
        assert_eq!(footer(&draw(&mut editor, &mut renderer)), "");
    }
}
#[test]
fn a_completed_command_stays_visible_during_motion_without_scrolling() {
    for length in [1600, 1760] {
        let mut editor = Editor::with_text(format!("abcdef\n{}\n", "x".repeat(length)));
        let mut renderer = Renderer::default();
        draw(&mut editor, &mut renderer);
        input(&mut editor, ":\rj");
        assert_eq!(footer(&draw(&mut editor, &mut renderer)), ":");
    }
}
