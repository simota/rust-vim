use rv_engine::{Editor, Effect, Event, Key};
use std::rc::Rc;

#[test]
fn a_wrapped_command_keeps_the_read_report_before_its_output() {
    for (tail, expected) in [("3p", "Added"), ("set report?", "  report=2")] {
        let mut editor = Editor::with_text("First\n  Second\nThird".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        let command = format!(":{}2r first | {tail}", " ".repeat(85));
        for c in command.chars() {
            assert!(editor.handle(Event::Key(Key::Char(c))).is_empty());
        }
        let effects = editor.handle(Event::Key(Key::Enter));
        let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!(editor.wrapped_file_read_scroll(), 1);
        let effects = editor.handle(Event::FileLoaded {
            request: *request,
            result: Ok(rv_core::Loaded {
                text: "Added".into(),
                readonly: false,
                meta: Some(rv_core::FileMeta {
                    modified: None,
                    len: 6,
                }),
                options: rv_core::FileOptions::default(),
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        assert!(effects.is_empty(), "{effects:?}");
        let output = editor
            .history_output()
            .expect("combined wrapped command output");
        assert_eq!(output.raw_lines(), ["\"first\" 1L, 6B", expected]);
    }
}
