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
fn numberwidth_controls_the_minimum_gutter_without_truncating_line_numbers() {
    let mut editor = Editor::with_text(vec!["a"; 100].join("\n"));
    editor.set_option("nu", OptionValue::Bool(true)).unwrap();
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    for (width, gutter) in [(9, 9), (1, 4), (2, 4)] {
        editor.set_option("nuw", OptionValue::Int(width)).unwrap();
        renderer.prepare(&mut editor);
        renderer.render(&editor, &mut frame);
        assert_eq!(frame.cursor(), Some((gutter, 0)));
        assert_eq!(frame.cell(gutter - 2, 0).unwrap().text, "1");
        assert_eq!(frame.cell(gutter, 0).unwrap().text, "a");
    }
}

#[test]
fn a_number_gutter_as_wide_as_the_screen_hides_the_buffer_text() {
    let mut editor = Editor::with_text("alpha\nnext\nlast".into());
    editor.handle(Event::Resize { cols: 16, rows: 24 });
    editor.set_option("nu", OptionValue::Bool(true)).unwrap();
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(16, 24);
    for (width, before_edge, edge) in [(16, "1", " "), (17, " ", "2"), (20, " ", " ")] {
        editor.set_option("nuw", OptionValue::Int(width)).unwrap();
        renderer.prepare(&mut editor);
        renderer.render(&editor, &mut frame);
        assert_eq!(frame.cursor(), Some((15, 22)));
        assert_eq!(frame.cell(14, 0).unwrap().text, before_edge);
        assert_eq!(frame.cell(15, 0).unwrap().text, edge);
        assert!((1..23).all(|row| frame.cell(0, row).unwrap().text == " "));
        editor.handle(Event::Key(Key::Char('j')));
    }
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
