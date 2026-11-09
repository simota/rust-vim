use rv_engine::{Editor, Effect, Event, Key};
use rv_view::{Frame, Renderer};

#[test]
fn preparing_input_keeps_the_command_echo_with_cursor_at_the_start_of_its_row() {
    struct Filter;
    impl rv_engine::ExHandler for Filter {
        fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
            let mode = if command == "write !cat" {
                rv_engine::ShellIoMode::Write
            } else {
                assert_eq!(command, "%!cat");
                rv_engine::ShellIoMode::Replace
            };
            editor.execute_shell_io_os("cat".as_ref(), 0..3, mode, None)
        }
    }
    for command in ["%!cat", "write !cat"] {
        let mut editor = Editor::with_text("abcdef\nnext\nlast".into())
            .with_ex_handler(std::rc::Rc::new(Filter));
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        editor.handle(Event::Key(Key::Char(':')));
        for c in command.chars() {
            editor.handle(Event::Key(Key::Char(c)));
        }
        let effects = editor.handle(Event::Key(Key::Enter));
        assert!(
            effects
                .iter()
                .any(|e| matches!(e, Effect::PrepareFilter { .. }))
        );
        let mut frame = Frame::new(80, 24);
        Renderer::default().render(&editor, &mut frame);
        assert_eq!(frame.cursor(), Some((0, 23)), "{command}");
        let footer: String = (0..80)
            .map(|c| frame.cell(c, 23).unwrap().text.as_str())
            .collect();
        assert_eq!(footer.trim_end(), format!(":{command}"));
    }
}
