use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event};
use std::rc::Rc;

#[test]
fn file_read_into_the_initial_empty_buffer_preserves_the_existing_line() {
    for command in [
        "read source",
        "read ++edit source",
        "0read source",
        "0read ++edit source",
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = editor.execute_ex(command);
        let request = match &effects[..] {
            [Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. }] => {
                *request
            }
            _ => panic!("{effects:?}"),
        };
        editor.handle(Event::FileLoadedConfigured {
            request,
            result: Ok(Loaded {
                readonly: false,
                text: "ASCII".into(),
                options: FileOptions {
                    endofline: false,
                    ..FileOptions::default()
                },
                recovery: None,
                roundtrip_warning: false,
                meta: Some(FileMeta {
                    modified: None,
                    len: 5,
                }),
            }),
            empty_buffer: false,
        });
        let before = command.starts_with('0');
        assert_eq!(
            editor.buffer().text(),
            if before { "ASCII\n" } else { "\nASCII" },
            "{command}"
        );
        assert_eq!(editor.cursor().0, usize::from(!before), "{command}");
        assert!(editor.is_modified());
        editor.execute_ex("undo");
        assert_eq!(editor.buffer().text(), "", "{command}");
        assert!(editor.buffer().is_empty_buffer(), "{command}");
    }
}
