use rv_core::{FileMeta, SavedMeta};
use rv_engine::{Editor, Effect, Event, FileCommand, Key, Mode, OptionValue, RequestId};

fn keys(editor: &mut Editor, input: &str) -> Vec<Effect> {
    let mut effects = Vec::new();
    for key in input.chars() {
        effects.extend(editor.handle(Event::Key(Key::Char(key))));
    }
    effects
}
fn warning(effects: Vec<Effect>) -> RequestId {
    effects
        .into_iter()
        .find_map(|effect| match effect {
            Effect::WarnReadonly { request } => Some(request),
            _ => None,
        })
        .expect("readonly warning")
}
fn save(editor: &mut Editor) {
    let effects = editor
        .execute_file_command(FileCommand::Write {
            path: Some("saved".into()),
            force: false,
            quit: false,
        })
        .unwrap();
    let Effect::SaveFile {
        request, snapshot, ..
    } = &effects[0]
    else {
        panic!("save")
    };
    editor.handle(Event::FileSaved {
        request: *request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            version: snapshot.version(),
            meta: FileMeta {
                modified: None,
                len: snapshot.len_bytes() as u64 + 1,
            },
        }),
    });
    assert!(!editor.is_modified());
}
#[test]
fn interrupted_undo_applies_the_native_count_before_flushing_queued_input() {
    for (command, expected, sequence) in [
        ("u", "cdef\nnext", 2),
        ("2u", "bcdef\nnext", 1),
        ("9u", "abcdef\nnext", 0),
    ] {
        let mut editor = Editor::with_text("abcdef\nnext".into());
        keys(&mut editor, "xxx");
        save(&mut editor);
        editor.set_option("ro", OptionValue::Bool(true)).unwrap();
        let request = warning(keys(&mut editor, command));
        keys(&mut editor, "xxx");
        assert_eq!(editor.buffer().text(), "def\nnext");
        assert_eq!(editor.buffer().undo_sequence(), 3);
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: true,
        });
        assert_eq!(editor.buffer().text(), expected, "{command}");
        assert_eq!(editor.buffer().undo_sequence(), sequence);
        assert_eq!(editor.buffer().latest_undo_sequence(), 3);
        assert!(editor.is_modified());
        assert_eq!(editor.mode(), Mode::Normal);
        assert_eq!(editor.queued_keys().count(), 0);
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: false,
        });
        assert_eq!(editor.buffer().text(), expected);
    }
}
#[test]
fn interrupted_redo_applies_the_native_count_from_the_saved_oldest_state() {
    for (command, expected, sequence) in [
        ("\x12", "bcdef\nnext", 1),
        ("2\x12", "cdef\nnext", 2),
        ("9\x12", "def\nnext", 3),
    ] {
        let mut editor = Editor::with_text("abcdef\nnext".into());
        keys(&mut editor, "xxx3u");
        save(&mut editor);
        editor.set_option("ro", OptionValue::Bool(true)).unwrap();
        let request = warning(keys(&mut editor, command));
        assert_eq!(editor.buffer().text(), "abcdef\nnext");
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: true,
        });
        assert_eq!(editor.buffer().text(), expected, "{command:?}");
        assert_eq!(editor.buffer().undo_sequence(), sequence);
        assert_eq!(editor.buffer().latest_undo_sequence(), 3);
        assert!(editor.is_modified());
        assert_eq!(editor.mode(), Mode::Normal);
        assert_eq!(editor.queued_keys().count(), 0);
    }
}

#[test]
fn earlier_interruption_only_applies_the_first_parent_step() {
    let mut editor = Editor::with_text("abcdef\nnext".into());
    keys(&mut editor, "xxx");
    save(&mut editor);
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    let request = warning(keys(&mut editor, "9g-"));
    assert_eq!(editor.buffer().text(), "def\nnext");
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    assert_eq!(editor.buffer().text(), "cdef\nnext");
    assert_eq!(editor.buffer().undo_sequence(), 2);
    assert_eq!(editor.buffer().latest_undo_sequence(), 3);
    assert!(editor.is_modified());
    assert_eq!(editor.queued_keys().count(), 0);
}

#[test]
fn later_interruption_does_not_redo_into_a_child() {
    let mut editor = Editor::with_text("abcdef\nnext".into());
    keys(&mut editor, "xxx3u");
    save(&mut editor);
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    let request = warning(keys(&mut editor, "2g+"));
    assert_eq!(editor.buffer().text(), "abcdef\nnext");
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    assert_eq!(editor.buffer().text(), "abcdef\nnext");
    assert_eq!(editor.buffer().undo_sequence(), 0);
    assert_eq!(editor.buffer().latest_undo_sequence(), 3);
    assert!(!editor.is_modified());
    assert!(
        !keys(&mut editor, "x")
            .iter()
            .any(|e| matches!(e, Effect::WarnReadonly { .. }))
    );
    assert_eq!(editor.buffer().text(), "bcdef\nnext");
}

#[test]
fn later_interruption_can_undo_when_the_target_is_on_another_branch() {
    let mut editor = Editor::with_text("abcdef\nnext".into());
    keys(&mut editor, "xxxuux");
    save(&mut editor);
    keys(&mut editor, "2g-");
    save(&mut editor);
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    let request = warning(keys(&mut editor, "2g+"));
    assert_eq!(editor.buffer().text(), "cdef\nnext");
    assert_eq!(editor.buffer().undo_sequence(), 2);
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    assert_eq!(editor.buffer().text(), "bcdef\nnext");
    assert_eq!(editor.buffer().undo_sequence(), 1);
    assert_eq!(editor.buffer().latest_undo_sequence(), 4);
    assert!(editor.is_modified());
}
