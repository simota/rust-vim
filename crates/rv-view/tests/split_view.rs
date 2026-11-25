use rv_core::Pos;
use rv_engine::{Editor, Event, OptionValue, SplitDirection};
use rv_view::{Frame, Renderer};

#[test]
fn the_renderer_places_both_horizontal_panes_and_the_active_cursor() {
    let mut editor = Editor::with_text("one\ntwo\nthree".into());
    editor
        .set_option("splitbelow", OptionValue::Bool(true))
        .unwrap();
    editor
        .split_window(SplitDirection::Horizontal, Some(3))
        .unwrap();
    editor.set_cursor(Pos { line: 1, byte: 1 });
    let areas = editor.window_areas();
    let mut frame = Frame::new(80, 24);
    let mut renderer = Renderer::default();
    renderer.prepare(&mut editor);
    renderer.render(&editor, &mut frame);

    assert_eq!(frame.cell(0, areas[0].row).unwrap().text, "o");
    assert_eq!(frame.cell(0, areas[1].row).unwrap().text, "o");
    assert_eq!(frame.cursor(), Some((1, areas[1].row + 1)));
}

#[test]
fn the_renderer_wraps_text_at_the_pane_boundary_and_draws_the_separator() {
    let mut editor = Editor::with_text("abcdefghijklmnop\nxyz".into());
    editor
        .set_option("laststatus", OptionValue::Int(0))
        .unwrap();
    editor
        .set_option("splitright", OptionValue::Bool(true))
        .unwrap();
    editor.handle(Event::Resize { cols: 21, rows: 10 });
    editor.split_window(SplitDirection::Vertical, None).unwrap();
    let mut frame = Frame::new(21, 10);
    rv_view::render(&editor, &mut frame);

    assert_eq!(frame.cell(0, 1).unwrap().text, "k");
    assert_eq!(frame.cell(10, 0).unwrap().text, "|");
    assert_eq!(frame.cell(11, 0).unwrap().text, "a");
    assert_eq!(frame.cell(11, 1).unwrap().text, "k");
    assert_eq!(frame.cursor(), Some((11, 0)));
}

#[test]
fn renderer_preparation_scrolls_the_short_active_pane() {
    let mut editor = Editor::with_text(
        (1..=12)
            .map(|n| format!("line {n}"))
            .collect::<Vec<_>>()
            .join("\n"),
    );
    editor
        .split_window(SplitDirection::Horizontal, Some(3))
        .unwrap();
    editor.set_cursor(Pos { line: 10, byte: 2 });
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    renderer.prepare(&mut editor);
    renderer.render(&editor, &mut frame);

    let area = editor.window_areas()[0];
    let (col, row) = frame.cursor().expect("active cursor on screen");
    assert_eq!(col, 2);
    assert!((area.row..area.row + area.rows).contains(&row));
    assert_eq!(frame.cell(0, row).unwrap().text, "l");
}
