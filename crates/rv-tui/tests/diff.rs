use rv_tui::draw;
use rv_view::{Cell, Frame};

#[test]
fn incremental_output_matches_full_redraw() {
    let first = Frame::new(8, 3);
    let mut next = first.clone();
    next.set_cell(3, 1, Cell::new("x", 1));
    next.set_cursor(Some((4, 1)));
    let mut incremental = Vec::new();
    draw(&mut incremental, None, &first).unwrap();
    draw(&mut incremental, Some(&first), &next).unwrap();
    let mut full = Vec::new();
    draw(&mut full, None, &next).unwrap();
    let mut a = vt100::Parser::new(3, 8, 0);
    let mut b = vt100::Parser::new(3, 8, 0);
    a.process(&incremental);
    b.process(&full);
    assert_eq!(a.screen().contents(), b.screen().contents());
    assert_eq!(a.screen().cursor_position(), b.screen().cursor_position());
}

#[test]
fn unchanged_frame_does_not_reprint_cells() {
    let frame = Frame::new(8, 3);
    let mut bytes = Vec::new();
    draw(&mut bytes, Some(&frame), &frame).unwrap();
    assert!(!bytes.contains(&b' '));
}

#[test]
fn resize_clears_old_screen() {
    let mut old = Frame::new(8, 3);
    old.set_cell(7, 2, Cell::new("x", 1));
    let next = Frame::new(4, 2);
    let mut bytes = Vec::new();
    draw(&mut bytes, None, &old).unwrap();
    draw(&mut bytes, Some(&old), &next).unwrap();
    let mut parser = vt100::Parser::new(3, 8, 0);
    parser.process(&bytes);
    assert!(!parser.screen().contents().contains('x'));
}

#[test]
fn overwriting_wide_cells_matches_full_redraw() {
    let mut first = Frame::new(8, 3);
    first.set_cell(2, 1, Cell::new("日", 2));
    first.set_cell(3, 1, Cell::new("", 0));
    let mut next = Frame::new(8, 3);
    next.set_cell(2, 1, Cell::new("x", 1));
    let mut bytes = Vec::new();
    draw(&mut bytes, None, &first).unwrap();
    draw(&mut bytes, Some(&first), &next).unwrap();
    let mut incremental = vt100::Parser::new(3, 8, 0);
    incremental.process(&bytes);
    let mut bytes = Vec::new();
    draw(&mut bytes, None, &next).unwrap();
    let mut full = vt100::Parser::new(3, 8, 0);
    full.process(&bytes);
    assert_eq!(incremental.screen().contents(), full.screen().contents());
}
