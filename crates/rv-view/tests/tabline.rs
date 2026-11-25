use rv_engine::{Editor, FileCommand, OptionValue};
use rv_view::{Frame, Renderer};

fn line(frame: &Frame, row: u16) -> String {
    (0..80)
        .map(|col| frame.cell(col, row).unwrap().text.as_str())
        .collect()
}

#[test]
fn multiple_tabs_show_labels_and_offset_the_active_body_and_cursor() {
    let mut editor = Editor::with_text("one\ntwo".into());
    editor
        .set_option("modified", OptionValue::Bool(true))
        .unwrap();
    editor
        .execute_file_command(FileCommand::TabNew {
            position: None,
            path: None,
        })
        .unwrap();
    let mut frame = Frame::new(80, 24);
    let mut renderer = Renderer::default();
    renderer.prepare(&mut editor);
    renderer.render(&editor, &mut frame);

    let header = line(&frame, 0);
    assert!(header.starts_with(" + [No Name]  [No Name] "), "{header:?}");
    assert!(header.ends_with('X'));
    assert_eq!(frame.cursor(), Some((0, 1)));
    editor.select_tab(0).unwrap();
    renderer.prepare(&mut editor);
    renderer.render(&editor, &mut frame);
    assert!(line(&frame, 1).starts_with("one"));
    assert_eq!(frame.cursor(), Some((0, 1)));
}

#[test]
fn showtabline_controls_the_row_reserved_for_the_tab_bar() {
    for (option, tabs, row) in [(-1, 1, 1), (0, 2, 0), (1, 1, 0), (2, 1, 1), (3, 1, 1)] {
        let mut editor = Editor::with_text("one".into());
        editor
            .set_option("showtabline", OptionValue::Int(option))
            .unwrap();
        if tabs == 2 {
            editor
                .execute_file_command(FileCommand::TabNew {
                    position: None,
                    path: None,
                })
                .unwrap();
            editor.select_tab(0).unwrap();
        }
        let mut frame = Frame::new(80, 24);
        rv_view::render(&editor, &mut frame);
        assert_eq!(frame.cursor(), Some((0, row)));
        assert!(line(&frame, row).starts_with("one"));
        if row == 1 {
            assert!(line(&frame, 0).starts_with(" [No Name] "));
            assert!(line(&frame, 0).ends_with(' '));
        }
    }
}
