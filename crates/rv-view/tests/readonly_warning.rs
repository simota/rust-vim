use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use rv_view::{Frame, Renderer};
#[test]
fn warning_restores_the_text_cursor_while_leaving_the_message_visible() {
    let mut editor = Editor::with_text("abc".into());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    let effects = editor.handle(Event::Key(Key::Char('x')));
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::WarnReadonly { request } => Some(*request),
            _ => None,
        })
        .unwrap();
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    renderer.render(&editor, &mut frame);
    assert_eq!(frame.cursor().unwrap().1, 23);
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    renderer.render(&editor, &mut frame);
    assert_eq!(frame.cursor(), Some((0, 0)));
    assert_eq!(
        editor.message(),
        Some("W10: Warning: Changing a readonly file")
    );
}

fn row(frame: &Frame, line: u16) -> String {
    (0..80)
        .map(|column| frame.cell(column, line).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .to_owned()
}

#[test]
fn ex_interrupt_scrolls_messages_and_requires_acknowledgement() {
    let mut editor = Editor::with_text("aba\nba".into());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    editor
        .substitute(
            0..2,
            Some("a"),
            Some("A"),
            rv_engine::SubstituteOptions {
                global: true,
                ..Default::default()
            },
        )
        .unwrap();
    let Some(Effect::WarnReadonly { request }) = editor.take_readonly_warning_effect("") else {
        panic!("warning")
    };
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    let mut frame = Frame::new(80, 24);
    Renderer::default().render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), "~");
    assert_eq!(row(&frame, 21), "W10: Warning: Changing a readonly file");
    assert_eq!(row(&frame, 22), "Interrupted");
    assert_eq!(
        row(&frame, 23),
        "Interrupt: Press ENTER or type command to continue"
    );
    assert_eq!(frame.cursor(), Some((50, 23)));
    editor.handle(Event::Key(Key::Enter));
    Renderer::default().render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), "aba");
    assert_eq!(row(&frame, 1), "ba");
    assert!(!editor.command_is_pending());
}

#[test]
fn interrupted_confirm_keeps_the_painted_preview_until_acknowledgement() {
    let mut editor = Editor::with_text("old\nold\naa\nold".into());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    editor
        .substitute(
            0..4,
            Some("a"),
            Some("Z"),
            rv_engine::SubstituteOptions {
                global: true,
                confirm: true,
                ..Default::default()
            },
        )
        .unwrap();
    editor.handle(Event::Key(Key::Char('y')));
    let effects = editor.handle(Event::Key(Key::Char('q')));
    let request = effects
        .iter()
        .find_map(|e| {
            if let Effect::WarnReadonly { request } = e {
                Some(*request)
            } else {
                None
            }
        })
        .unwrap();
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    let mut frame = Frame::new(80, 24);
    Renderer::default().render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), "Za");
    assert_eq!(editor.buffer().text(), "old\nold\naa\nold");
    editor.handle(Event::Key(Key::Enter));
    Renderer::default().render(&editor, &mut frame);
    assert_eq!(row(&frame, 2), "aa");
}

#[test]
fn completed_single_substitute_keeps_warning_on_the_text_cursor() {
    let mut editor = Editor::with_text("aba\nba".into());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    editor
        .substitute(0..1, Some("a"), Some("A"), Default::default())
        .unwrap();
    let Some(Effect::WarnReadonly { request }) = editor.take_readonly_warning_effect("") else {
        panic!("warning")
    };
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    let mut frame = Frame::new(80, 24);
    Renderer::default().render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), "Aba");
    assert_eq!(row(&frame, 23), rv_engine::READONLY_WARNING);
    assert_eq!(frame.cursor(), Some((0, 0)));
    assert!(editor.message_acknowledgement().is_none());
}

#[test]
fn completing_substitute_scrolls_the_warning_and_report_until_acknowledged() {
    for confirm in [false, true] {
        let mut editor = Editor::with_text("old\nold\naba\nba".into());
        editor.set_option("ro", OptionValue::Bool(true)).unwrap();
        editor
            .substitute(
                0..4,
                Some("a"),
                Some("Z"),
                rv_engine::SubstituteOptions {
                    global: true,
                    confirm,
                    ..Default::default()
                },
            )
            .unwrap();
        let request = if confirm {
            editor.handle(Event::Key(Key::Char('y')));
            editor
                .handle(Event::Key(Key::Char('q')))
                .into_iter()
                .find_map(|e| match e {
                    Effect::WarnReadonly { request } => Some(request),
                    _ => None,
                })
                .unwrap()
        } else {
            let Some(Effect::WarnReadonly { request }) = editor.take_readonly_warning_effect("")
            else {
                panic!("warning")
            };
            request
        };
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: false,
        });
        let mut frame = Frame::new(80, 24);
        Renderer::default().render(&editor, &mut frame);
        assert_eq!(row(&frame, 0), if confirm { "Zba" } else { "aba" });
        assert_eq!(row(&frame, 21), rv_engine::READONLY_WARNING);
        assert_eq!(
            row(&frame, 22),
            if confirm {
                ""
            } else {
                "3 substitutions on 2 lines"
            }
        );
        assert_eq!(row(&frame, 23), "Press ENTER or type command to continue");
        assert_eq!(frame.cursor(), Some((39, 23)));
        assert!(editor.message_acknowledgement().is_some());
        editor.handle(Event::Key(Key::Enter));
        Renderer::default().render(&editor, &mut frame);
        assert_eq!(row(&frame, 2), if confirm { "Zba" } else { "ZbZ" });
        assert!(!editor.command_is_pending());
    }
}

#[test]
fn interrupted_two_prefixes_keep_the_original_scene_during_layout_preparation() {
    let mut editor = Editor::with_text("aba\nba".into());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    editor
        .substitute(
            0..2,
            Some("a"),
            Some("A\\rB\\rC"),
            rv_engine::SubstituteOptions {
                global: true,
                confirm: true,
                ..Default::default()
            },
        )
        .unwrap();
    let request = editor
        .handle(Event::Key(Key::Char('y')))
        .into_iter()
        .find_map(|e| match e {
            Effect::WarnReadonly { request } => Some(request),
            _ => None,
        })
        .unwrap();
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    let mut renderer = Renderer::default();
    renderer.prepare(&mut editor);
    let mut frame = Frame::new(80, 24);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), "~");
    assert_eq!(
        row(&frame, 23),
        "Interrupt: Press ENTER or type command to continue"
    );
    assert_eq!(editor.buffer().text(), "A\nB\naba\nba");
    editor.handle(Event::Key(Key::Enter));
    renderer.prepare(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), "A");
    assert_eq!(editor.cursor(), (2, 0));
}
