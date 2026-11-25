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

#[test]
fn wrapped_rendering_survives_incremental_wide_character_deletion() {
    use rv_engine::{Editor, Event, Key};
    let mut editor = Editor::with_text("abc日本z".into());
    editor.handle(Event::Resize { cols: 4, rows: 5 });
    let mut first = Frame::new(4, 5);
    rv_view::render(&editor, &mut first);
    let mut initial_bytes = Vec::new();
    draw(&mut initial_bytes, None, &first).unwrap();
    let mut parser = vt100::Parser::new(5, 4, 0);
    parser.process(&initial_bytes);
    assert_eq!(parser.screen().contents(), "abc>\n日本\nz   \n~   \n    ");
    for key in "$hx".chars() {
        editor.handle(Event::Key(Key::Char(key)));
    }
    let mut next = Frame::new(4, 5);
    rv_view::render(&editor, &mut next);
    let mut incremental = Vec::new();
    draw(&mut incremental, Some(&first), &next).unwrap();
    parser.process(&incremental);
    let mut full_bytes = Vec::new();
    draw(&mut full_bytes, None, &next).unwrap();
    let mut full = vt100::Parser::new(5, 4, 0);
    full.process(&full_bytes);
    assert_eq!(parser.screen().contents(), full.screen().contents());
    assert_eq!(
        parser.screen().cursor_position(),
        full.screen().cursor_position()
    );
}

#[test]
fn visual_inverse_does_not_leak_into_normal_cells_or_end_markers() {
    use rv_view::Style;
    let mut frame = Frame::new(3, 2);
    let mut selected = Cell::new("x", 1);
    selected.style = Style::Visual;
    let mut tilde = Cell::new("~", 1);
    tilde.style = Style::EndOfBuffer;
    frame.set_cell(0, 0, selected);
    frame.set_cell(1, 0, tilde);
    frame.set_cell(2, 0, Cell::new(".", 1));
    let mut bytes = Vec::new();
    draw(&mut bytes, None, &frame).unwrap();
    let mut parser = vt100::Parser::new(2, 3, 0);
    parser.process(&bytes);
    assert!(parser.screen().cell(0, 0).unwrap().inverse());
    for col in [1, 2] {
        assert!(!parser.screen().cell(0, col).unwrap().inverse());
    }
    let mut next = frame.clone();
    next.set_cell(0, 0, Cell::new("x", 1));
    bytes.clear();
    draw(&mut bytes, Some(&frame), &next).unwrap();
    parser.process(&bytes);
    assert!(!parser.screen().cell(0, 0).unwrap().inverse());
}

#[test]
fn search_background_is_reset_for_visual_normal_and_incremental_removal() {
    // 色を無効にした実行環境でも、ここでは色付き端末の出力を検査する。
    crossterm::style::force_color_output(true);
    use rv_view::Style;
    let mut first = Frame::new(4, 2);
    for (col, style) in [Style::Search, Style::Visual, Style::Normal, Style::Search]
        .into_iter()
        .enumerate()
    {
        let mut cell = Cell::new("x", 1);
        cell.style = style;
        first.set_cell(col as u16, 0, cell);
    }
    let mut parser = vt100::Parser::new(2, 4, 0);
    let mut bytes = Vec::new();
    draw(&mut bytes, None, &first).unwrap();
    parser.process(&bytes);
    assert_eq!(
        parser.screen().cell(0, 0).unwrap().bgcolor(),
        vt100::Color::Idx(11)
    );
    assert!(!parser.screen().cell(0, 0).unwrap().inverse());
    assert!(parser.screen().cell(0, 1).unwrap().inverse());
    for col in [1, 2] {
        assert_eq!(
            parser.screen().cell(0, col).unwrap().bgcolor(),
            vt100::Color::Default
        );
    }
    let mut next = first.clone();
    next.set_cell(0, 0, Cell::new("x", 1));
    bytes.clear();
    draw(&mut bytes, Some(&first), &next).unwrap();
    parser.process(&bytes);
    assert_eq!(
        parser.screen().cell(0, 0).unwrap().bgcolor(),
        vt100::Color::Default
    );
    assert_eq!(
        parser.screen().cell(0, 3).unwrap().bgcolor(),
        vt100::Color::Idx(11)
    );
}

#[test]
fn current_search_color_is_distinct_and_does_not_leak_after_incremental_removal() {
    use rv_view::Style;
    crossterm::style::force_color_output(true);
    let mut first = Frame::new(3, 2);
    let mut current = Cell::new("x", 1);
    current.style = Style::IncSearch;
    first.set_cell(0, 0, current);
    let mut parser = vt100::Parser::new(2, 3, 0);
    let mut bytes = Vec::new();
    draw(&mut bytes, None, &first).unwrap();
    parser.process(&bytes);
    assert_eq!(
        parser.screen().cell(0, 0).unwrap().bgcolor(),
        vt100::Color::Idx(9)
    );
    assert_eq!(
        parser.screen().cell(0, 0).unwrap().fgcolor(),
        vt100::Color::Idx(15)
    );
    assert_eq!(
        parser.screen().cell(0, 1).unwrap().bgcolor(),
        vt100::Color::Default
    );
    let mut next = first.clone();
    next.set_cell(0, 0, Cell::new("x", 1));
    bytes.clear();
    draw(&mut bytes, Some(&first), &next).unwrap();
    parser.process(&bytes);
    assert_eq!(
        parser.screen().cell(0, 0).unwrap().bgcolor(),
        vt100::Color::Default
    );
}

#[test]
fn visual_cursor_uses_the_base_style_and_movement_repaints_both_old_and_new_cells() {
    use rv_view::Style;
    crossterm::style::force_color_output(true);
    let mut first = Frame::new(3, 2);
    for col in 0..2 {
        let mut cell = Cell::new("x", 1);
        cell.style = Style::Visual;
        first.set_cell(col, 0, cell);
    }
    first.set_cursor(Some((0, 0)));
    first.set_cursor_base_style(Style::Search);
    assert_eq!(first.cell(0, 0).unwrap().style, Style::Visual);
    let mut bytes = Vec::new();
    draw(&mut bytes, None, &first).unwrap();
    let mut parser = vt100::Parser::new(2, 3, 0);
    parser.process(&bytes);
    assert!(!parser.screen().cell(0, 0).unwrap().inverse());
    assert_eq!(
        parser.screen().cell(0, 0).unwrap().bgcolor(),
        vt100::Color::Idx(11)
    );
    assert!(parser.screen().cell(0, 1).unwrap().inverse());
    let mut next = first.clone();
    next.set_cursor(Some((1, 0)));
    bytes.clear();
    draw(&mut bytes, Some(&first), &next).unwrap();
    parser.process(&bytes);
    assert!(parser.screen().cell(0, 0).unwrap().inverse());
    assert!(!parser.screen().cell(0, 1).unwrap().inverse());
    assert_eq!(
        parser.screen().cell(0, 1).unwrap().bgcolor(),
        vt100::Color::Idx(11)
    );
}

#[test]
fn cursorline_underlining_clears_on_normal_cells_and_after_focus_moves() {
    use rv_view::Style;
    let mut first = Frame::new(2, 2);
    let mut selected = Cell::new("a", 1);
    selected.style = Style::CursorLine;
    first.set_cell(0, 0, selected);
    first.set_cell(1, 0, Cell::new("b", 1));
    let mut parser = vt100::Parser::new(2, 2, 0);
    let mut bytes = Vec::new();
    draw(&mut bytes, None, &first).unwrap();
    parser.process(&bytes);
    assert!(parser.screen().cell(0, 0).unwrap().underline());
    assert!(!parser.screen().cell(0, 1).unwrap().underline());

    let mut next = first.clone();
    next.set_cell(0, 0, Cell::new("a", 1));
    bytes.clear();
    draw(&mut bytes, Some(&first), &next).unwrap();
    parser.process(&bytes);
    assert!(!parser.screen().cell(0, 0).unwrap().underline());
}

#[test]
fn an_enabled_synchronized_update_brackets_each_frame_and_flushes_after_end() {
    const BEGIN: &[u8] = b"\x1b[?2026h";
    const END: &[u8] = b"\x1b[?2026l";

    #[derive(Default)]
    struct Output {
        bytes: Vec<u8>,
        flushes: Vec<usize>,
        fail: bool,
    }
    impl std::io::Write for Output {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if bytes == b"X" && std::mem::take(&mut self.fail) {
                return Err(std::io::Error::other("cell write failed"));
            }
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            self.flushes.push(self.bytes.len());
            Ok(())
        }
    }

    let mut frame = Frame::new(4, 2);
    frame.set_cell(0, 0, Cell::new("X", 1));
    let terminal = rv_tui::TerminalOutput {
        synchronized_output: true,
        ..Default::default()
    };
    for (previous, fail) in [(None, false), (Some(Frame::new(4, 2)), false), (None, true)] {
        let mut output = Output {
            fail,
            ..Output::default()
        };
        let result =
            rv_tui::draw_with_terminal_output(&mut output, previous.as_ref(), &frame, terminal);
        assert_eq!(result.is_err(), fail);
        assert!(output.bytes.starts_with(BEGIN));
        assert!(output.bytes.ends_with(END));
        assert_eq!(
            output
                .bytes
                .windows(BEGIN.len())
                .filter(|part| *part == BEGIN)
                .count(),
            1
        );
        assert_eq!(
            output
                .bytes
                .windows(END.len())
                .filter(|part| *part == END)
                .count(),
            1
        );
        assert_eq!(output.flushes, [output.bytes.len()]);
    }
    let mut plain = Vec::new();
    draw(&mut plain, None, &frame).unwrap();
    assert!(!plain.windows(BEGIN.len()).any(|part| part == BEGIN));
}

#[test]
fn editing_a_selected_wide_character_preserves_all_terminal_cells_and_attributes() {
    use rv_engine::{Editor, Effect, Event, Key, OptionValue};

    crossterm::style::force_color_output(true);
    let mut editor = Editor::with_text("ab日x\nsecond".into());
    editor
        .set_option("cursorline", OptionValue::Bool(true))
        .unwrap();
    editor
        .set_option("hlsearch", OptionValue::Bool(true))
        .unwrap();
    editor.set_search_pattern("日".into());
    for effect in editor.handle(Event::Resize { cols: 12, rows: 5 }) {
        if let Effect::SearchHighlights(request) = effect {
            editor.handle(Event::SearchHighlighted {
                request: request.id,
                result: request.run(|| false).map(Option::unwrap),
            });
        }
    }
    for character in "llv".chars() {
        editor.handle(Event::Key(Key::Char(character)));
    }
    let mut before = Frame::new(0, 0);
    rv_view::render(&editor, &mut before);
    let mut output = Vec::new();
    draw(&mut output, None, &before).unwrap();
    let mut incremental = vt100::Parser::new(5, 12, 0);
    incremental.process(&output);
    assert!(incremental.screen().cell(0, 2).unwrap().is_wide());
    assert!(
        incremental
            .screen()
            .cell(0, 3)
            .unwrap()
            .is_wide_continuation()
    );

    for character in "cZ".chars() {
        editor.handle(Event::Key(Key::Char(character)));
    }
    editor.handle(Event::Key(Key::Escape));
    editor.handle(Event::Key(Key::Char('j')));
    let mut after = Frame::new(0, 0);
    rv_view::render(&editor, &mut after);
    output.clear();
    draw(&mut output, Some(&before), &after).unwrap();
    incremental.process(&output);
    output.clear();
    draw(&mut output, None, &after).unwrap();
    let mut full = vt100::Parser::new(5, 12, 0);
    full.process(&output);

    let actual = incremental.screen();
    let expected = full.screen();
    assert!(actual.contents().starts_with("abZx"));
    assert_eq!(actual.cursor_position(), expected.cursor_position());
    assert_eq!(actual.hide_cursor(), expected.hide_cursor());
    for row in 0..5 {
        for col in 0..12 {
            assert_eq!(
                actual.cell(row, col),
                expected.cell(row, col),
                "{row},{col}"
            );
        }
    }
}
