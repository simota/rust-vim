use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key};
use rv_view::{Frame, Renderer};
fn startup() -> Editor {
    let mut editor = Editor::default();
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    let Effect::LoadFile { request, .. } = editor.open_startup_file("source".into(), None)[0]
    else {
        panic!("load")
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            text: "abcdef\nlast".into(),
            options: FileOptions::default(),
            readonly: false,
            recovery: None,
            roundtrip_warning: false,
            meta: Some(FileMeta {
                len: 12,
                modified: None,
            }),
        }),
    });
    editor
}
fn draw(renderer: &mut Renderer, editor: &mut Editor) -> String {
    renderer.prepare_interactive(editor);
    let mut frame = Frame::new(80, 24);
    renderer.render(editor, &mut frame);
    (0..80)
        .map(|x| frame.cell(x, 23).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .into()
}
#[test]
fn finishing_a_recording_discards_file_info_even_if_no_intermediate_frame_was_drawn() {
    for intermediate in [false, true] {
        let mut editor = startup();
        let mut renderer = Renderer::default();
        assert_eq!(draw(&mut renderer, &mut editor), "\"source\" 2L, 12B");
        for ch in "qalq0".chars() {
            editor.handle(Event::Key(Key::Char(ch)));
            if intermediate {
                draw(&mut renderer, &mut editor);
            }
        }
        assert_eq!(editor.buffer().text(), "abcdef\nlast");
        assert_eq!(editor.cursor(), (0, 0));
        assert!(editor.recording_register().is_none());
        assert_eq!(
            draw(&mut renderer, &mut editor),
            "",
            "intermediate={intermediate}"
        );
        assert_eq!(draw(&mut renderer, &mut editor), "");
    }
}
#[test]
fn ordinary_same_line_motion_retains_the_initial_file_info() {
    let mut editor = startup();
    let mut renderer = Renderer::default();
    assert_eq!(draw(&mut renderer, &mut editor), "\"source\" 2L, 12B");
    editor.handle(Event::Key(Key::Char('l')));
    assert_eq!(draw(&mut renderer, &mut editor), "\"source\" 2L, 12B");
}
