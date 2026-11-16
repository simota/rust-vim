use rv_engine::{Editor, Event, Key};
use rv_view::{Frame, Renderer};
fn input(e: &mut Editor, s: &str) {
    for c in s.chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
}
fn row(f: &Frame, y: u16) -> String {
    (0..80)
        .map(|x| f.cell(x, y).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .to_owned()
}
fn paint(e: &mut Editor, r: &mut Renderer) -> Frame {
    let mut f = Frame::new(80, 24);
    r.prepare_interactive(e);
    r.render(e, &mut f);
    f
}
#[test]
fn long_ex_input_scrolls_the_body_and_wraps_into_the_bottom_row() {
    let mut e = Editor::with_text("abcdef\nnext\nlast".into());
    let mut r = Renderer::default();
    paint(&mut e, &mut r);
    input(&mut e, &format!(":set {}report=2", " ".repeat(80)));
    let f = paint(&mut e, &mut r);
    assert_eq!(f.cursor(), Some((13, 23)));
    assert_eq!(row(&f, 0), "next");
    assert_eq!(row(&f, 22), ":set");
    assert_eq!(row(&f, 23), "     report=2");
    e.handle(Event::Key(Key::Char('\x03')));
    let f = paint(&mut e, &mut r);
    assert_eq!(row(&f, 0), "abcdef");
    assert_eq!(row(&f, 23), "");
}
#[test]
fn filling_the_last_column_reserves_an_empty_cursor_row() {
    let mut e = Editor::with_text("first\nsecond".into());
    input(&mut e, &format!(":{}", "x".repeat(79)));
    let f = paint(&mut e, &mut Renderer::default());
    assert_eq!(f.cursor(), Some((0, 23)));
    assert_eq!(row(&f, 0), "second");
    assert_eq!(row(&f, 22), format!(":{}", "x".repeat(79)));
    assert_eq!(row(&f, 23), "");
}
#[test]
fn shrinking_a_wrapped_command_keeps_its_start_row_until_cancelled() {
    let mut e = Editor::with_text("first\nsecond".into());
    let mut r = Renderer::default();
    input(&mut e, &format!(":{}", "x".repeat(85)));
    paint(&mut e, &mut r);
    input(&mut e, &"\x08".repeat(10));
    let f = paint(&mut e, &mut r);
    assert_eq!(f.cursor(), Some((76, 22)));
    assert_eq!(row(&f, 23), "");
    assert_eq!(row(&f, 0), "second");
}
#[test]
fn wide_command_glyphs_keep_the_native_end_of_row_marker() {
    let mut e = Editor::default();
    input(&mut e, &format!(":{}", "界".repeat(41)));
    let f = paint(&mut e, &mut Renderer::default());
    assert_eq!(f.cursor(), Some((4, 23)));
    assert_eq!(f.cell(79, 22).unwrap().text, ">");
    assert_eq!(row(&f, 23), "界界");
}

#[test]
fn wrapped_command_diagnostics_start_at_the_retained_command_row() {
    struct Fail;
    impl rv_engine::ExHandler for Fail {
        fn execute(&self, _: &mut Editor, _: &str) -> Result<Vec<rv_engine::Effect>, String> {
            Err("E518: Unknown option: zzz".into())
        }
    }
    for (spaces, prompt_row, first) in [(80, 23, "next"), (170, 22, "last"), (250, 21, "~")] {
        let mut e =
            Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(std::rc::Rc::new(Fail));
        let mut r = Renderer::default();
        input(&mut e, &format!(":set {}zzz", " ".repeat(spaces)));
        e.handle(Event::Key(Key::Enter));
        let f = paint(&mut e, &mut r);
        assert_eq!(f.cursor(), Some((39, prompt_row)));
        assert_eq!(row(&f, 0), first);
        assert_eq!(row(&f, prompt_row - 1), "E518: Unknown option: zzz");
        assert_eq!(
            row(&f, prompt_row),
            "Press ENTER or type command to continue"
        );
    }
}

#[test]
fn command_larger_than_the_screen_retains_the_start_and_reserves_the_cursor_cell() {
    let mut e = Editor::default();
    input(&mut e, &format!(":{}", "x".repeat(2000)));
    let mut r = Renderer::default();
    for remaining in [2000, 1999] {
        let f = paint(&mut e, &mut r);
        assert_eq!(f.cursor(), Some((79, 23)));
        assert_eq!(row(&f, 0), format!(":{}", "x".repeat(79)));
        assert_eq!(row(&f, 23), "x".repeat(79));
        assert_eq!(e.command_line().unwrap().len(), remaining);
        e.handle(Event::Key(Key::Backspace));
    }
}

#[test]
fn a_silent_command_wraps_its_hidden_cursor_without_scrolling_the_body() {
    use rv_engine::{MappingMode, MappingOptions};
    let mut e = Editor::with_text("abcdef\nnext\nlast".into());
    e.set_mapping_with_options(
        &[MappingMode::Normal],
        vec![Key::Char('W')],
        format!(":set {}report=", " ".repeat(80))
            .chars()
            .map(Key::Char)
            .collect(),
        MappingOptions {
            silent: true,
            ..MappingOptions::default()
        },
    )
    .unwrap();
    input(&mut e, "W");
    let mut r = Renderer::default();
    let f = paint(&mut e, &mut r);
    assert_eq!(row(&f, 0), "abcdef");
    assert_eq!(row(&f, 23), "");
    input(&mut e, "2");
    let f = paint(&mut e, &mut r);
    assert_eq!(row(&f, 0), "abcdef");
    assert_eq!(row(&f, 23), "           2");
    assert_eq!(f.cursor(), Some((12, 23)));
}

#[test]
fn moving_back_inside_an_oversized_command_keeps_the_reserved_corner_empty() {
    let mut e = Editor::default();
    input(&mut e, &format!(":{}", "x".repeat(2000)));
    for _ in 0..100 {
        e.handle(Event::Key(Key::Left));
    }
    let f = paint(&mut e, &mut Renderer::default());
    assert_eq!(f.cursor(), Some((61, 23)));
    assert_eq!(row(&f, 23), "x".repeat(79));
    assert_eq!(e.command_line().unwrap().len(), 2000);
}

#[test]
fn a_read_after_wrapped_input_reuses_the_scrolled_screen_until_a_full_redraw() {
    use rv_core::{FileMeta, FileOptions, Loaded};
    use rv_engine::{Effect, ExHandler, FileCommand};
    struct Read;
    impl ExHandler for Read {
        fn execute(&self, e: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
            e.execute_file_command(FileCommand::Read {
                path: Some("other".into()),
                after: 1,
            })
        }
    }
    let mut e =
        Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(std::rc::Rc::new(Read));
    let mut r = Renderer::default();
    paint(&mut e, &mut r);
    for c in format!(":read {}other", " ".repeat(170)).chars() {
        e.handle(Event::Key(Key::Char(c)));
        paint(&mut e, &mut r);
    }
    let effects = e.handle(Event::Key(Key::Enter));
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            readonly: false,
            text: "unused".into(),
            options: FileOptions::default(),
            meta: Some(FileMeta {
                modified: None,
                len: 7,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    let f = paint(&mut e, &mut r);
    assert_eq!(f.cursor(), Some((0, 1)));
    assert_eq!(row(&f, 0), "abcdef");
    assert_eq!(row(&f, 1), "unused");
    assert_eq!(row(&f, 2), "last");
    assert_eq!(row(&f, 3), "~");
    assert_eq!(row(&f, 23), "\"other\" 1L, 7B");
    assert_eq!(e.buffer().text(), "abcdef\nunused\nnext\nlast");
    assert!(e.history_output().is_none());
    e.handle(Event::Key(Key::Char('\x0c')));
    let f = paint(&mut e, &mut r);
    assert_eq!(row(&f, 2), "next");
    assert_eq!(row(&f, 3), "last");
    assert_eq!(row(&f, 23), "");
}

#[test]
fn wrapped_multiline_diagnostics_do_not_retain_painted_command_rows() {
    struct Fail(String);
    impl rv_engine::ExHandler for Fail {
        fn execute(&self, editor: &mut Editor, _: &str) -> Result<Vec<rv_engine::Effect>, String> {
            editor.report_text_cursor_lines(vec![self.0.clone()]);
            Err(self.0.clone())
        }
    }
    for argument in ["x".repeat(90), "界".repeat(40), "e\u{301}".repeat(90)] {
        let mut observations = Vec::new();
        for paint_command in [false, true] {
            let mut editor = Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(
                std::rc::Rc::new(Fail(format!("E518: Unknown option: {argument}"))),
            );
            let mut renderer = Renderer::default();
            paint(&mut editor, &mut renderer);
            input(&mut editor, &format!(":set {}{argument}", " ".repeat(170)));
            if paint_command {
                paint(&mut editor, &mut renderer);
            }
            editor.handle(Event::Key(Key::Enter));
            assert!(editor.history_output().unwrap().retains_visible_body());
            let mut snapshots = Vec::new();
            for (index, cols) in [80, 20, 80].into_iter().enumerate() {
                if index != 0 {
                    editor.handle(Event::Resize { cols, rows: 24 });
                }
                let frame = paint(&mut editor, &mut renderer);
                let rows: Vec<_> = (0..24)
                    .map(|y| {
                        (0..cols)
                            .map(|x| frame.cell(x, y).unwrap().text.as_str())
                            .collect::<String>()
                            .trim_end()
                            .to_owned()
                    })
                    .collect();
                assert!(rows[..20].iter().all(|line| line == "~"), "{rows:?}");
                snapshots.push((rows, frame.cursor()));
            }
            observations.push(snapshots);
            editor.handle(Event::Key(Key::Enter));
            assert_eq!(row(&paint(&mut editor, &mut renderer), 0), "abcdef");
        }
        assert_eq!(observations[0], observations[1]);
    }
}
