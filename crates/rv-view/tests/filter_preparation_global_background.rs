use rv_engine::{Editor, Effect, Event, FilterPreparationError, Key, OptionValue};
use rv_view::{Frame, Renderer};
fn row(frame: &Frame, line: u16) -> String {
    (0..80)
        .map(|col| frame.cell(col, line).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .into()
}
#[test]
fn an_interrupted_global_preserves_the_original_visible_body_until_acknowledgement() {
    struct Filter;
    impl rv_engine::ExHandler for Filter {
        fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
            assert_eq!(command, "%!cat");
            editor.execute_filter_os("cat".as_ref(), 0..editor.buffer().line_count())
        }
    }
    for readonly in [false, true] {
        let mut editor = Editor::with_text(
            (0..40)
                .map(|n| format!("L{n:02}"))
                .collect::<Vec<_>>()
                .join("\n"),
        )
        .with_ex_handler(std::rc::Rc::new(Filter));
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        editor
            .set_option("ro", OptionValue::Bool(readonly))
            .unwrap();
        let mut renderer = Renderer::default();
        editor.handle(Event::Key(Key::Char('G')));
        renderer.prepare_interactive(&mut editor);
        let mut frame = Frame::new(80, 24);
        renderer.render(&editor, &mut frame);
        assert_eq!(row(&frame, 22), "L39");
        let mut effects = editor
            .execute_global(0..40, "^L", false, false, "%!cat")
            .unwrap();
        for _ in 0..16 {
            if effects
                .iter()
                .any(|effect| matches!(effect, Effect::PrepareFilter { .. }))
            {
                break;
            }
            effects = editor.handle(Event::ContinueInput);
        }
        let [Effect::PrepareFilter { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        let id = *request;
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
        assert_eq!(row(&frame, 22), "L39");
        editor.handle(Event::FilterPreparationInterrupted {request:id,error:FilterPreparationError {
            error:rv_core::IoError("\"input\" Interrupted\nWARNING: Original file may be lost or damaged\ndon't quit the editor until the file is successfully written!\n\n".into()),input_attempted:true
        }});
        for _ in 0..16 {
            if !editor.global_is_active() {
                break;
            }
            editor.handle(Event::ContinueInput);
        }
        assert!(!editor.global_is_active());
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
        assert_eq!(row(&frame, 18), "L39");
        assert_eq!(
            row(&frame, 23),
            "Interrupt: Press ENTER or type command to continue"
        );
        editor.handle(Event::Key(Key::Enter));
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
        assert_eq!(row(&frame, 0), "L00");
        assert_eq!(editor.buffer().undo_sequence(), 0);
    }
}
