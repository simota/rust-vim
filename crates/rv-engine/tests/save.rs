use rv_core::{FileMeta, FileOptions, IoError, Loaded, SavedMeta};
use rv_engine::{Editor, Effect, Event, Key};
fn keys(editor: &mut Editor, keys: &str) -> Vec<Effect> {
    let mut effects = Vec::new();
    for c in keys.chars() {
        effects.extend(editor.handle(Event::Key(match c {
            '\n' => Key::Enter,
            '\u{1b}' => Key::Escape,
            c => Key::Char(c),
        })));
    }
    effects
}
fn editor() -> Editor {
    let mut editor = Editor::default();
    let Effect::LoadFile { request, .. } = editor.open_file("test.txt".into()).remove(0) else {
        panic!();
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            recovery: None,
            text: "old".into(),
            options: FileOptions::default(),
            roundtrip_warning: false,
            meta: None,
        }),
    });
    editor
}
#[test]
fn write_captures_snapshot_and_saved_event_clears_only_saved_version() {
    let mut editor = editor();
    keys(&mut editor, "iX\u{1b}");
    assert!(editor.is_modified());
    let Effect::SaveFile {
        request,
        snapshot,
        options,
        ..
    } = keys(&mut editor, ":w\n").remove(0)
    else {
        panic!();
    };
    assert_eq!(snapshot.text(), "Xold");
    assert!(!options.force);
    keys(&mut editor, "iY\u{1b}");
    editor.handle(Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            meta: FileMeta {
                modified: None,
                len: 5,
            },
            version: snapshot.version(),
        }),
    });
    assert!(editor.is_modified());
}
#[test]
fn write_quit_waits_for_success_and_failure_keeps_dirty_buffer() {
    let mut editor = editor();
    keys(&mut editor, "iX\u{1b}");
    assert!(keys(&mut editor, ":q\n").is_empty());
    let Effect::SaveFile { request, .. } = keys(&mut editor, ":wq\n").remove(0) else {
        panic!();
    };
    assert!(
        editor
            .handle(Event::FileSaved {
                request,
                result: Err(IoError("failed".into()))
            })
            .is_empty()
    );
    assert!(editor.is_modified());
    let Effect::SaveFile {
        request, snapshot, ..
    } = keys(&mut editor, ":wq\n").remove(0)
    else {
        panic!();
    };
    assert_eq!(
        editor.handle(Event::FileSaved {
            request,
            result: Ok(SavedMeta {
                meta: FileMeta {
                    modified: None,
                    len: 5
                },
                version: snapshot.version()
            })
        }),
        vec![Effect::Quit]
    );
}
#[test]
fn unnamed_write_requires_name_and_force_is_explicit() {
    let mut editor = Editor::default();
    assert!(keys(&mut editor, ":w\n").is_empty());
    let Effect::SaveFile { path, options, .. } = keys(&mut editor, ":w! new file.txt\n").remove(0)
    else {
        panic!();
    };
    assert_eq!(path.to_str(), Some("new file.txt"));
    assert!(options.force);
}

#[test]
fn writing_a_copy_keeps_original_name_and_modified_flag() {
    let mut editor = editor();
    keys(&mut editor, "iX\u{1b}");
    let Effect::SaveFile {
        request, snapshot, ..
    } = keys(&mut editor, ":w copy.txt\n").remove(0)
    else {
        panic!();
    };
    editor.handle(Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            meta: FileMeta {
                modified: None,
                len: 5,
            },
            version: snapshot.version(),
        }),
    });
    assert_eq!(editor.file_state().unwrap().path.to_str(), Some("test.txt"));
    assert!(editor.is_modified());
}

#[test]
fn write_quit_does_not_quit_after_newer_edits_or_stale_completion() {
    let mut editor = editor();
    let Effect::SaveFile {
        request, snapshot, ..
    } = keys(&mut editor, ":wq\n").remove(0)
    else {
        panic!();
    };
    keys(&mut editor, "iX\u{1b}");
    let saved = SavedMeta {
        meta: FileMeta {
            modified: None,
            len: 4,
        },
        version: snapshot.version(),
    };
    assert!(
        editor
            .handle(Event::FileSaved {
                request: rv_engine::RequestId(request.0 + 1),
                result: Ok(saved.clone())
            })
            .is_empty()
    );
    assert!(
        editor
            .handle(Event::FileSaved {
                request,
                result: Ok(saved)
            })
            .is_empty()
    );
    assert!(editor.is_modified());
}

#[test]
fn untouched_new_empty_buffer_does_not_write_a_spurious_newline() {
    let mut editor = Editor::default();
    let Effect::SaveFile {
        options, snapshot, ..
    } = keys(&mut editor, ":w new.txt\n").remove(0)
    else {
        panic!();
    };
    assert_eq!(snapshot.text(), "");
    assert!(!options.format.endofline);
}
