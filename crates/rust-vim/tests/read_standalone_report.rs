use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key};
use rv_view::Renderer;
use std::rc::Rc;

#[test]
fn reads_keep_the_file_report_when_no_terminal_scroll_is_needed() {
    for (address, line, count, number, keep) in [
        (1, "A00", 19, false, false),
        (1, "A00", 20, false, true),
        (1, &"x".repeat(85), 9, false, false),
        (1, &"x".repeat(85), 10, false, true),
        (1, "A00", 0, false, true),
        (1, "A00", 1, true, true),
    ] {
        let mut editor = Editor::with_text("First\nSecond\nThird".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        if number {
            assert!(editor.execute_ex("set number").is_empty());
        }
        let mut view = Renderer::default();
        view.prepare_interactive(&mut editor);
        for c in format!(":{address}read other").chars() {
            assert!(editor.handle(Event::Key(Key::Char(c))).is_empty());
        }
        let effects = editor.handle(Event::Key(Key::Enter));
        let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let text = vec![line; count].join("\n");
        let bytes = count * (line.len() + 1);
        let effects = editor.handle(Event::FileLoaded {
            request: *request,
            result: Ok(Loaded {
                readonly: false,
                meta: Some(FileMeta {
                    modified: None,
                    len: bytes as u64,
                }),
                text: text.into(),
                options: FileOptions::default(),
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        assert!(effects.is_empty(), "{effects:?}");
        view.prepare_interactive(&mut editor);
        assert_eq!(
            editor.presentation_message(),
            keep.then(|| format!("\"other\" {count}L, {bytes}B"))
                .as_deref(),
            "row={address} count={count} width={}",
            line.len()
        );
    }
}
