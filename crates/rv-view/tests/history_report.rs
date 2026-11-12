use rv_core::{FileMeta, SavedMeta};
use rv_engine::{Editor, Effect, Event, FileCommand, Key, OptionValue};
use rv_view::{Frame, Renderer};
fn saved() -> Editor {
    saved_with("abcdef\nnext", "xxx")
}
fn saved_with(text: &str, keys: &str) -> Editor {
    let mut editor = Editor::with_text(text.into());
    editor.set_time(1000);
    for key in keys.chars() {
        editor.handle(Event::Key(Key::Char(key)));
    }
    let effect = editor
        .execute_file_command(FileCommand::Write {
            path: Some("saved".into()),
            force: false,
            quit: false,
        })
        .unwrap()
        .remove(0);
    let Effect::SaveFile {
        request, snapshot, ..
    } = effect
    else {
        panic!("save")
    };
    editor.handle(Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            version: snapshot.version(),
            meta: FileMeta {
                modified: None,
                len: snapshot.len_bytes() as u64 + 1,
            },
        }),
    });
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    editor
}
fn row(frame: &Frame, line: u16) -> String {
    (0..80)
        .map(|column| frame.cell(column, line).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .to_owned()
}
#[test]
fn normal_readonly_undo_replaces_warning_with_info_on_the_text_cursor() {
    for interrupted in [false, true] {
        let mut editor = saved();
        editor.handle(Event::Key(Key::Char('9')));
        let Effect::WarnReadonly { request } = editor.handle(Event::Key(Key::Char('u'))).remove(0)
        else {
            panic!("warning")
        };
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted,
        });
        let mut renderer = Renderer::default();
        renderer.prepare(&mut editor);
        let mut frame = Frame::new(80, 24);
        renderer.render(&editor, &mut frame);
        assert_eq!(row(&frame, 0), "abcdef");
        assert_eq!(row(&frame, 23), "3 changes; before #1  0 seconds ago");
        assert_eq!(frame.cursor(), Some((0, 0)));
        assert!(editor.message_acknowledgement().is_none());
    }
}
#[test]
fn ex_readonly_undo_keeps_the_old_scene_until_info_is_acknowledged() {
    for interrupted in [false, true] {
        let mut editor = saved();
        editor.execute_ex_undo();
        let Some(Effect::WarnReadonly { request }) = editor.take_readonly_warning_effect("") else {
            panic!("warning")
        };
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted,
        });
        let mut renderer = Renderer::default();
        renderer.prepare(&mut editor);
        let mut frame = Frame::new(80, 24);
        renderer.render(&editor, &mut frame);
        assert_eq!(row(&frame, 0), "~");
        assert_eq!(row(&frame, 21), "W10: Warning: Changing a readonly file");
        assert_eq!(row(&frame, 22), "1 change; before #3  0 seconds ago");
        assert_eq!(
            row(&frame, 23),
            if interrupted {
                "Interrupt: Press ENTER or type command to continue"
            } else {
                "Press ENTER or type command to continue"
            }
        );
        assert_eq!(
            frame.cursor(),
            Some((if interrupted { 50 } else { 39 }, 23))
        );
        assert_eq!(editor.buffer().text(), "cdef\nnext");
        editor.handle(Event::Key(Key::Enter));
        renderer.prepare(&mut editor);
        renderer.render(&editor, &mut frame);
        assert_eq!(row(&frame, 0), "cdef");
        assert_eq!(row(&frame, 1), "next");
        assert_eq!(frame.cursor(), Some((0, 0)));
        assert!(editor.message_acknowledgement().is_none());
    }
}

#[test]
fn readonly_history_background_preserves_a_changed_row_that_remains_visible() {
    let text = (0..8)
        .map(|row| format!("abcdef{row}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut editor = saved_with(&text, "3jxxx");
    editor.execute_ex_undo();
    let Some(Effect::WarnReadonly { request }) = editor.take_readonly_warning_effect("") else {
        panic!("warning")
    };
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    let mut renderer = Renderer::default();
    renderer.prepare(&mut editor);
    let mut frame = Frame::new(80, 24);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 1), "def3");
    assert_eq!(editor.buffer().text().split('\n').nth(3).unwrap(), "cdef3");
    editor.handle(Event::Key(Key::Enter));
    renderer.prepare(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 3), "cdef3");
    assert_eq!(frame.cursor(), Some((0, 3)));
}

#[test]
fn dated_readonly_report_waits_for_root_before_painting_the_ack_prompt() {
    let mut editor = saved();
    editor.set_time(2000);
    editor.execute_ex_undo();
    let Some(Effect::WarnReadonly { request }) = editor.take_readonly_warning_effect("") else {
        panic!("warning")
    };
    let effects = editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    let request = effects
        .into_iter()
        .find_map(|effect| match effect {
            Effect::FormatHistoryTimes { request, .. } => Some(request),
            _ => None,
        })
        .expect("format");
    let mut renderer = Renderer::default();
    renderer.prepare(&mut editor);
    let mut frame = Frame::new(80, 24);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 23), "W10: Warning: Changing a readonly file");
    assert!(editor.message_acknowledgement().is_none());
    editor.handle(Event::HistoryTimesFormatted {
        request,
        result: Ok(vec!["00:16:40".into()]),
    });
    renderer.prepare(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 22), "1 change; before #3  00:16:40");
    assert_eq!(row(&frame, 23), "Press ENTER or type command to continue");
    assert_eq!(frame.cursor(), Some((39, 23)));
}
