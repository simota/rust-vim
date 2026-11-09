use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use rv_view::{Frame, Renderer};
fn row(frame: &Frame, line: u16) -> String {
    (0..80)
        .map(|col| frame.cell(col, line).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .to_owned()
}
#[test]
fn input_creation_failure_reports_both_errors_and_requires_one_acknowledgement() {
    for readonly in [false, true] {
        let mut e = Editor::with_text("abcdef\nnext\nlast".into());
        e.set_option("ro", OptionValue::Bool(readonly)).unwrap();
        let effects = e.execute_filter_os("cat".as_ref(), 0..1).unwrap();
        let error = Err(rv_core::IoError(
            "\"input\" E212: Can't open file for writing\nE482: Can't create file input".into(),
        ));
        match effects.as_slice() {
            [Effect::PrepareFilter { request, .. }] => {
                e.handle(Event::FilterPrepared {
                    request: *request,
                    result: error.map_err(|error| rv_engine::FilterPreparationError {
                        error,
                        input_attempted: true,
                    }),
                });
            }
            [Effect::RunFilter { request, .. }] => {
                e.handle(Event::FilterDone {
                    request: *request,
                    result: error.map(|()| unreachable!()),
                });
            }
            _ => panic!("{effects:?}"),
        }
        let mut frame = Frame::new(80, 24);
        let mut renderer = Renderer::default();
        renderer.render(&e, &mut frame);
        assert_eq!(
            row(&frame, 21),
            "\"input\" E212: Can't open file for writing"
        );
        assert_eq!(row(&frame, 22), "E482: Can't create file input");
        assert_eq!(row(&frame, 23), "Press ENTER or type command to continue");
        assert_eq!(e.buffer().undo_sequence(), 0);
        e.handle(Event::Key(Key::Enter));
        renderer.prepare(&mut e);
        renderer.render(&e, &mut frame);
        assert_eq!(row(&frame, 0), "abcdef");
        assert_eq!(row(&frame, 23), "");
        assert!(!e.command_is_pending());
    }
}
