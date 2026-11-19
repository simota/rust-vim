use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key};
use rv_view::Renderer;
use std::rc::Rc;

#[test]
fn read_then_print_restores_the_view_using_the_pre_read_bottom_line() {
    for (count, tail, key, top, row) in [
        (24, 2, 'q', 2, 22),
        (30, 2, 'q', 10, 20),
        (30, 12, 'q', 8, 22),
        (40, 5, 'q', 23, 17),
        (40, 5, ' ', 23, 17),
        (50, 12, ' ', 39, 11),
    ] {
        let original = std::iter::once("First".to_owned())
            .chain((0..tail).map(|i| format!("T{i:02}")))
            .collect::<Vec<_>>()
            .join("\n");
        let inserted = (0..count)
            .map(|i| format!("A{i:02}"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut editor = Editor::with_text(original).with_ex_handler(Rc::new(rv_ex::Executor));
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        let mut view = Renderer::default();
        view.prepare_interactive(&mut editor);
        let effects = editor.execute_ex(&format!("1read other | 2,{}print", count + 1));
        let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let effects = editor.handle(Event::FileLoaded {
            request: *request,
            result: Ok(Loaded {
                readonly: false,
                meta: Some(FileMeta {
                    modified: None,
                    len: inserted.len() as u64 + 1,
                }),
                text: inserted.into(),
                options: FileOptions::default(),
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        assert!(effects.is_empty(), "{effects:?}");
        assert!(editor.history_output().unwrap().more());
        assert!(editor.handle(Event::Key(Key::Char(key))).is_empty());
        if key == ' ' {
            while editor.history_output().unwrap().more() {
                assert!(editor.handle(Event::Key(Key::Char(' '))).is_empty());
            }
            assert!(editor.handle(Event::Key(Key::Enter)).is_empty());
        }
        assert!(editor.history_output().is_none());
        view.prepare_interactive(&mut editor);
        assert_eq!(
            editor.presentation_viewport(),
            (top, 0),
            "count={count} tail={tail} reply={key:?}"
        );
        let mut frame = rv_view::Frame::new(80, 24);
        view.render(&editor, &mut frame);
        assert_eq!(
            frame.cursor(),
            Some((0, row)),
            "count={count} tail={tail} reply={key:?}"
        );
    }
}

#[test]
fn acknowledging_a_short_read_page_keeps_the_unredrawn_body_rows() {
    let body = (1..=40)
        .map(|line| format!("L{line:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut editor = Editor::with_text(body).with_ex_handler(Rc::new(rv_ex::Executor));
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    let mut view = Renderer::default();
    let mut frame = rv_view::Frame::new(80, 24);
    view.prepare_interactive(&mut editor);
    view.render(&editor, &mut frame);

    let effects = editor.execute_ex("1,2p | 1r other | 2p");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    let effects = editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            readonly: false,
            meta: Some(FileMeta {
                modified: None,
                len: 6,
            }),
            text: "Added".into(),
            options: FileOptions::default(),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert!(effects.is_empty(), "{effects:?}");
    assert!(editor.history_output().is_some());
    view.prepare_interactive(&mut editor);
    view.render(&editor, &mut frame);
    assert!(editor.handle(Event::Key(Key::Enter)).is_empty());
    view.prepare_interactive(&mut editor);
    view.render(&editor, &mut frame);
    let cell = frame.cell(2, 3).expect("body cell");
    assert_eq!(cell.text, "4");

    assert!(editor.handle(Event::Key(Key::Char('\x0c'))).is_empty());
    view.prepare_interactive(&mut editor);
    view.render(&editor, &mut frame);
    let cell = frame.cell(2, 3).expect("redrawn body cell");
    assert_eq!(cell.text, "3");
}
