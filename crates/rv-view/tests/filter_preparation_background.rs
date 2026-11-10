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
fn an_interrupted_preparation_keeps_the_precommand_view_until_acknowledgement() {
    for readonly in [false, true] {
        let mut editor = Editor::with_text(
            (0..40)
                .map(|n| format!("L{n:02}"))
                .collect::<Vec<_>>()
                .join("\n"),
        );
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        editor
            .set_option("ro", OptionValue::Bool(readonly))
            .unwrap();
        editor.handle(Event::Key(Key::Char('G')));
        editor.set_viewport(17, 0);
        let mut renderer = Renderer::default();
        let mut before = Frame::new(80, 24);
        renderer.prepare(&mut editor);
        renderer.render(&editor, &mut before);
        assert_eq!(row(&before, 22), "L39");
        let effects = editor.execute_filter_os("cat".as_ref(), 0..40).unwrap();
        let [Effect::PrepareFilter { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        let id = *request;
        let mut during = Frame::new(80, 24);
        renderer.prepare(&mut editor);
        renderer.render(&editor, &mut during);
        for line in 0..23 {
            assert_eq!(row(&during, line), row(&before, line), "during row {line}");
        }
        editor.handle(Event::FilterPreparationInterrupted {request:id,error:FilterPreparationError {
            error:rv_core::IoError("\"input\" Interrupted\nWARNING: Original file may be lost or damaged\ndon't quit the editor until the file is successfully written!\n\n".into()),input_attempted:true
        }});
        renderer.prepare(&mut editor);
        renderer.render(&editor, &mut during);
        assert_eq!(row(&during, 18), "L39");
        assert_eq!(
            row(&during, 23),
            "Interrupt: Press ENTER or type command to continue"
        );
        editor.handle(Event::Key(Key::Enter));
        renderer.prepare(&mut editor);
        renderer.render(&editor, &mut during);
        assert_eq!(row(&during, 0), "L00");
        assert_eq!(during.cursor(), Some((0, 0)));
    }
}
