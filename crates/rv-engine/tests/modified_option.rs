use rv_core::{FileMeta, FileOptions, IoError, Loaded, RecoveryInfo, SavedMeta};
use rv_engine::{Editor, Effect, Event, FileCommand, Key, OptionTarget, OptionValue, RequestId};

fn editor(recovery: bool) -> Editor {
    let mut editor = Editor::default();
    let effects = editor.open_file("body".into());
    let request = effects
        .iter()
        .find_map(|e| match e {
            Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. } => {
                Some(*request)
            }
            _ => None,
        })
        .unwrap();
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            text: "AB".into(),
            options: FileOptions::default(),
            readonly: false,
            roundtrip_warning: false,
            meta: Some(FileMeta {
                modified: None,
                len: 3,
            }),
            recovery: recovery.then(|| RecoveryInfo {
                backup: "backup".into(),
                expected: FileMeta {
                    modified: None,
                    len: 3,
                },
            }),
        }),
    });
    editor
}
fn keys(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(if c == '\x1b' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
}
fn flag(editor: &mut Editor, value: bool) {
    editor.set_option("mod", OptionValue::Bool(value)).unwrap();
}
fn write(editor: &mut Editor, copy: bool) -> (RequestId, u64) {
    let effects = editor
        .execute_file_command(FileCommand::Write {
            path: copy.then(|| "out".into()),
            force: false,
            quit: false,
        })
        .unwrap();
    effects
        .iter()
        .find_map(|e| match e {
            Effect::SaveFile {
                request, snapshot, ..
            } => Some((*request, snapshot.version())),
            _ => None,
        })
        .unwrap()
}
fn saved(editor: &mut Editor, request: RequestId, version: u64) {
    editor.handle(Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            version,
            report: None,
            new_file: false,
            meta: FileMeta {
                modified: None,
                len: 3,
            },
        }),
    });
}

#[test]
fn local_modified_is_dynamic_and_global_updates_do_not_touch_the_buffer() {
    let mut e = editor(false);
    e.set_option_with_target("mod", OptionValue::Bool(true), OptionTarget::Global)
        .unwrap();
    assert_eq!(e.option("modified"), Some(&OptionValue::Bool(false)));
    assert!(!e.is_modified());
    let version = e.buffer().version();
    flag(&mut e, true);
    assert!(e.is_modified());
    assert_eq!(e.buffer().version(), version);
    flag(&mut e, false);
    keys(&mut e, "A1\x1b");
    assert_eq!(e.option("mod"), Some(&OptionValue::Bool(true)));
    assert_eq!(e.global_option("mod"), Some(&OptionValue::Bool(false)));
    flag(&mut e, false);
    keys(&mut e, "u");
    assert!(!e.is_modified());
    keys(&mut e, "\x12");
    assert!(!e.is_modified());
    e.set_option_with_target("mod", OptionValue::Bool(true), OptionTarget::Global)
        .unwrap();
    e.execute_empty_file(true).unwrap();
    assert!(!e.is_modified());
    assert_eq!(e.global_option("mod"), Some(&OptionValue::Bool(true)));
}

#[test]
fn clearing_modified_checkpoints_current_file_option_values() {
    let mut e = editor(false);
    e.set_option("ff", OptionValue::Str("dos".into())).unwrap();
    assert!(e.is_modified());
    flag(&mut e, false);
    assert!(!e.is_modified());
    e.set_option("ff", OptionValue::Str("unix".into())).unwrap();
    assert!(e.is_modified());
    e.set_option("ff", OptionValue::Str("dos".into())).unwrap();
    assert!(!e.is_modified());
}

#[test]
fn a_save_response_preserves_a_later_clear_and_its_metadata_baseline() {
    let mut e = editor(false);
    let (request, version) = write(&mut e, false);
    keys(&mut e, "A1\x1b");
    e.set_option("ff", OptionValue::Str("dos".into())).unwrap();
    flag(&mut e, false);
    e.set_option("ff", OptionValue::Str("mac".into())).unwrap();
    saved(&mut e, request, version);
    assert!(e.is_modified());
    e.set_option("ff", OptionValue::Str("dos".into())).unwrap();
    assert!(!e.is_modified());
    assert_eq!(e.buffer().text(), "AB1");
}

#[test]
fn a_save_response_preserves_a_repeated_force_that_follows_the_request() {
    let mut e = editor(false);
    flag(&mut e, true);
    let (request, version) = write(&mut e, false);
    flag(&mut e, true);
    saved(&mut e, request, version);
    assert!(e.is_modified());
    assert!(
        e.execute_file_command(FileCommand::Quit { force: false })
            .is_err()
    );
}

#[test]
fn edits_after_a_later_clear_stay_dirty_after_the_save_response() {
    let mut e = editor(false);
    let (request, version) = write(&mut e, false);
    keys(&mut e, "A1\x1b");
    flag(&mut e, false);
    keys(&mut e, "A2\x1b");
    saved(&mut e, request, version);
    assert!(e.is_modified());
    keys(&mut e, "u");
    assert_eq!(e.buffer().text(), "AB1");
    assert!(!e.is_modified());
}

#[test]
fn a_failed_save_does_not_undo_a_manual_clear() {
    let mut e = editor(false);
    let (request, _) = write(&mut e, false);
    keys(&mut e, "A1\x1b");
    flag(&mut e, false);
    e.handle(Event::FileSaved {
        request,
        result: Err(IoError("failed write".into())),
    });
    assert!(!e.is_modified());
    assert_eq!(e.buffer().text(), "AB1");
}

#[test]
fn clearing_recovered_content_does_not_remove_its_write_guard() {
    let mut e = editor(true);
    assert!(e.is_modified());
    flag(&mut e, false);
    assert!(!e.is_modified());
    assert!(e.file_state().unwrap().recovery.is_some());
    let error = e
        .execute_file_command(FileCommand::Write {
            path: None,
            force: true,
            quit: false,
        })
        .unwrap_err();
    assert!(error.contains(":recover"));
    assert_eq!(
        e.execute_file_command(FileCommand::Quit { force: false })
            .unwrap(),
        vec![Effect::Quit]
    );
}

#[test]
fn a_bulk_flag_reset_clears_recovery_modified_without_removing_its_write_guard() {
    let mut e = editor(true);
    e.reset_modified_option_with_target(OptionTarget::Global);
    assert!(e.is_modified());
    e.reset_modified_option_with_target(OptionTarget::Local);
    assert!(!e.is_modified());
    assert!(e.file_state().unwrap().recovery.is_some());
    assert!(
        e.execute_file_command(FileCommand::Write {
            path: None,
            force: true,
            quit: false,
        })
        .unwrap_err()
        .contains(":recover")
    );
    assert_eq!(
        e.execute_file_command(FileCommand::Quit { force: false })
            .unwrap(),
        vec![Effect::Quit]
    );
}

#[test]
fn undo_recovers_the_original_dirty_flag_of_recovered_content() {
    let mut e = editor(true);
    keys(&mut e, "A1\x1b");
    flag(&mut e, false);
    assert!(!e.is_modified());
    keys(&mut e, "u");
    assert!(e.is_modified());
    keys(&mut e, "\x12");
    assert!(!e.is_modified());
}

#[test]
fn recovery_completion_preserves_newer_flags_without_counting_an_ordinary_save() {
    for clear in [false, true] {
        let mut e = editor(true);
        let effects = e.execute_file_command(FileCommand::Recover).unwrap();
        let (request, version) = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::RecoverFile {
                    request, version, ..
                } => Some((*request, *version)),
                _ => None,
            })
            .unwrap();
        keys(&mut e, "A1\x1b");
        if clear {
            flag(&mut e, false);
        }
        saved(&mut e, request, version);
        assert!(e.file_state().unwrap().recovery.is_none());
        assert_eq!(e.is_modified(), !clear);
        assert_eq!(e.buffer().latest_undo_save_number(), 0);
        keys(&mut e, "u");
        assert!(!e.is_modified());
        keys(&mut e, "\x12");
        assert_eq!(e.is_modified(), !clear);
    }
}

#[test]
fn writing_a_copy_does_not_replace_the_current_manual_baseline() {
    let mut e = editor(false);
    keys(&mut e, "A1\x1b");
    flag(&mut e, false);
    let (request, version) = write(&mut e, true);
    saved(&mut e, request, version);
    assert!(!e.is_modified());
    assert_eq!(e.buffer().latest_undo_save_number(), 0);
    keys(&mut e, "u");
    assert!(!e.is_modified());
}

#[test]
fn format_changes_on_an_unwritten_empty_named_file_do_not_mark_it_modified() {
    for (name, value) in [
        ("ff", OptionValue::Str("dos".into())),
        ("fenc", OptionValue::Str("latin1".into())),
        ("eol", OptionValue::Bool(false)),
    ] {
        let mut e = Editor::default();
        let effects = e.open_file("missing".into());
        let request = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. } => {
                    Some(*request)
                }
                _ => None,
            })
            .unwrap();
        e.handle(Event::FileLoaded {
            request,
            result: Ok(Loaded {
                text: "".into(),
                options: FileOptions::default(),
                readonly: false,
                recovery: None,
                meta: None,
                roundtrip_warning: false,
            }),
        });
        e.set_option(name, value).unwrap();
        assert!(!e.is_modified(), "{name}");
        keys(&mut e, "iX\x1b");
        flag(&mut e, false);
        let replacement = match name {
            "ff" => OptionValue::Str("unix".into()),
            "fenc" => OptionValue::Str("utf-8".into()),
            _ => OptionValue::Bool(true),
        };
        e.set_option(name, replacement).unwrap();
        assert!(e.is_modified(), "{name} after text insertion");
    }
}
