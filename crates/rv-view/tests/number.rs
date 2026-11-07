use rv_engine::{Editor, Event, Key, OptionValue};
use rv_view::{Frame, Renderer};
#[test]
fn number_draws_the_gutter_and_offsets_the_body_cursor() {
    let mut e = Editor::with_text("abcdef\nnext".into());
    e.handle(Event::Resize { cols: 80, rows: 24 });
    e.set_option("nu", OptionValue::Bool(true)).unwrap();
    let mut r = Renderer::default();
    let mut f = Frame::new(80, 24);
    r.prepare(&mut e);
    r.render(&e, &mut f);
    assert_eq!(
        (0..10)
            .map(|c| f.cell(c, 0).unwrap().text.as_str())
            .collect::<String>(),
        "  1 abcdef"
    );
    assert_eq!(f.cursor(), Some((4, 0)));
    assert_eq!(f.cell(4, 1).unwrap().text, "n");
}
#[test]
fn wrapped_continuations_leave_a_blank_number_gutter() {
    let mut e = Editor::with_text(format!("{}Z", "a".repeat(80)));
    e.set_option("nu", OptionValue::Bool(true)).unwrap();
    e.handle(Event::Key(Key::Char('$')));
    let mut r = Renderer::default();
    let mut f = Frame::new(80, 24);
    r.prepare(&mut e);
    r.render(&e, &mut f);
    assert_eq!(f.cursor(), Some((8, 1)));
    assert!((0..4).all(|c| f.cell(c, 1).unwrap().text == " "));
    assert_eq!(f.cell(8, 1).unwrap().text, "Z");
}
#[test]
fn a_partly_hidden_top_line_uses_dashes_before_its_number() {
    let mut e = Editor::with_text(format!("{}Z", "·".repeat(3000)));
    e.set_option("ambw", OptionValue::Str("double".into()))
        .unwrap();
    e.handle(Event::Key(Key::Char('$')));
    let mut r = Renderer::default();
    let mut f = Frame::new(80, 24);
    r.prepare(&mut e);
    r.render(&e, &mut f);
    e.set_option("nu", OptionValue::Bool(true)).unwrap();
    r.prepare(&mut e);
    r.render(&e, &mut f);
    assert_eq!(
        (0..4)
            .map(|c| f.cell(c, 0).unwrap().text.as_str())
            .collect::<String>(),
        "--1 "
    );
}
