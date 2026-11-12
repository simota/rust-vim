use rv_engine::{Editor, Effect, Event, ExHandler, Key};
use rv_view::{Frame, Renderer};
use std::rc::Rc;

struct Question;
impl ExHandler for Question {
    fn execute(&self, editor: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        editor.begin_range_confirmation("unused".into(), Vec::new());
        Ok(Vec::new())
    }
    fn resume_range(
        &self,
        editor: &mut Editor,
        _: &str,
        _: Vec<rv_engine::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        editor.execute_line_operator(
            rv_engine::Operator::Delete,
            0..editor.buffer().line_count(),
            None,
        )?;
        Ok(Vec::new())
    }
}
fn row(frame: &Frame, row: u16) -> String {
    (0..frame.dimensions().0)
        .map(|col| frame.cell(col, row).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .to_owned()
}
#[test]
fn a_repeated_range_question_scrolls_once_and_keeps_the_input_cursor() {
    let mut editor =
        Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(Rc::new(Question));
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    for ch in ":ask".chars() {
        editor.handle(Event::Key(Key::Char(ch)));
    }
    editor.handle(Event::Key(Key::Enter));
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    editor.handle(Event::Key(Key::Char('Y')));
    for _ in 0..2 {
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
        assert_eq!(row(&frame, 0), "next");
        assert_eq!(row(&frame, 1), "last");
        assert_eq!(row(&frame, 22), "Backwards range given, OK to swap (y/n)?Y");
        assert_eq!(row(&frame, 23), "Backwards range given, OK to swap (y/n)?");
        assert_eq!(frame.cursor(), Some((40, 23)));
    }
}

#[test]
fn a_full_width_question_reserves_a_row_and_preserves_pending_wrap() {
    let mut editor =
        Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(Rc::new(Question));
    editor.handle(Event::Resize { cols: 40, rows: 24 });
    for ch in ":ask".chars() {
        editor.handle(Event::Key(Key::Char(ch)));
    }
    editor.handle(Event::Key(Key::Enter));
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(40, 24);
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), "next");
    assert_eq!(row(&frame, 22), "Backwards range given, OK to swap (y/n)?");
    assert_eq!(row(&frame, 23), "");
    assert_eq!(frame.cursor(), Some((39, 22)));
    assert!(frame.cursor_pending_wrap());
}

#[test]
fn confirmed_edits_keep_the_old_body_until_ack_and_then_show_the_kept_message() {
    for cols in [20, 40] {
        let mut editor =
            Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(Rc::new(Question));
        editor.handle(Event::Resize { cols, rows: 24 });
        let mut renderer = Renderer::default();
        let mut frame = Frame::new(cols, 24);
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
        for ch in ":ask".chars() {
            editor.handle(Event::Key(Key::Char(ch)));
        }
        editor.handle(Event::Key(Key::Enter));
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
        editor.handle(Event::Key(Key::Char('y')));
        assert!(editor.command_needs_response());
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
        if cols == 40 {
            assert_eq!(row(&frame, 0), "last");
        }
        editor.handle(Event::Key(Key::Enter));
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
        assert_eq!(
            row(&frame, 23),
            if cols == 20 {
                "--No lin...buffer--"
            } else {
                "--No lines in buffer--"
            }
        );
        assert_eq!(frame.cursor(), Some((0, 0)));
    }
}

struct WriteThenNumber;
impl ExHandler for WriteThenNumber {
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        if command == "set nu" {
            editor.set_option("number", rv_engine::OptionValue::Bool(true))?;
        } else {
            editor.begin_range_confirmation("write".into(), Vec::new());
        }
        Ok(Vec::new())
    }
    fn resume_range(
        &self,
        editor: &mut Editor,
        _: &str,
        _: Vec<rv_engine::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        let effects = editor.execute_file_command(rv_engine::FileCommand::Write {
            path: Some("other".into()),
            force: false,
            quit: false,
        })?;
        for effect in &effects {
            if let Effect::SaveFile { request, .. } = effect {
                editor.defer_ex_after_save(*request, "set nu".into())?;
            }
        }
        Ok(effects)
    }
}

#[test]
fn number_changes_after_a_write_are_visible_only_after_the_question_ack() {
    let mut editor =
        Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(Rc::new(WriteThenNumber));
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    for ch in ":ask".chars() {
        editor.handle(Event::Key(Key::Char(ch)));
    }
    editor.handle(Event::Key(Key::Enter));
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    editor.handle(Event::Key(Key::Char('Y')));
    let effects = editor.handle(Event::Key(Key::Char('y')));
    let (request, version) = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::SaveFile {
                request, snapshot, ..
            } => Some((*request, snapshot.version())),
            _ => None,
        })
        .expect("write");
    editor.handle(Event::FileSaved {
        request,
        result: Ok(rv_core::SavedMeta {
            report: None,
            new_file: true,
            meta: rv_core::FileMeta {
                modified: None,
                len: 17,
            },
            version,
        }),
    });
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), "last");
    editor.handle(Event::Key(Key::Enter));
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), "  1 abcdef");
}

struct ReadAfterFirst;
impl ExHandler for ReadAfterFirst {
    fn execute(&self, editor: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        editor.begin_range_confirmation("read".into(), Vec::new());
        Ok(Vec::new())
    }
    fn resume_range(
        &self,
        editor: &mut Editor,
        _: &str,
        _: Vec<rv_engine::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        let effects = editor.execute_file_command(rv_engine::FileCommand::Read {
            path: Some("payload".into()),
            after: 1,
        })?;
        for effect in &effects {
            if let Effect::LoadFile { request, .. } = effect {
                editor.defer_ex_after_load(*request, String::new())?;
            }
        }
        Ok(effects)
    }
}

#[test]
fn acknowledged_reads_reuse_the_native_partial_body_until_full_redraw() {
    let mut editor =
        Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(Rc::new(ReadAfterFirst));
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    for ch in ":ask".chars() {
        editor.handle(Event::Key(Key::Char(ch)));
    }
    editor.handle(Event::Key(Key::Enter));
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    editor.handle(Event::Key(Key::Char('Y')));
    let effects = editor.handle(Event::Key(Key::Char('y')));
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .expect("read");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            text: "added".into(),
            readonly: false,
            options: rv_core::FileOptions::default(),
            meta: Some(rv_core::FileMeta {
                modified: None,
                len: 6,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    editor.handle(Event::Key(Key::Enter));
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(editor.buffer().text(), "abcdef\nadded\nnext\nlast");
    assert_eq!(row(&frame, 1), "added");
    assert_eq!(row(&frame, 2), "last");
    assert_eq!(row(&frame, 3), "~");
    editor.handle(Event::Key(Key::Char('\x0c')));
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 2), "next");
    assert_eq!(row(&frame, 3), "last");
}

#[test]
fn a_wrapped_command_keeps_the_range_question_as_its_only_wait() {
    let mut editor =
        Editor::with_text("alpha\n beta\nlast".into()).with_ex_handler(Rc::new(Question));
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    for ch in format!(":ask {}", "x".repeat(100)).chars() {
        editor.handle(Event::Key(Key::Char(ch)));
    }
    editor.handle(Event::Key(Key::Enter));
    assert!(editor.range_confirmation_is_pending());
    assert!(editor.history_output().is_none());
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), " beta");
    assert_eq!(row(&frame, 22), "Backwards range given, OK to swap (y/n)?");
    assert_eq!(row(&frame, 23), "");
    assert_eq!(frame.cursor(), Some((0, 23)));
    editor.handle(Event::Key(Key::Char('n')));
    assert!(editor.history_output().is_some());
}
