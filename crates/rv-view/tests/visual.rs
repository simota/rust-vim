use rv_engine::{Editor, Event, Key};
use rv_view::{Frame, Renderer, Style};
fn render(text: &str, keys: &str, cols: u16) -> Frame {
    let mut e = Editor::with_text(text.into());
    e.handle(Event::Resize { cols, rows: 6 });
    for c in keys.chars() {
        e.handle(Event::Key(if c == '\x1b' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
    let mut r = Renderer::default();
    let mut f = Frame::new(cols, 6);
    r.prepare(&mut e);
    r.render(&e, &mut f);
    f
}
#[test]
fn a_character_selection_styles_all_cells_of_wide_characters_and_tabs() {
    let f = render("日\tx", "vl", 12);
    for col in 0..8 {
        assert_eq!(f.cell(col, 0).unwrap().style, Style::Visual);
    }
    assert_eq!(f.cell(8, 0).unwrap().style, Style::Normal);
    // Fixed Vim 8.2.3995: forward Visual selection places the cursor at the tab end.
    assert_eq!(f.cursor(), Some((7, 0)));
}
#[test]
fn line_selection_styles_wrapped_lines_and_the_remaining_cells() {
    let f = render("abcdef\nx\nlast", "Vj", 4);
    for row in 0..3 {
        for col in 0..4 {
            assert_eq!(f.cell(col, row).unwrap().style, Style::Visual);
        }
    }
    assert_eq!(f.cell(0, 3).unwrap().style, Style::Normal);
}
#[test]
fn escape_clears_selection_styles_and_status() {
    let f = render("abcdef", "vl\x1b", 12);
    for row in 0..6 {
        for col in 0..12 {
            assert_ne!(f.cell(col, row).unwrap().style, Style::Visual);
        }
    }
}
#[test]
fn character_selection_includes_one_cell_for_a_selected_newline() {
    let f = render("abc\ndef", "v$", 12);
    for col in 0..4 {
        assert_eq!(f.cell(col, 0).unwrap().style, Style::Visual);
    }
    assert_eq!(f.cell(4, 0).unwrap().style, Style::Normal);
}

#[test]
fn a_selected_eol_beyond_the_frame_does_not_loop_while_filling() {
    let mut e = Editor::with_text("abcd".into());
    e.handle(Event::Resize { cols: 4, rows: 2 });
    for c in "V$".chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
    let mut f = Frame::new(4, 2);
    rv_view::render(&e, &mut f);
    assert_eq!(f.dimensions(), (4, 2));
}

#[test]
fn selecting_a_combining_character_highlights_the_intersected_grapheme() {
    let f = render("\"\u{301}a\" z", "vi\"", 12);
    assert_eq!(f.cell(0, 0).unwrap().text, "\"\u{301}");
    assert_eq!(f.cell(0, 0).unwrap().style, Style::Visual);
    assert_eq!(f.cell(1, 0).unwrap().style, Style::Visual);
    assert_eq!(f.cell(2, 0).unwrap().style, Style::Normal);
}

#[test]
fn backward_visual_selection_and_insert_use_the_start_of_a_tab() {
    assert_eq!(render("日\tx", "$vh", 12).cursor(), Some((2, 0)));
    assert_eq!(render("日\tx", "li", 12).cursor(), Some((2, 0)));
}
