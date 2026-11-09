use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use rv_view::{Frame, Renderer};
#[test]
fn warning_restores_the_text_cursor_while_leaving_the_message_visible() {
    let mut editor = Editor::with_text("abc".into());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    let effects = editor.handle(Event::Key(Key::Char('x')));
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::WarnReadonly { request } => Some(*request),
            _ => None,
        })
        .unwrap();
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    renderer.render(&editor, &mut frame);
    assert_eq!(frame.cursor().unwrap().1, 23);
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    renderer.render(&editor, &mut frame);
    assert_eq!(frame.cursor(), Some((0, 0)));
    assert_eq!(
        editor.message(),
        Some("W10: Warning: Changing a readonly file")
    );
}
