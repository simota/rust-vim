use rv_engine::{Editor, Event};
use rv_view::{Frame, render};

#[test]
fn ruler_reports_native_byte_and_display_columns_at_the_right_edge() {
    use rv_engine::{Key, OptionValue};

    let mut editor = Editor::with_text("界abc\nnext".into());
    editor.set_option("ru", OptionValue::Bool(true)).unwrap();
    editor.handle(Event::Key(Key::Char('l')));
    let mut frame = Frame::new(80, 24);
    render(&editor, &mut frame);
    let footer = (62..80)
        .map(|col| frame.cell(col, 23).unwrap().text.as_str())
        .collect::<String>();
    assert_eq!(footer, "1,4-3         All ");
    assert_eq!(frame.cursor(), Some((2, 0)));
}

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

fn rendered(text: &str, cols: u16, rows: u16, keys: &str) -> Frame {
    let mut editor = Editor::with_text(text.into());
    editor.handle(Event::Resize { cols, rows });
    for c in keys.chars() {
        editor.handle(Event::Key(rv_engine::Key::Char(c)));
    }
    let mut frame = Frame::new(cols, rows);
    render(&editor, &mut frame);
    frame
}

#[test]
fn wraps_ascii_and_wide_characters_and_maps_cursor() {
    let frame = rendered("abc日本z", 4, 5, "llll");
    assert_eq!(frame.cell(3, 0).unwrap().text, ">");
    assert_eq!(frame.cell(0, 1).unwrap().text, "日");
    assert_eq!(frame.cell(2, 1).unwrap().text, "本");
    assert_eq!(frame.cell(0, 2).unwrap().text, "z");
    assert_eq!(frame.cursor(), Some((2, 1)));
    assert_eq!(frame.cell(0, 3).unwrap().text, "~");
}

#[test]
fn tab_expands_to_tabstop_across_screen_rows() {
    let frame = rendered("a\tb", 4, 5, "ll");
    assert_eq!(frame.cell(0, 0).unwrap().text, "a");
    assert_eq!(frame.cell(0, 1).unwrap().text, " ");
    assert_eq!(frame.cell(0, 2).unwrap().text, "b");
    assert_eq!(frame.cursor(), Some((0, 2)));
}

#[test]
fn control_characters_are_visible_printable_cells() {
    let frame = rendered("\u{1b}\r\u{7f}", 8, 3, "");
    assert_eq!(frame.cell(0, 0).unwrap().text, "^[");
    assert_eq!(frame.cell(2, 0).unwrap().text, "^M");
    assert_eq!(frame.cell(4, 0).unwrap().text, "^?");
    for row in 0..2 {
        for col in 0..8 {
            assert!(
                !frame
                    .cell(col, row)
                    .unwrap()
                    .text
                    .chars()
                    .any(char::is_control)
            );
        }
    }
}

#[test]
fn single_column_wide_char_does_not_loop_and_keeps_command_row() {
    let frame = rendered("日本", 1, 3, "");
    assert_eq!(frame.cell(0, 0).unwrap().text, ">");
    assert_eq!(frame.cell(0, 1).unwrap().text, ">");
    assert_eq!(frame.cell(0, 2).unwrap().text, " ");
}

#[test]
fn insert_at_exact_right_edge_has_a_cursor_on_next_row() {
    let frame = rendered("", 4, 4, "iabcd");
    assert_eq!(frame.cursor(), Some((0, 1)));
    assert_eq!(frame.cell(0, 2).unwrap().text, "~");
}

#[test]
fn viewport_follows_file_jumps_and_returns_to_start() {
    let mut editor = Editor::with_text("a\nb\nc\nd\ne".into());
    editor.handle(Event::Resize { cols: 4, rows: 3 });
    editor.handle(Event::Key(rv_engine::Key::Char('G')));
    rv_view::ensure_cursor_visible(&mut editor);
    let mut frame = Frame::new(4, 3);
    render(&editor, &mut frame);
    assert_eq!(frame.cell(0, 0).unwrap().text, "e");
    assert_eq!(frame.cursor(), Some((0, 0)));
    assert_eq!(
        editor.window(editor.active_window_id()).unwrap().topline(),
        4
    );
    for c in "gg".chars() {
        editor.handle(Event::Key(rv_engine::Key::Char(c)));
    }
    rv_view::ensure_cursor_visible(&mut editor);
    render(&editor, &mut frame);
    assert_eq!(frame.cell(0, 0).unwrap().text, "a");
    assert_eq!(frame.cursor(), Some((0, 0)));
}

#[test]
fn viewport_scrolls_within_long_wrapped_line_and_after_resize() {
    let mut editor = Editor::with_text("abcdefghijklmnop".into());
    editor.handle(Event::Resize { cols: 4, rows: 3 });
    editor.handle(Event::Key(rv_engine::Key::Char('$')));
    rv_view::ensure_cursor_visible(&mut editor);
    let mut frame = Frame::new(4, 3);
    render(&editor, &mut frame);
    assert_eq!(frame.cell(0, 0).unwrap().text, "i");
    assert_eq!(frame.cursor(), Some((3, 1)));
    editor.handle(Event::Resize { cols: 2, rows: 3 });
    rv_view::ensure_cursor_visible(&mut editor);
    render(&editor, &mut frame);
    assert_eq!(frame.cursor(), Some((1, 1)));
    editor.handle(Event::Key(rv_engine::Key::Char('0')));
    rv_view::ensure_cursor_visible(&mut editor);
    render(&editor, &mut frame);
    assert_eq!(frame.cell(0, 0).unwrap().text, "a");
    assert_eq!(frame.cursor(), Some((0, 0)));
}

#[test]
fn viewport_handles_more_than_u16_wrapped_rows() {
    let mut editor = Editor::with_text("x".repeat(70_000));
    editor.handle(Event::Resize { cols: 1, rows: 3 });
    editor.handle(Event::Key(rv_engine::Key::Char('$')));
    rv_view::ensure_cursor_visible(&mut editor);
    let mut frame = Frame::new(1, 3);
    render(&editor, &mut frame);
    assert_eq!(frame.cursor(), Some((0, 1)));
    assert_eq!(frame.cell(0, 0).unwrap().text, "x");
    assert!(
        editor
            .window(editor.active_window_id())
            .unwrap()
            .top_screen_row()
            > 65_535
    );
}

#[test]
fn viewport_counts_wide_markers_tabs_and_empty_rows_consistently() {
    let mut editor = Editor::with_text("abc日本z\n\tend\n\nlast".into());
    editor.handle(Event::Resize { cols: 4, rows: 3 });
    let mut frame = Frame::new(4, 3);
    for c in "$jjjgg".chars() {
        editor.handle(Event::Key(rv_engine::Key::Char(c)));
        rv_view::ensure_cursor_visible(&mut editor);
        render(&editor, &mut frame);
        let (_, row) = frame.cursor().expect("cursor remains visible");
        assert!(row < 2);
    }
}

#[test]
fn renders_a_grapheme_crossing_multiple_rope_chunks_with_tab_and_wide_text() {
    let cluster = format!("a{}", "\u{301}".repeat(1200));
    let mut editor = Editor::with_text(format!("{cluster}\t終"));
    assert!(editor.buffer().line_content(0).unwrap().chunks().count() > 2);
    editor.handle(Event::Resize { cols: 16, rows: 4 });
    for _ in 0..2 {
        editor.handle(Event::Key(rv_engine::Key::Char('l')));
    }
    let mut frame = Frame::new(16, 4);
    rv_view::ensure_cursor_visible(&mut editor);
    render(&editor, &mut frame);
    assert_eq!(frame.cell(0, 0).unwrap().text, cluster);
    assert_eq!(frame.cell(0, 0).unwrap().width, 1);
    assert_eq!(frame.cell(8, 0).unwrap().text, "終");
    assert_eq!(frame.cell(8, 0).unwrap().width, 2);
    assert_eq!(frame.cursor(), Some((8, 0)));
}

#[test]
fn macro_recording_status_keeps_the_buffer_cursor_and_yields_to_commands() {
    use rv_engine::Key;
    let mut editor = Editor::with_text("abc".into());
    editor.handle(Event::Resize { cols: 30, rows: 4 });
    for c in "qa".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    let mut frame = Frame::new(30, 4);
    render(&editor, &mut frame);
    let status = (0..30)
        .map(|col| frame.cell(col, 3).unwrap().text.as_str())
        .collect::<String>();
    assert_eq!(status.trim_end(), "recording @a");
    assert_eq!(frame.cursor(), Some((0, 0)));
    for c in ":x".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    render(&editor, &mut frame);
    assert_eq!(frame.cell(0, 3).unwrap().text, ":");
    assert_eq!(frame.cursor(), Some((2, 3)));
    editor.handle(Event::Key(Key::Escape));
    editor.handle(Event::Key(Key::Char('q')));
    render(&editor, &mut frame);
    assert!((0..30).all(|col| frame.cell(col, 3).unwrap().text == " "));
    assert_eq!(frame.cursor(), Some((0, 0)));
}

#[test]
fn disabling_showmode_hides_mode_labels_but_keeps_recording_and_the_cursor() {
    use rv_engine::{Key, OptionValue};

    let mut editor = Editor::with_text("abc\nnext".into());
    editor.handle(Event::Resize { cols: 40, rows: 4 });
    assert_eq!(editor.option("showmode"), Some(&OptionValue::Bool(true)));
    editor.set_option("smd", OptionValue::Bool(false)).unwrap();
    let mut frame = Frame::new(40, 4);
    for (keys, status) in [("i", ""), ("v", ""), ("V", ""), ("qai", "recording @a")] {
        for key in keys.chars() {
            editor.handle(Event::Key(Key::Char(key)));
        }
        render(&editor, &mut frame);
        let footer = (0..40)
            .map(|col| frame.cell(col, 3).unwrap().text.as_str())
            .collect::<String>();
        assert_eq!(footer.trim_end(), status);
        assert_eq!(frame.cursor(), Some((0, 0)));
        editor.handle(Event::Key(Key::Escape));
    }
}

#[test]
fn search_prompts_show_the_direction_and_disappear_on_cancel() {
    use rv_engine::Key;
    for prompt in ['/', '?'] {
        let mut editor = Editor::with_text("日本".into());
        editor.handle(Event::Resize { cols: 8, rows: 3 });
        editor.handle(Event::Key(Key::Char(prompt)));
        editor.handle(Event::Key(Key::Char('日')));
        let mut frame = Frame::new(8, 3);
        render(&editor, &mut frame);
        assert_eq!(frame.cell(0, 2).unwrap().text, prompt.to_string());
        assert_eq!(frame.cell(1, 2).unwrap().text, "日");
        assert_eq!(frame.cursor(), Some((3, 2)));
        editor.handle(Event::Key(Key::Escape));
        render(&editor, &mut frame);
        assert_eq!(frame.cell(0, 2).unwrap().text, " ");
        assert_eq!(frame.cursor(), Some((0, 0)));
    }
}

#[test]
fn incomplete_bottom_line_uses_at_markers_but_top_line_still_shows_text() {
    let mut editor = Editor::with_text(
        "abcdef\nxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\n".into(),
    );
    editor.handle(Event::Resize { cols: 20, rows: 4 });
    let mut frame = Frame::new(20, 4);
    render(&editor, &mut frame);
    for row in 1..3 {
        assert_eq!(frame.cell(0, row).unwrap().text, "@");
        assert_eq!(frame.cell(1, row).unwrap().text, " ");
    }
    editor.set_viewport(1, 0);
    render(&editor, &mut frame);
    assert_eq!(frame.cell(0, 0).unwrap().text, "x");
    assert_eq!(frame.cell(0, 2).unwrap().text, "x");
}

#[test]
fn c1_in_a_termcode_label_keeps_native_message_columns_and_text_cursor() {
    let mut editor = Editor::default();
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    editor.report_text_cursor_message("     <\u{81}>        ABC".into());
    let mut frame = Frame::new(80, 24);
    render(&editor, &mut frame);
    let row: String = (0..80)
        .map(|col| frame.cell(col, 23).unwrap().text.as_str())
        .collect();
    assert_eq!(row.trim_end(), "     <  >        ABC");
    assert_eq!(frame.cursor(), Some((0, 0)));
}
