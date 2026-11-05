use rv_engine::{Editor, Event};
use rv_view::{Frame, render};

#[test]
fn empty_buffer_has_tildes_below_first_line() {
    let mut editor = Editor::default();
    editor.handle(Event::Resize { cols: 4, rows: 4 });
    let mut frame = Frame::new(1, 1);
    render(&editor, &mut frame);
    assert_eq!(frame.dimensions(), (4, 4));
    assert_eq!(frame.cell(0, 0).unwrap().text, " ");
    assert_eq!(frame.cell(0, 1).unwrap().text, "~");
    assert_eq!(frame.cell(0, 2).unwrap().text, "~");
    assert_eq!(frame.cell(0, 3).unwrap().text, " ");
    assert_eq!(frame.cursor(), Some((0, 0)));
}

#[test]
fn zero_sized_terminal_has_no_cursor_or_cells() {
    let mut editor = Editor::default();
    editor.handle(Event::Resize { cols: 0, rows: 0 });
    let mut frame = Frame::new(4, 4);
    render(&editor, &mut frame);
    assert_eq!(frame.cell(0, 0), None);
    assert_eq!(frame.cursor(), None);
}

#[test]
fn render_resets_previous_cells() {
    let editor = Editor::default();
    let mut frame = Frame::new(80, 24);
    frame.set_cell(2, 2, rv_view::Cell::new("x", 1));
    render(&editor, &mut frame);
    assert_eq!(frame.cell(2, 2).unwrap().text, " ");
}

#[test]
fn command_line_tracks_unicode_cell_width_and_cursor() {
    use rv_engine::Key;
    let mut editor = Editor::default();
    editor.handle(Event::Resize { cols: 8, rows: 3 });
    for c in ":日e\u{301}".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    let mut frame = Frame::new(8, 3);
    render(&editor, &mut frame);
    assert_eq!(frame.cell(1, 2).unwrap().text, "日");
    assert_eq!(frame.cell(1, 2).unwrap().width, 2);
    assert_eq!(frame.cell(2, 2).unwrap().width, 0);
    assert_eq!(frame.cell(3, 2).unwrap().text, "e\u{301}");
    assert_eq!(frame.cursor(), Some((4, 2)));
}

#[test]
fn inserted_text_is_visible_with_the_logical_cursor() {
    use rv_engine::Key;
    let mut editor = Editor::default();
    for c in "i日a".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    let mut frame = Frame::new(80, 24);
    render(&editor, &mut frame);
    assert_eq!(frame.cell(0, 0).unwrap().text, "日");
    assert_eq!(frame.cell(2, 0).unwrap().text, "a");
    assert_eq!(frame.cursor(), Some((3, 0)));
}
