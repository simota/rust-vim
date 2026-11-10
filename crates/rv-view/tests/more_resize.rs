use rv_engine::{Editor, Event, Key};
use rv_view::{Frame, Renderer};
fn draw(e: &Editor, r: &mut Renderer) -> Frame {
    let mut frame = Frame::new(0, 0);
    r.render(e, &mut frame);
    frame
}
fn row(f: &Frame, y: u16) -> String {
    (0..f.dimensions().0)
        .map(|x| f.cell(x, y).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .to_owned()
}
#[test]
fn resized_more_keeps_the_cropped_body_and_scrolls_it_when_a_line_is_requested() {
    let mut e = Editor::default();
    e.show_output((0..60).map(|n| format!("L{n:02}")).collect());
    let mut r = Renderer::default();
    draw(&e, &mut r);
    e.handle(Event::Resize { cols: 80, rows: 12 });
    let f = draw(&e, &mut r);
    assert_eq!(row(&f, 0), "L00");
    assert_eq!(row(&f, 10), "L10");
    assert_eq!(
        row(&f, 11),
        "L11        SPACE/d/j: screen/page/line down, b/u/k: up, q: quit"
    );
    assert_eq!(f.cursor(), Some((64, 11)));
    e.handle(Event::Key(Key::Char('j')));
    let f = draw(&e, &mut r);
    assert_eq!(row(&f, 0), "L01");
    assert_eq!(row(&f, 9), "L10");
    assert_eq!(row(&f, 10), "L23");
    assert_eq!(row(&f, 11), "-- More --");
}

#[test]
fn later_resizes_keep_the_hardware_cursor_when_the_prompt_has_not_changed() {
    let mut e = Editor::default();
    e.show_output((0..60).map(|n| format!("L{n:02}")).collect());
    let mut r = Renderer::default();
    draw(&e, &mut r);
    e.handle(Event::Resize { cols: 80, rows: 12 });
    draw(&e, &mut r);
    e.handle(Event::Resize { cols: 80, rows: 30 });
    assert_eq!(draw(&e, &mut r).cursor(), Some((64, 11)));
}
#[test]
fn widening_the_more_help_draws_the_suffix_that_was_previously_clipped() {
    let mut e = Editor::default();
    e.show_output((0..60).map(|n| format!("L{n:02}")).collect());
    let mut r = Renderer::default();
    draw(&e, &mut r);
    e.handle(Event::Resize { cols: 40, rows: 24 });
    draw(&e, &mut r);
    e.handle(Event::Resize {
        cols: 120,
        rows: 24,
    });
    let f = draw(&e, &mut r);
    assert!(row(&f, 23).ends_with("q: quit"));
}

#[test]
fn a_line_taller_than_the_window_starts_at_the_top_after_more_is_cancelled() {
    let mut e = Editor::with_text(format!("abcdef\n{}", "x".repeat(4000)));
    let mut r = Renderer::default();
    draw(&e, &mut r);
    e.set_cursor(rv_core::Pos { line: 1, byte: 0 });
    e.show_output(vec!["output".into(); 60]);
    draw(&e, &mut r);
    e.handle(Event::Resize {
        cols: 120,
        rows: 24,
    });
    draw(&e, &mut r);
    e.handle(Event::Key(Key::Char('q')));
    r.prepare_interactive(&mut e);
    assert_eq!(e.presentation_viewport(), (1, 0));
}
#[test]
fn hit_enter_restoration_keeps_the_last_wrapped_line_above_the_footer() {
    let text = (0..60)
        .map(|n| format!("L{n:02}{}", "a".repeat(97)))
        .collect::<Vec<_>>()
        .join("\n");
    let mut e = Editor::with_text(text);
    let mut r = Renderer::default();
    draw(&e, &mut r);
    e.set_cursor(rv_core::Pos { line: 59, byte: 0 });
    e.show_output(vec!["output".into(); 60]);
    draw(&e, &mut r);
    e.handle(Event::Resize { cols: 40, rows: 12 });
    draw(&e, &mut r);
    e.handle(Event::Key(Key::Char('G')));
    draw(&e, &mut r);
    e.handle(Event::Key(Key::Enter));
    r.prepare_interactive(&mut e);
    assert_eq!(e.presentation_viewport(), (57, 0));
}
#[test]
fn normal_motion_also_places_a_line_taller_than_the_window_at_the_top() {
    let mut e = Editor::with_text(format!("abcdef\n{}", "x".repeat(4000)));
    let mut r = Renderer::default();
    draw(&e, &mut r);
    e.handle(Event::Key(Key::Char('j')));
    r.prepare_interactive(&mut e);
    assert_eq!(e.presentation_viewport(), (1, 0));
}

#[test]
fn more_resize_preserves_the_cursor_fraction_before_later_global_motion() {
    let text = (0..63)
        .map(|n| format!("L{n:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut e = Editor::with_text(text);
    let mut r = Renderer::default();
    r.prepare_interactive(&mut e);
    draw(&e, &mut r);
    e.set_cursor(rv_core::Pos { line: 45, byte: 0 });
    e.show_output(vec!["output".into(); 60]);
    r.prepare_interactive(&mut e);
    draw(&e, &mut r);
    e.handle(Event::Resize { cols: 80, rows: 12 });
    r.prepare_interactive(&mut e);
    draw(&e, &mut r);
    let window = e.window(e.active_window_id()).unwrap();
    assert_eq!((window.topline(), window.top_screen_row()), (40, 0));
    e.set_cursor(rv_core::Pos { line: 47, byte: 0 });
    e.handle(Event::Key(Key::Char('q')));
    r.prepare_interactive(&mut e);
    assert_eq!(e.presentation_viewport(), (40, 0));
    assert_eq!(draw(&e, &mut r).cursor(), Some((0, 7)));
}

#[test]
fn unresized_more_advances_to_hit_enter_instead_of_retaining_the_more_frame() {
    let mut e = Editor::default();
    e.show_output((0..40).map(|n| format!("L{n:02}")).collect());
    let mut r = Renderer::default();
    draw(&e, &mut r);
    e.handle(Event::Key(Key::Char(' ')));
    let f = draw(&e, &mut r);
    assert_eq!(row(&f, 0), "L17");
    assert_eq!(row(&f, 23), "Press ENTER or type command to continue");
    assert_eq!(f.cursor(), Some((39, 23)));
}

#[test]
fn same_size_more_resize_keeps_the_right_margin_cursor_after_unchanged_help() {
    let mut e = Editor::default();
    e.show_output((0..60).map(|n| format!("L{n:02}")).collect());
    let mut r = Renderer::default();
    draw(&e, &mut r);
    e.handle(Event::Resize { cols: 40, rows: 24 });
    let f = draw(&e, &mut r);
    assert_eq!(f.cursor(), Some((39, 23)));
    assert!(f.cursor_pending_wrap());
    e.handle(Event::Resize { cols: 40, rows: 24 });
    let f = draw(&e, &mut r);
    assert_eq!(f.cursor(), Some((39, 23)));
    assert!(f.cursor_pending_wrap());
}

#[test]
fn resizing_the_height_clears_the_clipped_right_margin_cursor_state() {
    for rows in [12, 30] {
        let mut e = Editor::default();
        e.show_output(vec!["line".into(); 60]);
        let mut r = Renderer::default();
        draw(&e, &mut r);
        e.handle(Event::Resize { cols: 40, rows: 24 });
        assert!(draw(&e, &mut r).cursor_pending_wrap());
        e.handle(Event::Resize { cols: 40, rows });
        let f = draw(&e, &mut r);
        assert!(!f.cursor_pending_wrap());
        assert_eq!(f.cursor(), Some((39, 23.min(rows - 1))));
    }
}
