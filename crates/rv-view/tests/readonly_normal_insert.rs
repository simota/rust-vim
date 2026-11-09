use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use rv_view::{Frame, Renderer};
fn footer(editor: &mut Editor) -> String {
    let mut renderer = Renderer::default();
    renderer.prepare(editor);
    let mut frame = Frame::new(80, 24);
    renderer.render(editor, &mut frame);
    (0..80)
        .map(|col| frame.cell(col, 23).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .into()
}
#[test]
fn inline_insert_warning_keeps_its_mode_prefix_until_escape() {
    let mut editor = Editor::with_text("abc\nnext".into());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    let request = editor
        .handle(Event::Key(Key::Char('i')))
        .into_iter()
        .find_map(|effect| match effect {
            Effect::WarnReadonly { request } => Some(request),
            _ => None,
        })
        .unwrap();
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    assert_eq!(
        footer(&mut editor),
        "-- INSERT -- W10: Warning: Changing a readonly file"
    );
    editor.handle(Event::Key(Key::Char('X')));
    assert_eq!(
        footer(&mut editor),
        "-- INSERT -- W10: Warning: Changing a readonly file"
    );
    editor.handle(Event::Key(Key::Escape));
    assert_eq!(footer(&mut editor), "");
}

#[test]
fn typed_insert_warning_shows_the_mode_and_warning_until_escape() {
    let mut editor = Editor::with_text("abc\nnext".into());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    let request = editor
        .handle(Event::Key(Key::Char('a')))
        .into_iter()
        .find_map(|effect| match effect {
            Effect::WarnReadonly { request } => Some(request),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        footer(&mut editor),
        "-- INSERT -- W10: Warning: Changing a readonly file"
    );
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    editor.handle(Event::Key(Key::Char('X')));
    assert_eq!(
        footer(&mut editor),
        "-- INSERT -- W10: Warning: Changing a readonly file"
    );
    editor.handle(Event::Key(Key::Escape));
    assert_eq!(footer(&mut editor), "");
}
