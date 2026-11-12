use rv_core::{FileMeta, Loaded};
use rv_engine::{Editor, Effect, Event, FileCommand};

#[test]
fn ordinary_read_reports_source_bytes_without_moving_to_the_footer() {
    let mut editor = Editor::with_text("old".into());
    let effects = editor
        .execute_file_command(FileCommand::Read {
            path: Some("other".into()),
            after: 1,
        })
        .unwrap();
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            text: "inserted".into(),
            readonly: false,
            options: Default::default(),
            recovery: None,
            roundtrip_warning: false,
            meta: Some(FileMeta {
                len: 9,
                modified: None,
            }),
        }),
    });
    assert_eq!(editor.buffer().text(), "old\ninserted");
    assert_eq!(editor.cursor(), (1, 0));
    assert_eq!(editor.message(), Some("\"other\" 1L, 9B"));
    assert!(editor.message_keeps_text_cursor());
}

#[test]
fn inserting_before_existing_lines_does_not_keep_the_file_report() {
    let mut editor = Editor::with_text("first\nlast".into());
    let effects = editor
        .execute_file_command(FileCommand::Read {
            path: Some("other".into()),
            after: 1,
        })
        .unwrap();
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            text: "inserted".into(),
            readonly: false,
            options: Default::default(),
            recovery: None,
            roundtrip_warning: false,
            meta: Some(FileMeta {
                len: 9,
                modified: None,
            }),
        }),
    });
    assert_eq!(editor.buffer().text(), "first\ninserted\nlast");
    assert!(editor.message().is_none());
}
