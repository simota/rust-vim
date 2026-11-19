use rv_engine::{Editor, Event, Key, OptionValue};
use rv_view::{Frame, Renderer, Style};

#[test]
fn interactive_jumps_match_native_valid_screen_viewports() {
    // Native 8.2.3995 PTY observations; only the mode banner was suppressed
    // so that four-column terminals could accept the observation command.
    for (cols, rows, keys, top, row) in [
        (80, 24, "G", 77, 22),
        (80, 24, "GoX\x1b", 78, 22),
        (80, 24, "30G", 7, 22),
        (80, 24, "60G", 48, 11),
        (4, 3, "G", 98, 1),
        (4, 3, "GoX\x1b", 99, 1),
        (4, 3, "30G", 29, 0),
        (4, 3, "60G", 59, 0),
        (80, 4, "G", 97, 2),
        (80, 4, "GoX\x1b", 98, 2),
        (80, 4, "30G", 28, 1),
        (80, 4, "60G", 58, 1),
        (80, 5, "G", 96, 3),
        (80, 5, "GoX\x1b", 97, 3),
        (80, 5, "30G", 28, 1),
        (80, 5, "60G", 58, 1),
        (80, 6, "G", 95, 4),
        (80, 6, "GoX\x1b", 96, 4),
        (80, 6, "30G", 27, 2),
        (80, 6, "60G", 57, 2),
        (80, 10, "G", 91, 8),
        (80, 10, "GoX\x1b", 92, 8),
        (80, 10, "30G", 25, 4),
        (80, 10, "60G", 55, 4),
        (80, 24, "35G", 12, 22),
        (80, 24, "36G", 24, 11),
        (80, 24, "45G", 33, 11),
    ] {
        let mut editor = Editor::with_text(
            (0..100)
                .map(|n| format!("L{n:02}"))
                .collect::<Vec<_>>()
                .join("\n"),
        );
        editor.handle(Event::Resize { cols, rows });
        let mut renderer = Renderer::default();
        renderer.prepare_interactive(&mut editor);
        for c in keys.chars() {
            editor.handle(Event::Key(if c == '\x1b' {
                Key::Escape
            } else {
                Key::Char(c)
            }));
        }
        renderer.prepare_interactive(&mut editor);
        let mut frame = Frame::new(cols, rows);
        renderer.render(&editor, &mut frame);
        assert_eq!(
            editor.presentation_viewport(),
            (top, 0),
            "{cols}/{rows}/{keys:?}"
        );
        assert_eq!(
            frame.cursor().map(|(_, y)| y),
            Some(row),
            "{cols}/{rows}/{keys:?}"
        );
    }
}

#[test]
fn half_page_up_and_down_share_a_count_and_clamp_at_the_first_line() {
    let mut editor = Editor::with_text("  line\n".repeat(49) + "  last");
    editor.handle(Event::Resize { cols: 80, rows: 7 });
    let mut renderer = Renderer::default();
    renderer.prepare_interactive(&mut editor);
    editor.handle(Event::Key(Key::Char('G')));
    renderer.prepare_interactive(&mut editor);

    for (keys, cursor, top) in [
        ("\x15", (46, 2), 41),
        ("2\x15", (44, 2), 39),
        ("\x04", (46, 2), 41),
        ("999\x15", (40, 2), 35),
        ("gg\x15", (0, 2), 0),
        ("\x04", (6, 2), 6),
    ] {
        for key in keys.chars() {
            editor.handle(Event::Key(Key::Char(key)));
            renderer.prepare_interactive(&mut editor);
        }
        assert_eq!(editor.cursor(), cursor, "{keys:?}");
        assert_eq!(editor.presentation_viewport(), (top, 0), "{keys:?}");
    }
}

#[test]
fn removing_a_status_line_keeps_the_cursor_at_the_bottom_of_the_larger_viewport() {
    let mut editor = Editor::with_text("line\n".repeat(99) + "last");
    editor.handle(Event::Resize { cols: 80, rows: 6 });
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 6);
    renderer.prepare_interactive(&mut editor);
    editor.set_option("ls", OptionValue::Int(2)).unwrap();
    renderer.prepare_interactive(&mut editor);
    editor.handle(Event::Key(Key::Char('G')));
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(frame.cursor(), Some((0, 3)));
    assert_eq!(frame.cell(0, 4).unwrap().style, Style::StatusLine);

    editor.set_option("ls", OptionValue::Int(0)).unwrap();
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(frame.cursor(), Some((0, 4)));
    assert_eq!(editor.presentation_viewport(), (95, 0));
    assert_eq!(frame.cell(0, 4).unwrap().text, "l");
}

#[test]
fn quitting_a_full_message_page_uses_native_jump_geometry() {
    let mut editor = Editor::with_text(
        (0..53)
            .map(|row| format!("L{row:02}"))
            .collect::<Vec<_>>()
            .join("\n"),
    );
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    let mut renderer = Renderer::default();
    renderer.prepare_interactive(&mut editor);
    let mut frame = Frame::new(80, 24);
    renderer.render(&editor, &mut frame);
    editor.show_output(vec!["message".into(); 24]);
    editor.set_cursor(rv_core::Pos { line: 45, byte: 0 });
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert!(editor.history_output().unwrap().more());
    editor.handle(Event::Key(Key::Char('q')));
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(editor.presentation_viewport(), (30, 0));
    assert_eq!(frame.cursor(), Some((0, 15)));
}
