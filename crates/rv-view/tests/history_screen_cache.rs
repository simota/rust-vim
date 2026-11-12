use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, ExHandler, FileCommand, Key};
use rv_view::{Frame, Renderer};
use std::rc::Rc;
struct Commands;
impl ExHandler for Commands {
    fn execute(&self, e: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        match command {
            "g/^a/read" => e.execute_global(0..e.buffer().line_count(), "^a", false, false, "read"),
            "read" => e.execute_file_command(FileCommand::Read {
                path: Some("other".into()),
                after: 1,
            }),
            _ => panic!("{command}"),
        }
    }
}
fn loaded(text: &str) -> Loaded {
    Loaded {
        readonly: true,
        text: text.into(),
        options: FileOptions::default(),
        meta: Some(FileMeta {
            modified: None,
            len: text.len() as u64 + 1,
        }),
        recovery: None,
        roundtrip_warning: false,
    }
}
fn draw(r: &mut Renderer, e: &mut Editor) -> Frame {
    r.prepare_interactive(e);
    let mut f = Frame::new(80, 24);
    r.render(e, &mut f);
    f
}
fn rows(f: &Frame) -> Vec<String> {
    (0..5)
        .map(|r| {
            (0..80)
                .map(|c| f.cell(c, r).unwrap().text.as_str())
                .collect::<String>()
                .trim_end()
                .into()
        })
        .collect()
}
fn acknowledge_read(original: &str) -> (Editor, Renderer) {
    acknowledge_read_with(original, "added")
}
fn acknowledge_read_with(original: &str, inserted: &str) -> (Editor, Renderer) {
    let mut e = Editor::default().with_ex_handler(Rc::new(Commands));
    e.handle(Event::Resize { cols: 80, rows: 24 });
    let effects = e.open_file("source".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(loaded(original)),
    });
    let mut r = Renderer::default();
    draw(&mut r, &mut e);
    for key in ":g/^a/read".chars() {
        e.handle(Event::Key(Key::Char(key)));
        draw(&mut r, &mut e);
    }
    let mut effects = e.handle(Event::Key(Key::Enter));
    let request = loop {
        if let Some(id) = effects.iter().find_map(|effect| {
            if let Effect::WarnReadonly { request } = effect {
                Some(*request)
            } else {
                None
            }
        }) {
            break id;
        }
        assert!(effects.contains(&Effect::ContinueInput));
        effects = e.handle(Event::ContinueInput);
    };
    draw(&mut r, &mut e);
    let effects = e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    let request = effects
        .iter()
        .find_map(|effect| {
            if let Effect::LoadFile { request, .. } = effect {
                Some(*request)
            } else {
                None
            }
        })
        .unwrap();
    e.handle(Event::FileLoaded {
        request,
        result: Ok(loaded(inserted)),
    });
    draw(&mut r, &mut e);
    e.handle(Event::Key(Key::Enter));
    (e, r)
}

#[test]
fn acknowledged_read_preserves_unpainted_rows_until_their_invalidation() {
    let (mut e, mut r) = acknowledge_read("abcdef\nnext\nlast");
    let f = draw(&mut r, &mut e);
    assert_eq!(rows(&f), ["abcdef", "added", "last", "~", "~"]);
    assert_eq!(e.buffer().text(), "abcdef\nadded\nnext\nlast");
    for key in ['g', 'g', 'x', 'u'] {
        e.handle(Event::Key(Key::Char(key)));
        draw(&mut r, &mut e);
    }
    assert_eq!(
        rows(&draw(&mut r, &mut e)),
        ["abcdef", "added", "last", "~", "~"]
    );
    e.handle(Event::Key(Key::Char('\x0c')));
    assert_eq!(
        rows(&draw(&mut r, &mut e)),
        ["abcdef", "added", "next", "last", "~"]
    );
}

#[test]
fn approximate_bottom_preserves_viewport_and_allows_cursor_in_the_footer() {
    let original = std::iter::once("abcdef".to_owned())
        .chain((1..30).map(|i| format!("L{i:02}")))
        .collect::<Vec<_>>()
        .join("\n");
    let (mut e, mut r) = acknowledge_read(&original);
    let acknowledged = draw(&mut r, &mut e);
    assert_eq!(
        rows(&acknowledged),
        ["abcdef", "added", "L02", "L03", "L04"]
    );
    for key in "21j".chars() {
        e.handle(Event::Key(Key::Char(key)));
        draw(&mut r, &mut e);
    }
    assert_eq!(draw(&mut r, &mut e).cursor(), Some((0, 22)));
    e.handle(Event::Key(Key::Char('j')));
    let f = draw(&mut r, &mut e);
    assert_eq!(f.cursor(), Some((0, 23)));
    assert_eq!(e.presentation_viewport(), (0, 0));
    assert_eq!(rows(&f), rows(&acknowledged));
    e.handle(Event::Key(Key::Char('k')));
    assert_eq!(draw(&mut r, &mut e).cursor(), Some((0, 22)));
    e.handle(Event::Key(Key::Char('\x0c')));
    assert_eq!(
        rows(&draw(&mut r, &mut e)),
        ["abcdef", "added", "L01", "L02", "L03"]
    );
}

#[test]
fn resize_invalidates_reused_cells_even_when_dimensions_stay_the_same() {
    let (mut e, mut r) = acknowledge_read("abcdef\nnext\nlast");
    assert_eq!(
        rows(&draw(&mut r, &mut e)),
        ["abcdef", "added", "last", "~", "~"]
    );
    e.handle(Event::Resize { cols: 80, rows: 24 });
    assert_eq!(
        rows(&draw(&mut r, &mut e)),
        ["abcdef", "added", "next", "last", "~"]
    );
}

#[test]
fn zero_width_during_history_does_not_measure_lines() {
    let (mut e, mut r) = acknowledge_read("abcdef\nnext\nlast");
    draw(&mut r, &mut e);
    for key in ":g/^a/read".chars() {
        e.handle(Event::Key(Key::Char(key)));
    }
    let effects = e.handle(Event::Key(Key::Enter));
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .unwrap();
    e.handle(Event::FileLoaded {
        request,
        result: Ok(loaded("added")),
    });
    e.handle(Event::Resize { cols: 0, rows: 24 });
    r.prepare_interactive(&mut e);
    let mut f = Frame::new(0, 24);
    r.render(&e, &mut f);
    e.handle(Event::Key(Key::Enter));
    r.prepare_interactive(&mut e);
    r.render(&e, &mut f);
    assert_eq!(f.dimensions(), (0, 24));
}

fn screen_row(frame: &Frame, row: u16) -> String {
    (0..frame.dimensions().0)
        .map(|column| frame.cell(column, row).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .to_owned()
}
fn undo_top(editor: &mut Editor, renderer: &mut Renderer) {
    for key in ['g', 'g', 'x', 'u'] {
        editor.handle(Event::Key(Key::Char(key)));
        draw(renderer, editor);
    }
}
#[test]
fn history_message_survives_motion_and_edit_until_an_explicit_redraw() {
    let (mut e, mut r) = acknowledge_read("abcdef\nnext\nlast");
    draw(&mut r, &mut e);
    undo_top(&mut e, &mut r);
    let message = screen_row(&draw(&mut r, &mut e), 23);
    assert_eq!(message, "1 change; before #2  0 seconds ago");
    for key in ['j', 'k', 'l', 'h', 'x', 'G'] {
        e.handle(Event::Key(Key::Char(key)));
        assert_eq!(screen_row(&draw(&mut r, &mut e), 23), message);
    }
    e.handle(Event::Key(Key::Char('\x0c')));
    assert_eq!(screen_row(&draw(&mut r, &mut e), 23), "");
}
#[test]
fn join_redraws_the_tail_when_the_modified_end_has_no_cached_line() {
    let (mut e, mut r) = acknowledge_read("abcdef\nnext\nlast");
    draw(&mut r, &mut e);
    undo_top(&mut e, &mut r);
    e.handle(Event::Key(Key::Char('J')));
    assert_eq!(
        rows(&draw(&mut r, &mut e)),
        ["abcdef added", "next", "last", "~", "~"]
    );
    assert_eq!(e.buffer().text(), "abcdef added\nnext\nlast");
}
#[test]
fn deletion_redraws_the_exposed_bottom_using_the_retained_line_numbers() {
    let original = std::iter::once("abcdef".to_owned())
        .chain((1..30).map(|i| format!("L{i:02}")))
        .collect::<Vec<_>>()
        .join("\n");
    let (mut e, mut r) = acknowledge_read(&original);
    draw(&mut r, &mut e);
    undo_top(&mut e, &mut r);
    for key in ['d', 'd'] {
        e.handle(Event::Key(Key::Char(key)));
        draw(&mut r, &mut e);
    }
    let f = draw(&mut r, &mut e);
    assert_eq!(rows(&f), ["added", "L02", "L03", "L04", "L05"]);
    assert_eq!(screen_row(&f, 22), "L23");
    assert_eq!(screen_row(&f, 23), "");
    assert!(e.buffer().text().starts_with("added\nL01\nL02"));
}

#[test]
fn top_redraw_finishes_a_wrapped_line_before_reusing_the_tail() {
    let original = std::iter::once("abcdef".to_owned())
        .chain(std::iter::once("B".repeat(91)))
        .chain((2..30).map(|i| format!("L{i:02}")))
        .collect::<Vec<_>>()
        .join("\n");
    let (mut e, mut r) = acknowledge_read(&original);
    let f = draw(&mut r, &mut e);
    assert_eq!(screen_row(&f, 2), "B".repeat(80));
    assert_eq!(screen_row(&f, 3), "B".repeat(11));
    assert_eq!(screen_row(&f, 4), "L03");
}

#[test]
fn wrapped_scroll_keeps_a_valid_cursor_after_partial_and_full_redraw() {
    for wrapped_read in [false, true] {
        let original = std::iter::once("abcdef".to_owned())
            .chain((1..30).map(|i| {
                if i == 1 && !wrapped_read {
                    "B".repeat(91)
                } else {
                    format!("L{i:02}")
                }
            }))
            .collect::<Vec<_>>()
            .join("\n");
        let inserted = if wrapped_read {
            format!("added{}", "x".repeat(90))
        } else {
            "added".into()
        };
        let (mut e, mut r) = acknowledge_read_with(&original, &inserted);
        draw(&mut r, &mut e);
        undo_top(&mut e, &mut r);
        e.handle(Event::Key(Key::Char('G')));
        r.prepare_interactive(&mut e);
        let f = draw(&mut r, &mut e);
        assert_eq!(e.presentation_viewport(), (7, 0));
        assert_eq!(f.cursor(), Some((0, 23)));
        assert_eq!(screen_row(&f, 0), if wrapped_read { "L07" } else { "L06" });
        e.handle(Event::Key(Key::Char('\x0c')));
        let f = draw(&mut r, &mut e);
        assert_eq!(e.presentation_viewport(), (7, 0));
        assert_eq!(f.cursor(), Some((0, 23)));
        assert_eq!(screen_row(&f, 0), "L06");
        assert_eq!(screen_row(&draw(&mut r, &mut e), 0), "L06");
    }
}

#[test]
fn movement_after_full_redraw_uses_the_recomputed_bottom() {
    let original = std::iter::once("abcdef".to_owned())
        .chain((1..30).map(|i| format!("L{i:02}")))
        .collect::<Vec<_>>()
        .join("\n");
    let (mut e, mut r) = acknowledge_read(&original);
    draw(&mut r, &mut e);
    e.handle(Event::Key(Key::Char('\x0c')));
    draw(&mut r, &mut e);
    for key in "22j".chars() {
        e.handle(Event::Key(Key::Char(key)));
        r.prepare_interactive(&mut e);
        draw(&mut r, &mut e);
    }
    let f = draw(&mut r, &mut e);
    assert_eq!(e.presentation_viewport(), (1, 0));
    assert_eq!(f.cursor(), Some((0, 22)));
    assert_eq!(screen_row(&f, 0), "added");
}

#[test]
fn ordinary_history_message_is_cleared_when_line_edits_scroll_the_screen() {
    for command in ["J", "dd"] {
        let mut e = Editor::with_text("abcdef\nnext\nlast".into());
        e.set_time(1000);
        let mut r = Renderer::default();
        draw(&mut r, &mut e);
        for key in ['x', 'u'] {
            e.handle(Event::Key(Key::Char(key)));
            draw(&mut r, &mut e);
        }
        assert_eq!(
            screen_row(&draw(&mut r, &mut e), 23),
            "1 change; before #1  0 seconds ago"
        );
        for key in command.chars() {
            e.handle(Event::Key(Key::Char(key)));
            r.prepare_interactive(&mut e);
            draw(&mut r, &mut e);
        }
        assert_eq!(screen_row(&draw(&mut r, &mut e), 23), "");
    }
}

#[test]
fn ordinary_history_geometry_preserves_logical_rendering_during_insert() {
    let mut e = Editor::with_text(format!("{}\nnext", "a".repeat(80)));
    e.set_time(1000);
    let mut r = Renderer::default();
    draw(&mut r, &mut e);
    for key in "xu$a".chars() {
        e.handle(Event::Key(Key::Char(key)));
        draw(&mut r, &mut e);
    }
    assert_eq!(screen_row(&draw(&mut r, &mut e), 1), "next");
    e.handle(Event::Key(Key::Char('X')));
    let actual = draw(&mut r, &mut e);
    let mut expected = Frame::new(80, 24);
    rv_view::render(&e, &mut expected);
    assert_eq!(screen_row(&actual, 2), "next");
    assert_eq!(actual, expected);
}

#[test]
fn batched_visual_operation_invalidates_the_retained_text_cursor_message() {
    let mut editor = Editor::with_text("abcdef".into());
    let mut renderer = Renderer::default();
    editor.report_text_cursor_message("previous file information".into());
    let frame = draw(&mut renderer, &mut editor);
    let footer = |frame: &Frame| {
        (0..80)
            .map(|column| frame.cell(column, 23).unwrap().text.as_str())
            .collect::<String>()
    };
    assert_eq!(footer(&frame).trim_end(), "previous file information");
    editor.handle(Event::Key(Key::Char('v')));
    editor.handle(Event::Key(Key::Char('d')));
    assert_eq!(editor.message(), None);
    assert_eq!(editor.buffer().text(), "bcdef");
    let frame = draw(&mut renderer, &mut editor);
    assert_eq!(footer(&frame).trim_end(), "");
}

#[test]
fn command_after_print_acknowledgement_does_not_leave_a_completed_echo() {
    struct PrintedSubstitution;
    impl ExHandler for PrintedSubstitution {
        fn execute(&self, e: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
            match command {
                "g/b/p" => e.execute_global(0..3, "b", false, false, "p"),
                "%s/b/Y/" => {
                    e.substitute(0..3, Some("b"), Some("Y"), Default::default())?;
                    Ok(Vec::new())
                }
                _ => panic!("{command}"),
            }
        }
    }
    for render_while_typing in [false, true] {
        let mut e = Editor::with_text("a b a b\n a b a b\nnext".into())
            .with_ex_handler(Rc::new(PrintedSubstitution));
        let mut renderer = Renderer::default();
        draw(&mut renderer, &mut e);
        for c in ":g/b/p".chars() {
            e.handle(Event::Key(Key::Char(c)));
        }
        e.handle(Event::Key(Key::Enter));
        for _ in 0..8 {
            e.handle(Event::ContinueInput);
        }
        assert!(e.history_output().is_some());
        draw(&mut renderer, &mut e);
        for c in ":%s/b/Y/".chars() {
            e.handle(Event::Key(Key::Char(c)));
            if render_while_typing {
                draw(&mut renderer, &mut e);
            }
        }
        e.handle(Event::Key(Key::Enter));
        assert_eq!(e.buffer().text(), "a Y a b\n a Y a b\nnext");
        let frame = draw(&mut renderer, &mut e);
        let footer: String = (0..80)
            .map(|col| frame.cell(col, 23).unwrap().text.as_str())
            .collect();
        assert!(
            footer.trim().is_empty(),
            "{render_while_typing}: {footer:?}"
        );
    }
}

#[test]
fn output_restores_the_viewport_before_replaying_a_movement_or_delete() {
    for keys in [
        vec![Key::Char('k')],
        vec![Key::Up],
        vec![Key::Char('d'), Key::Char('d')],
    ] {
        for render_between_keys in [false, true] {
            let text = (0..30)
                .map(|line| format!("a{line:02}"))
                .collect::<Vec<_>>();
            let mut editor = Editor::with_text(text.join("\n"));
            editor
                .set_option("more", rv_engine::OptionValue::Bool(false))
                .unwrap();
            let mut renderer = Renderer::default();
            draw(&mut renderer, &mut editor);
            editor.set_cursor(rv_core::Pos { line: 29, byte: 0 });
            editor.show_output(text);
            draw(&mut renderer, &mut editor);
            for key in keys.iter().copied() {
                let mut effects = editor.handle(Event::Key(key));
                renderer.prepare_interactive(&mut editor);
                while effects.contains(&Effect::ContinueInput) {
                    effects = editor.handle(Event::ContinueInput);
                    renderer.prepare_interactive(&mut editor);
                }
                if render_between_keys {
                    draw(&mut renderer, &mut editor);
                }
            }
            let frame = draw(&mut renderer, &mut editor);
            assert_eq!(
                frame.cursor(),
                Some((0, 21)),
                "{keys:?}/{render_between_keys}"
            );
            let top: String = (0..80)
                .map(|col| frame.cell(col, 0).unwrap().text.as_str())
                .collect();
            assert_eq!(top.trim_end(), "a07", "{keys:?}/{render_between_keys}");
        }
    }
}
