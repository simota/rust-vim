use rv_engine::{Editor, Event, Key};
use rv_view::{Frame, Renderer};
#[test]
fn scrolling_a_resized_more_screen_preserves_the_clipped_wide_cells() {
    let mut e = Editor::default();
    e.show_output(vec![format!("{}{}", "x".repeat(40), "界".repeat(20)); 60]);
    let mut r = Renderer::default();
    let mut f = Frame::new(80, 24);
    r.render(&e, &mut f);
    let mut parser = vt100::Parser::new(24, 80, 0);
    let mut bytes = Vec::new();
    rv_tui::draw(&mut bytes, None, &f).unwrap();
    parser.process(&bytes);
    parser.set_size(24, 41);
    let old = f.clone();
    e.handle(Event::Resize { cols: 41, rows: 24 });
    r.render(&e, &mut f);
    bytes.clear();
    rv_tui::draw(&mut bytes, Some(&old), &f).unwrap();
    parser.process(&bytes);
    let before = parser.screen().rows(0, 41).collect::<Vec<_>>();
    let old = f.clone();
    e.handle(Event::Key(Key::Char('j')));
    r.render(&e, &mut f);
    bytes.clear();
    rv_tui::draw(&mut bytes, Some(&old), &f).unwrap();
    parser.process(&bytes);
    let after = parser.screen().rows(0, 41).collect::<Vec<_>>();
    assert_eq!(&after[..21], &before[1..22]);
}

#[test]
fn more_help_at_the_right_margin_keeps_a_visible_pending_wrap_cursor() {
    let mut e = Editor::default();
    e.show_output(vec!["line".into(); 60]);
    let mut r = Renderer::default();
    let mut f = Frame::new(80, 24);
    r.render(&e, &mut f);
    let mut parser = vt100::Parser::new(24, 80, 0);
    let mut bytes = Vec::new();
    rv_tui::draw(&mut bytes, None, &f).unwrap();
    parser.process(&bytes);
    for _ in 0..2 {
        let old = f.clone();
        parser.set_size(24, 40);
        e.handle(Event::Resize { cols: 40, rows: 24 });
        r.render(&e, &mut f);
        bytes.clear();
        rv_tui::draw(&mut bytes, Some(&old), &f).unwrap();
        parser.process(&bytes);
        assert!(!parser.screen().hide_cursor());
        assert_eq!(parser.screen().cursor_position(), (23, 40));
    }
}
