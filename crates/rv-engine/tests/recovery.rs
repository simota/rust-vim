use rv_core::{FileMeta, FileOptions, IoError, Loaded, RecoveryInfo, SavedMeta};
use rv_engine::{Editor, Effect, Event, Key};
fn command(editor: &mut Editor, text: &str) -> Vec<Effect> {
    let mut effects = Vec::new();
    for c in text.chars() {
        effects.extend(editor.handle(Event::Key(match c {
            '\n' => Key::Enter,
            '\u{1b}' => Key::Escape,
            c => Key::Char(c),
        })));
    }
    effects
}
fn pending() -> Editor {
    let mut editor = Editor::default();
    let Effect::LoadFile { request, .. } = editor.open_file("file".into()).remove(0) else {
        panic!()
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            text: "original".into(),
            options: FileOptions::default(),
            roundtrip_warning: true,
            meta: Some(FileMeta {
                modified: None,
                len: 2,
            }),
            recovery: Some(RecoveryInfo {
                backup: "backup".into(),
                expected: FileMeta {
                    modified: None,
                    len: 2,
                },
            }),
        }),
    });
    editor
}
#[test]
fn recovery_requires_explicit_command_and_does_not_clean_newer_edits() {
    let mut editor = pending();
    assert!(editor.is_modified());
    assert!(editor.message().unwrap().contains(":recover"));
    assert!(command(&mut editor, ":q\n:w!\n").is_empty());
    assert!(editor.file_state().unwrap().recovery.is_some());
    command(&mut editor, "iX\u{1b}");
    let Effect::RecoverFile {
        request,
        version,
        recovery,
        ..
    } = command(&mut editor, ":recover\n").remove(0)
    else {
        panic!()
    };
    assert_eq!(version, 0);
    assert_eq!(recovery.backup.to_str(), Some("backup"));
    editor.handle(Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            meta: FileMeta {
                modified: None,
                len: 9,
            },
            version,
        }),
    });
    assert!(editor.is_modified());
    assert_eq!(editor.buffer().text(), "Xoriginal");
    assert!(editor.file_state().unwrap().recovery.is_none());
    assert!(editor.file_state().unwrap().roundtrip_warning);
}
#[test]
fn a_failed_recovery_keeps_the_pending_source_and_a_successful_one_can_quit() {
    let mut editor = pending();
    let Effect::RecoverFile { request, .. } = command(&mut editor, ":recover\n").remove(0) else {
        panic!()
    };
    editor.handle(Event::FileSaved {
        request,
        result: Err(IoError("external change".into())),
    });
    assert!(editor.is_modified());
    assert!(editor.file_state().unwrap().recovery.is_some());
    let Effect::RecoverFile {
        request, version, ..
    } = command(&mut editor, ":recover\n").remove(0)
    else {
        panic!()
    };
    editor.handle(Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            meta: FileMeta {
                modified: None,
                len: 9,
            },
            version,
        }),
    });
    assert!(!editor.is_modified());
    assert_eq!(command(&mut editor, ":q\n"), vec![Effect::Quit]);
}

#[test]
fn editing_dismisses_a_file_message_so_the_cursor_returns_to_the_buffer() {
    let mut editor = pending();
    assert!(editor.message().is_some());
    command(&mut editor, "iX");
    assert_eq!(editor.message(), None);
    assert_eq!(editor.cursor(), (0, 1));
}
