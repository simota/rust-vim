use rv_engine::{Editor, Event, Key};
use rv_view::{Frame, Renderer};

fn row(frame: &Frame, row: u16) -> String {
    (0..frame.dimensions().0)
        .map(|x| frame.cell(x, row).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .to_owned()
}
fn draw(editor: &mut Editor, renderer: &mut Renderer, cached: bool) -> Frame {
    let mut frame = Frame::new(80, 24);
    if cached {
        renderer.prepare_interactive(editor);
        renderer.render(editor, &mut frame);
    } else {
        rv_view::render(editor, &mut frame);
    }
    frame
}
#[test]
fn startup_messages_appear_on_a_blank_screen_before_the_buffer_is_drawn() {
    for cached in [false, true] {
        let mut editor = Editor::with_text("Z\nnext\nlast\nend".into());
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        editor.show_startup_output(vec!["\"source\" 4L, 18B".into()], None);
        let mut renderer = Renderer::default();
        let frame = draw(&mut editor, &mut renderer, cached);
        assert_eq!(row(&frame, 0), "\"source\" 4L, 18B");
        assert_eq!(row(&frame, 1), "Press ENTER or type command to continue");
        for y in 2..24 {
            assert_eq!(row(&frame, y), "");
        }
        assert_eq!(frame.cursor(), Some((39, 1)));
        editor.handle(Event::Key(Key::Enter));
        let frame = draw(&mut editor, &mut renderer, cached);
        assert_eq!(row(&frame, 0), "Z");
        assert_eq!(row(&frame, 1), "next");
        assert_eq!(row(&frame, 23), "");
        assert_eq!(frame.cursor(), Some((0, 0)));
    }
}
#[test]
fn the_last_kept_startup_message_is_restored_after_acknowledgement() {
    for cached in [false, true] {
        let mut editor = Editor::default();
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        let kept = "4 fewer lines; before #1  0 seconds ago";
        editor.show_startup_output(vec![format!("\"source\" 4L, 18B{kept}")], Some(kept.into()));
        let mut renderer = Renderer::default();
        let frame = draw(&mut editor, &mut renderer, cached);
        assert_eq!(row(&frame, 0), format!("\"source\" 4L, 18B{kept}"));
        editor.handle(Event::Key(Key::Enter));
        let frame = draw(&mut editor, &mut renderer, cached);
        assert_eq!(row(&frame, 23), kept);
        assert_eq!(frame.cursor(), Some((0, 0)));
    }
}

#[test]
fn a_narrow_startup_prompt_wraps_before_acknowledgement() {
    let mut editor = Editor::with_text("Z\nnext".into());
    editor.handle(Event::Resize { cols: 20, rows: 24 });
    editor.show_startup_output(vec!["\"~/source\" 4L, 18B".into()], None);
    let mut renderer = Renderer::default();
    let frame = draw(&mut editor, &mut renderer, true);
    assert_eq!(row(&frame, 0), "\"~/source\" 4L, 18B");
    assert_eq!(row(&frame, 1), "Press ENTER or type");
    assert_eq!(row(&frame, 2), "command to continue");
    assert_eq!(frame.cursor(), Some((19, 2)));
    editor.handle(Event::Key(Key::Enter));
    let frame = draw(&mut editor, &mut renderer, true);
    assert_eq!(row(&frame, 0), "Z");
    assert_eq!(row(&frame, 23), "");
    assert_eq!(frame.cursor(), Some((0, 0)));
}

#[test]
fn later_startup_questions_keep_the_logical_cache_after_cooked_erase() {
    let mut editor = Editor::with_text("abc\nnext".into());
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    let mut frame = Frame::new(80, 24);
    let previous = rv_view::render_startup_buffer_update(&editor, &mut frame, None);
    for c in "iZ\x1b".chars() {
        editor.handle(Event::Key(if c == '\x1b' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
    let cached = rv_view::render_startup_buffer_update(&editor, &mut frame, Some(&previous));
    assert_eq!(row(&frame, 0), "Zabc");
    assert_eq!(row(&frame, 1), "");
    assert_eq!(row(&cached, 1), "next");
    rv_view::render_startup_buffer_update(&editor, &mut frame, Some(&cached));
    assert_eq!(row(&frame, 1), "");
}

#[test]
fn startup_resize_keeps_the_cache_at_the_bottom_and_the_terminal_at_the_top() {
    for (cols, rows, end) in [(40, 12, (40, 3)), (100, 30, (100, 28))] {
        let mut editor = Editor::with_text("abc\nnext\nlast\nend".into());
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        let mut old = Frame::new(80, 24);
        let cache = rv_view::render_startup_buffer_update(&editor, &mut old, None);
        for c in "iZ\x1b".chars() {
            editor.handle(Event::Key(if c == '\x1b' {
                Key::Escape
            } else {
                Key::Char(c)
            }));
        }
        editor.handle(Event::Resize { cols, rows });
        let mut actual = Frame::new(cols, rows);
        for y in 0..rows.min(24) {
            for x in 0..cols.min(80) {
                actual.set_cell(x, y, old.cell(x, y).unwrap().clone());
            }
        }
        let body = rv_view::render_startup_buffer_update(&editor, &mut actual, Some(&cache));
        assert_eq!(row(&actual, 0), "Zabc");
        assert_eq!(row(&actual, 1), "next");
        assert_eq!(rv_view::startup_body_output_end(&body, &cache), Some(end));
        assert_eq!(row(&actual, rows - 2), "");
        if rows == 30 {
            assert_eq!(row(&actual, 4), "~");
            assert_eq!(row(&actual, 23), "");
        } else {
            assert_eq!(row(&actual, 4), "");
        }
    }
}
