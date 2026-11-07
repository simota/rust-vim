use rv_engine::{Editor, Event, Key, SubstituteOptions};
use rv_view::{Frame, Renderer, Style};
#[test]
fn confirmation_renders_accepted_prefix_and_highlights_the_next_original_match() {
    let mut e = Editor::with_text("xx".into());
    e.substitute(
        0..1,
        Some("x"),
        Some("ZZ"),
        SubstituteOptions {
            global: true,
            confirm: true,
            ..Default::default()
        },
    )
    .unwrap();
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    renderer.render(&e, &mut frame);
    assert_eq!(frame.cell(0, 0).unwrap().style, Style::IncSearch);
    e.handle(Event::Key(Key::Char('y')));
    assert_eq!(e.buffer().text(), "xx");
    assert_eq!(e.presentation_buffer().text(), "ZZx");
    renderer.render(&e, &mut frame);
    assert_eq!(frame.cell(0, 0).unwrap().text, "Z");
    assert_eq!(frame.cell(1, 0).unwrap().text, "Z");
    assert_eq!(frame.cell(2, 0).unwrap().text, "x");
    assert_eq!(frame.cell(2, 0).unwrap().style, Style::IncSearch);
    e.handle(Event::Key(Key::Char('q')));
    assert_eq!(e.buffer().text(), "ZZx");
    renderer.render(&e, &mut frame);
    assert_eq!(frame.cell(2, 0).unwrap().style, Style::Normal);
}

#[test]
fn zero_width_confirmation_at_the_line_end_highlights_the_virtual_cell() {
    for (pattern, expected) in [("^", Style::Normal), ("$", Style::IncSearch)] {
        let mut e = Editor::with_text("ab".into());
        e.substitute(
            0..1,
            Some(pattern),
            Some("Z"),
            SubstituteOptions {
                confirm: true,
                ..Default::default()
            },
        )
        .unwrap();
        let mut frame = Frame::new(80, 24);
        rv_view::render(&e, &mut frame);
        assert_eq!(
            frame
                .cell(if pattern == "^" { 0 } else { 2 }, 0)
                .unwrap()
                .style,
            expected
        );
    }
}
#[test]
fn confirmation_scroll_clamps_the_entire_wrapped_cursor_line() {
    let buffer = rv_core::Buffer::new("a\nb\nc\nd\ne\nxxxxxxxxxxxxxxxxxxxx\ntail".into());
    let cursor = rv_core::Pos { line: 5, byte: 0 };
    let snapshot = buffer.snapshot();
    assert_eq!(
        rv_view::scroll_substitute_confirmation(&snapshot, cursor, (3, 0), (8, 6), true),
        (4, 0)
    );
    assert_eq!(
        rv_view::scroll_substitute_confirmation(&snapshot, cursor, (3, 0), (8, 6), false),
        (3, 0)
    );
    assert_eq!(
        rv_view::scroll_substitute_confirmation(&snapshot, cursor, (4, 0), (8, 6), false),
        (3, 0)
    );
}
