use rv_engine::{Editor, Effect, Event, Key};
use rv_view::Frame;
fn editor() -> Editor {
    let mut editor = Editor::with_text("abcdef\nnext\nthird\nfourth\nfifth".into());
    editor.set_time(1000);
    editor
}
fn input(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        let mut effects = editor.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
        while effects.contains(&Effect::ContinueInput) {
            effects = editor.handle(Event::ContinueInput);
        }
    }
}
fn show(editor: &mut Editor) {
    let effects = editor.execute_undolist("");
    if let Some(Effect::FormatHistoryTimes {
        request,
        timestamps,
        ..
    }) = effects.first()
    {
        editor.handle(Event::HistoryTimesFormatted {
            request: *request,
            result: Ok(vec!["0 seconds ago".into(); timestamps.len()]),
        });
    }
}
fn frame(editor: &Editor) -> Frame {
    let mut frame = Frame::new(80, 24);
    rv_view::render(editor, &mut frame);
    frame
}
fn row(frame: &Frame, row: u16) -> String {
    (0..80)
        .map(|col| frame.cell(col, row).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .to_owned()
}
#[test]
fn wrapped_message_keeps_highlights_on_each_part_of_an_escape() {
    use rv_engine::{MessageHighlight, MessageLine, MessageStyle};
    use rv_view::Style;

    let mut editor = editor();
    editor.handle(Event::Resize { cols: 12, rows: 8 });
    let value = String::from("12345678901^[plain");
    editor.show_message_lines_output(vec![
        MessageLine::title("--- Terminal codes ---"),
        MessageLine::from(value).with_highlights(vec![MessageHighlight {
            display: 11..13,
            style: MessageStyle::SpecialKey,
        }]),
    ]);
    for cols in [12, 24] {
        editor.handle(Event::Resize { cols, rows: 8 });
        let mut frame = Frame::new(cols, 8);
        rv_view::render(&editor, &mut frame);
        let mut title = String::new();
        let mut escape = String::new();
        for y in 0..8 {
            for x in 0..cols {
                let cell = frame.cell(x, y).unwrap();
                match cell.style {
                    Style::MessageTitle => title.push_str(&cell.text),
                    Style::SpecialKey => escape.push_str(&cell.text),
                    _ => {}
                }
            }
        }
        assert_eq!(title, "--- Terminal codes ---");
        assert_eq!(escape, "^[");
    }
}

#[test]
fn paging_after_resize_paints_highlights_on_newly_wrapped_rows() {
    use rv_engine::{MessageHighlight, MessageLine, MessageStyle};
    use rv_view::{Renderer, Style};

    let mut editor = editor();
    editor.handle(Event::Resize { cols: 24, rows: 4 });
    editor.show_message_lines_output(
        ["one", "two", "three"]
            .into_iter()
            .map(|text| MessageLine::from(text.to_owned()))
            .chain([
                MessageLine::from("12345678901^[plain".to_owned()).with_highlights(vec![
                    MessageHighlight {
                        display: 11..13,
                        style: MessageStyle::SpecialKey,
                    },
                ]),
                MessageLine::from("last".to_owned()),
            ])
            .collect(),
    );
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(24, 4);
    renderer.render(&editor, &mut frame);
    editor.handle(Event::Resize { cols: 12, rows: 4 });
    renderer.render(&editor, &mut frame);
    for (column, expected) in [(11, "^"), (0, "[")] {
        input(&mut editor, "j");
        renderer.render(&editor, &mut frame);
        let cell = frame.cell(column, 2).unwrap();
        assert_eq!(cell.text, expected);
        assert_eq!(cell.style, Style::SpecialKey);
    }
}

#[test]
fn rewinding_after_resize_paints_wrapped_scrollback_under_the_next_line() {
    use rv_engine::{MessageHighlight, MessageLine, MessageStyle};
    use rv_view::{Renderer, Style};

    let mut editor = editor();
    editor.handle(Event::Resize { cols: 24, rows: 4 });
    editor.show_message_lines_output(
        std::iter::once(
            MessageLine::from("12345678901界^ta\u{301}il".to_owned()).with_highlights(vec![
                MessageHighlight {
                    display: 14..15,
                    style: MessageStyle::SpecialKey,
                },
            ]),
        )
        .chain(["X", "Y", "four", "five", "six"].map(|text| MessageLine::from(text.to_owned())))
        .collect(),
    );
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(24, 4);
    renderer.render(&editor, &mut frame);
    input(&mut editor, "j");
    renderer.render(&editor, &mut frame);
    editor.handle(Event::Resize { cols: 12, rows: 4 });
    renderer.render(&editor, &mut frame);
    input(&mut editor, "g");
    renderer.render(&editor, &mut frame);

    assert_eq!(frame.cell(11, 0).unwrap().text, ">");
    assert_eq!(frame.cell(11, 0).unwrap().style, Style::EndOfBuffer);
    assert_eq!(frame.cell(0, 1).unwrap().text, "X");
    assert_eq!(frame.cell(1, 1).unwrap(), &rv_view::Cell::default());
    assert_eq!(frame.cell(2, 1).unwrap().text, "^");
    assert_eq!(frame.cell(2, 1).unwrap().style, Style::SpecialKey);
    assert_eq!(frame.cell(3, 1).unwrap().text, "t");
    assert_eq!(frame.cell(4, 1).unwrap().text, "a\u{301}");
}
#[test]
fn a_short_list_scrolls_the_existing_screen_and_acknowledgement_restores_it() {
    let mut editor = editor();
    input(&mut editor, "x");
    show(&mut editor);
    let listed = frame(&editor);
    assert_eq!(row(&listed, 0), "third");
    assert_eq!(row(&listed, 21), "number changes  when               saved");
    assert_eq!(row(&listed, 22), "     1       1  0 seconds ago");
    assert_eq!(row(&listed, 23), "Press ENTER or type command to continue");
    assert_eq!(listed.cursor(), Some((39, 23)));
    input(&mut editor, "\r");
    let restored = frame(&editor);
    assert_eq!(row(&restored, 0), "bcdef");
    assert_eq!(row(&restored, 1), "next");
    assert_eq!(row(&restored, 23), "");
    assert_eq!(restored.cursor(), Some((0, 0)));
}
#[test]
fn an_empty_list_keeps_the_body_cursor_and_its_footer_after_motions() {
    let mut editor = editor();
    show(&mut editor);
    let listed = frame(&editor);
    assert_eq!(row(&listed, 23), "Nothing to undo");
    assert_eq!(listed.cursor(), Some((0, 0)));
    input(&mut editor, "\rj");
    let moved = frame(&editor);
    assert_eq!(row(&moved, 23), "Nothing to undo");
    assert_eq!(moved.cursor(), Some((0, 2)));
}
#[test]
fn page_down_retains_the_last_twenty_three_output_lines() {
    let mut editor = editor();
    for _ in 0..30 {
        input(&mut editor, "iA\x1bu");
    }
    show(&mut editor);
    let first = frame(&editor);
    assert_eq!(row(&first, 0), "number changes  when               saved");
    assert_eq!(row(&first, 22), "    22       1  0 seconds ago");
    assert_eq!(row(&first, 23), "-- More --");
    assert_eq!(first.cursor(), Some((10, 23)));
    input(&mut editor, " ");
    let last = frame(&editor);
    assert_eq!(row(&last, 0), "     8       1  0 seconds ago");
    assert_eq!(row(&last, 22), "    30       1  0 seconds ago");
    assert_eq!(row(&last, 23), "Press ENTER or type command to continue");
    assert_eq!(last.cursor(), Some((39, 23)));
}

#[test]
fn cached_renderer_also_displays_history_output() {
    let mut editor = editor();
    input(&mut editor, "x");
    show(&mut editor);
    let mut renderer = rv_view::Renderer::default();
    renderer.prepare(&mut editor);
    let mut rendered = Frame::new(80, 24);
    renderer.render(&editor, &mut rendered);
    assert_eq!(
        row(&rendered, 21),
        "number changes  when               saved"
    );
    assert_eq!(
        row(&rendered, 23),
        "Press ENTER or type command to continue"
    );
    assert_eq!(rendered.cursor(), Some((39, 23)));
}
#[test]
fn an_invalid_more_response_displays_the_native_help_and_cursor() {
    let mut editor = editor();
    for _ in 0..55 {
        input(&mut editor, "iA\x1bu");
    }
    show(&mut editor);
    input(&mut editor, "x");
    let help = frame(&editor);
    assert_eq!(
        row(&help, 23),
        "-- More -- SPACE/d/j: screen/page/line down, b/u/k: up, q: quit"
    );
    assert_eq!(help.cursor(), Some((64, 23)));
    input(&mut editor, "j");
    assert_eq!(row(&frame(&editor), 23), "-- More --");
}
struct DeleteFirstLine;
impl rv_engine::ExHandler for DeleteFirstLine {
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        assert_eq!(command, "d");
        editor.execute_line_operator(rv_engine::Operator::Delete, 0..1, None)?;
        Ok(Vec::new())
    }
}
#[test]
fn a_bar_continuation_keeps_the_pre_edit_background_below_the_list() {
    let mut editor = editor().with_ex_handler(std::rc::Rc::new(DeleteFirstLine));
    input(&mut editor, "x");
    let Effect::FormatHistoryTimes { request, .. } = editor.execute_undolist("d").remove(0) else {
        panic!("format request")
    };
    editor.handle(Event::HistoryTimesFormatted {
        request,
        result: Ok(vec!["0 seconds ago".into()]),
    });
    assert_eq!(editor.buffer().text(), "next\nthird\nfourth\nfifth");
    assert_eq!(row(&frame(&editor), 0), "third");
    let mut renderer = rv_view::Renderer::default();
    renderer.prepare(&mut editor);
    let mut cached = Frame::new(80, 24);
    renderer.render(&editor, &mut cached);
    assert_eq!(row(&cached, 0), "third");
    assert_eq!(row(&cached, 21), "number changes  when               saved");
}
struct CopyFirstLineFiftyTimes;
impl rv_engine::ExHandler for CopyFirstLineFiftyTimes {
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        assert_eq!(command, "grow");
        for _ in 0..50 {
            let end = editor.buffer().line_count();
            editor.transfer_lines(rv_engine::LineTransfer::Copy, 0..1, end)?;
        }
        Ok(Vec::new())
    }
}
#[test]
fn a_longer_continuation_body_does_not_move_the_history_background_viewport() {
    let mut editor = editor().with_ex_handler(std::rc::Rc::new(CopyFirstLineFiftyTimes));
    input(&mut editor, "x");
    let Effect::FormatHistoryTimes { request, .. } = editor.execute_undolist("grow").remove(0)
    else {
        panic!("format request")
    };
    editor.handle(Event::HistoryTimesFormatted {
        request,
        result: Ok(vec!["0 seconds ago".into()]),
    });
    assert_eq!(editor.buffer().line_count(), 55);
    assert_eq!(editor.cursor(), (54, 0));
    assert_eq!(editor.presentation_buffer().line_count(), 5);
    assert_eq!(editor.presentation_cursor(), (0, 0));
    assert_eq!(editor.presentation_viewport(), (0, 0));
    let mut renderer = rv_view::Renderer::default();
    renderer.prepare(&mut editor);
    let mut cached = Frame::new(80, 24);
    renderer.render(&editor, &mut cached);
    assert_eq!(row(&cached, 0), "third");
    assert_eq!(row(&cached, 21), "number changes  when               saved");
    input(&mut editor, "\r");
    renderer.prepare(&mut editor);
    renderer.render(&editor, &mut cached);
    assert_eq!(editor.presentation_buffer().line_count(), 55);
    assert_eq!(cached.cursor(), Some((0, 22)));
}
