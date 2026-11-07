use rv_engine::{Editor, Event, Key, OptionValue};
use rv_view::{Frame, Renderer, render};
fn wide(e: &mut Editor) {
    e.set_option("ambw", OptionValue::Str("double".into()))
        .unwrap();
}
#[test]
fn ambiguous_cells_cursor_and_wrapping_follow_ambiwidth() {
    let mut e = Editor::with_text("abc·Z".into());
    e.handle(Event::Resize { cols: 4, rows: 4 });
    wide(&mut e);
    for _ in 0..3 {
        e.handle(Event::Key(Key::Char('l')));
    }
    let mut f = Frame::new(4, 4);
    render(&e, &mut f);
    assert_eq!(f.cell(3, 0).unwrap().text, ">");
    assert_eq!(f.cell(0, 1).unwrap().text, "·");
    assert_eq!(f.cell(0, 1).unwrap().width, 2);
    assert_eq!(f.cell(1, 1).unwrap().width, 0);
    assert_eq!(f.cursor(), Some((0, 1)));
}
#[test]
fn switching_width_invalidates_the_long_line_layout_index() {
    let mut e = Editor::with_text(format!("{}Z", "·".repeat(3000)));
    e.handle(Event::Resize { cols: 80, rows: 5 });
    e.handle(Event::Key(Key::Char('$')));
    let mut renderer = Renderer::default();
    let mut f = Frame::new(80, 5);
    renderer.prepare(&mut e);
    renderer.render(&e, &mut f);
    wide(&mut e);
    renderer.prepare(&mut e);
    renderer.render(&e, &mut f);
    let mut plain = Frame::new(80, 5);
    render(&e, &mut plain);
    assert_eq!(f, plain);
    assert_eq!(f.cursor(), Some((0, 3)));
}
#[test]
fn command_line_and_output_pager_share_ambiguous_width() {
    let mut e = Editor::default();
    e.handle(Event::Resize { cols: 10, rows: 4 });
    wide(&mut e);
    for c in ":·X".chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
    let mut f = Frame::new(10, 4);
    render(&e, &mut f);
    assert_eq!(f.cell(1, 3).unwrap().width, 2);
    assert_eq!(f.cursor(), Some((4, 3)));
    e.handle(Event::Key(Key::Escape));
    e.show_output(vec!["······".into()]);
    render(&e, &mut f);
    assert_eq!(e.history_output().unwrap().lines(), ["·····", "·"]);
}
#[test]
fn narrowing_ambiguous_width_recomputes_the_skipped_rows_of_a_long_line() {
    let mut e = Editor::with_text(format!("{}Z", "·".repeat(3000)));
    e.handle(Event::Resize { cols: 80, rows: 24 });
    wide(&mut e);
    e.handle(Event::Key(Key::Char('$')));
    let mut renderer = Renderer::default();
    let mut f = Frame::new(80, 24);
    renderer.prepare(&mut e);
    renderer.render(&e, &mut f);
    e.set_option("ambw", OptionValue::Str("single".into()))
        .unwrap();
    renderer.prepare(&mut e);
    renderer.render(&e, &mut f);
    assert_eq!(f.cursor(), Some((40, 22)));
    assert_eq!(f.cell(40, 22).unwrap().text, "Z");
}
