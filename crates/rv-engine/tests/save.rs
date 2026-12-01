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
            readonly: false,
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
            report: None,
            new_file: false,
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
                report: None,
                new_file: false,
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
fn write_quit_closes_its_original_window_after_focus_changes() {
    for target_already_closed in [false, true] {
        let mut editor = editor();
        let sibling = editor.active_window_id();
        let target = editor
            .split_window(rv_engine::SplitDirection::Horizontal, None)
            .unwrap();
        let Effect::SaveFile {
            request, snapshot, ..
        } = keys(&mut editor, ":wq\n").remove(0)
        else {
            panic!("expected save request");
        };
        if target_already_closed {
            assert!(editor.close_window(false).unwrap().is_empty());
        } else {
            editor.focus_window(rv_engine::WindowFocus::Previous, None);
        }
        assert_eq!(editor.active_window_id(), sibling);
        let effects = editor.handle(Event::FileSaved {
            request,
            result: Ok(SavedMeta {
                report: None,
                new_file: false,
                meta: FileMeta {
                    modified: None,
                    len: 4,
                },
                version: snapshot.version(),
            }),
        });
        assert!(effects.is_empty());
        assert_eq!(editor.active_window_id(), sibling);
        assert!(editor.window(target).is_none());
    }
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
            report: None,
            new_file: false,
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
        report: None,
        new_file: false,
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

fn complete_successful_save(editor: &mut Editor, effects: Vec<Effect>) {
    let Effect::SaveFile {
        request, snapshot, ..
    } = effects.into_iter().next().unwrap()
    else {
        panic!("save effect");
    };
    editor.handle(Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            meta: FileMeta {
                modified: None,
                len: snapshot.text().len() as u64,
            },
            version: snapshot.version(),
        }),
    });
}

#[test]
fn successful_saves_record_the_captured_history_after_more_input() {
    let mut editor = editor();
    keys(&mut editor, "iX\u{1b}");
    let captured = editor.buffer().undo_sequence();
    let effects = keys(&mut editor, ":w\n");
    keys(&mut editor, "iY\u{1b}");
    assert_ne!(editor.buffer().undo_sequence(), captured);
    complete_successful_save(&mut editor, effects);
    assert_eq!(editor.buffer().latest_undo_save_number(), 1);
    assert_eq!(editor.buffer().undo_save_number(), 1);
    assert!(editor.is_modified());
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().undo_sequence(), captured);
    assert_eq!(editor.buffer().undo_save_number(), 1);
    assert!(!editor.is_modified());
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().undo_save_number(), 0);
}

#[test]
fn repeated_whole_saves_count_without_creating_history() {
    let mut editor = editor();
    for count in 1..=2 {
        let effects = keys(&mut editor, ":w\n");
        complete_successful_save(&mut editor, effects);
        assert_eq!(editor.buffer().latest_undo_save_number(), count);
        assert_eq!(editor.buffer().undo_save_number(), count);
        assert_eq!(editor.buffer().undo_sequence(), 0);
    }
}

#[test]
fn partial_and_alternate_saves_do_not_increment_history_write_numbers() {
    for alternate in [false, true] {
        let mut editor = editor();
        keys(&mut editor, "oother\u{1b}");
        let command = if alternate {
            rv_engine::FileCommand::Write {
                path: Some("other.txt".into()),
                force: true,
                quit: false,
            }
        } else {
            rv_engine::FileCommand::WriteRange {
                path: None,
                force: true,
                quit: false,
                lines: 0..1,
            }
        };
        let effects = editor.execute_file_command(command).unwrap();
        complete_successful_save(&mut editor, effects);
        assert_eq!(editor.buffer().latest_undo_save_number(), 0);
        assert_eq!(editor.buffer().undo_save_number(), 0);
        assert!(editor.is_modified());
    }
}

#[test]
fn failed_saves_do_not_record_history_write_numbers() {
    let mut editor = editor();
    keys(&mut editor, "iX\u{1b}");
    let Effect::SaveFile { request, .. } = keys(&mut editor, ":w\n").remove(0) else {
        panic!("save effect");
    };
    editor.handle(Event::FileSaved {
        request,
        result: Err(IoError("injected".into())),
    });
    assert_eq!(editor.buffer().latest_undo_save_number(), 0);
    assert_eq!(editor.buffer().undo_save_number(), 0);
    assert!(editor.is_modified());
}
