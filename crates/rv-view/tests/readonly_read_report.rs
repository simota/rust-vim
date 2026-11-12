use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, FileCommand, Key};
use rv_view::{Frame, Renderer};
fn loaded() -> Loaded {
    Loaded {
        readonly: true,
        text: "abcdef\nnext\nlast".into(),
        options: FileOptions::default(),
        meta: Some(FileMeta {
            modified: None,
            len: 17,
        }),
        recovery: None,
        roundtrip_warning: false,
    }
}
fn editor() -> (Editor, rv_engine::RequestId) {
    let mut e = Editor::default();
    let effects = e.open_file("source".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(loaded()),
    });
    let effects = e
        .execute_file_command(FileCommand::Read {
            path: Some("source".into()),
            after: 1,
        })
        .unwrap();
    let [Effect::WarnReadonly { request }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let request = *request;
    e.defer_ex_after_readonly(
        request,
        String::new().into(),
        Some("E54: Unmatched \\(".into()),
    )
    .unwrap();
    (e, request)
}
fn row(frame: &Frame, line: u16) -> String {
    (0..80)
        .map(|col| frame.cell(col, line).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .to_owned()
}
#[test]
fn readonly_read_keeps_the_diagnostic_before_the_warning_and_interrupt_prompt() {
    let (mut e, request) = editor();
    let mut frame = Frame::new(80, 24);
    let mut renderer = Renderer::default();
    renderer.render(&e, &mut frame);
    assert_eq!(row(&frame, 22), "E54: Unmatched \\(");
    assert_eq!(row(&frame, 23), rv_engine::READONLY_WARNING);
    e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    renderer.render(&e, &mut frame);
    assert_eq!(row(&frame, 21), "E54: Unmatched \\(");
    assert_eq!(row(&frame, 22), rv_engine::READONLY_WARNING);
    assert_eq!(
        row(&frame, 23),
        "Interrupt: Press ENTER or type command to continue"
    );
    e.handle(Event::Key(Key::Enter));
    renderer.render(&e, &mut frame);
    assert_eq!(row(&frame, 0), "abcdef");
    assert_eq!(row(&frame, 23), "");
}
#[test]
fn readonly_read_completion_reports_the_file_without_repeating_the_warning() {
    let (mut e, request) = editor();
    let effects = e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(loaded()),
    });
    let mut frame = Frame::new(80, 24);
    let mut renderer = Renderer::default();
    renderer.render(&e, &mut frame);
    assert_eq!(row(&frame, 21), "E54: Unmatched \\(");
    assert_eq!(row(&frame, 22), "\"source\" [readonly] 3L, 17B");
    assert_eq!(row(&frame, 23), "Press ENTER or type command to continue");
    assert_eq!(e.presentation_buffer().text(), "abcdef\nnext\nlast");
    e.handle(Event::Key(Key::Enter));
    renderer.render(&e, &mut frame);
    assert_eq!(row(&frame, 0), "abcdef");
    assert_eq!(e.buffer().text(), "abcdef\nabcdef\nnext\nlast\nnext\nlast");
}

#[test]
fn stale_readonly_warning_cannot_keep_the_previous_file_report_visible() {
    let (mut e, warning) = editor();
    let effects = e.open_file("other".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let mut other = loaded();
    other.text = "other text".into();
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(other),
    });
    e.handle(Event::ReadonlyWarningDone {
        request: warning,
        interrupted: false,
    });
    let mut frame = Frame::new(80, 24);
    Renderer::default().render(&e, &mut frame);
    assert_eq!(row(&frame, 0), "other text");
    assert_eq!(row(&frame, 22), "~");
    assert_eq!(row(&frame, 23), "");
}
