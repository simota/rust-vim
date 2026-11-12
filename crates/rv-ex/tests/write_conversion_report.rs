use rv_core::{FileMeta, SavedMeta, WriteConversion, WriteReport};
use rv_engine::{Editor, Effect, Event, Key};
use std::rc::Rc;
#[test]
fn saved_conversion_metadata_controls_the_report_without_changing_actual_file_length() {
    for (codec, force, conversion, flag, actual) in [
        (
            "latin1",
            false,
            WriteConversion::Converted,
            "[converted]",
            16,
        ),
        (
            "not-a-codec",
            true,
            WriteConversion::NotConverted,
            "[NOT converted]",
            17,
        ),
    ] {
        let mut e =
            Editor::with_text("alpha\ncafé\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        for ch in format!(
            ":3,1write{} ++enc={codec} other",
            if force { "!" } else { "" }
        )
        .chars()
        {
            e.handle(Event::Key(Key::Char(ch)));
        }
        e.handle(Event::Key(Key::Enter));
        let effects = e.handle(Event::Key(Key::Char('y')));
        let (request, version) = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::SaveFile {
                    request, snapshot, ..
                } => Some((*request, snapshot.version())),
                _ => None,
            })
            .expect("save");
        e.handle(Event::FileSaved {
            request,
            result: Ok(SavedMeta {
                new_file: true,
                meta: FileMeta {
                    modified: None,
                    len: actual,
                },
                version,
                report: Some(WriteReport {
                    conversion,
                    bytes: 17,
                }),
            }),
        });
        let report = format!("\"other\" {flag}[New] 3L, 17B written");
        assert_eq!(e.message(), Some(report.as_str()));
        assert_eq!(e.file_state().unwrap().meta.as_ref().unwrap().len, actual);
        assert_eq!(e.buffer().text(), "alpha\ncafé\nlast");
    }
}
