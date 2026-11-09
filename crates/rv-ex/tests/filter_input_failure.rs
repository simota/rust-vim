use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, FilterPreparationError, Key};
use std::rc::Rc;
#[test]
fn an_attempted_input_write_consumes_the_read_marker_even_on_failure() {
    for input_attempted in [true, false] {
        let mut e =
            Editor::with_text("base\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = e.execute_ex("1read source");
        let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        e.handle(Event::FileLoaded {
            request: *request,
            result: Ok(Loaded {
                readonly: false,
                text: "tail".into(),
                options: FileOptions {
                    endofline: false,
                    ..Default::default()
                },
                meta: Some(FileMeta {
                    modified: None,
                    len: 4,
                }),
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        e.execute_ex("set bin");
        let effects = e.execute_ex("2write !cat");
        let [Effect::PrepareFilter { request, filter }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        assert!(
            matches!(filter.as_ref(), Effect::RunFilter { shell_io, .. } if shell_io.no_eol_at_end)
        );
        let effects = e.handle(Event::FilterPrepared {
            request: *request,
            result: Err(FilterPreparationError {
                error: rv_core::IoError("input preparation failed".into()),
                input_attempted,
            }),
        });
        assert!(effects.is_empty());
        if e.history_output().is_some() {
            e.handle(Event::Key(Key::Enter));
        }
        let effects = e.execute_ex("2write ++bin copy");
        let [Effect::SaveFile { options, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        assert_eq!(options.format.endofline, input_attempted);
        assert_eq!(e.buffer().text(), "base\ntail\nlast");
    }
}
