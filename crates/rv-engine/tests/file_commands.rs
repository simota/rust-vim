use rv_core::{
    Encoding, FileFormat, FileMeta, FileOptions, IoError, Loaded, RecoveryInfo, SavedMeta,
};
use rv_engine::{Editor, Effect, Event, FileCommand, Key, RequestId};

fn write(path: Option<&str>, force: bool, quit: bool) -> FileCommand {
    FileCommand::Write {
        path: path.map(Into::into),
        force,
        quit,
    }
}
fn loaded(warning: bool, recovery: Option<RecoveryInfo>) -> Editor {
    let mut editor = Editor::default();
    let Effect::LoadFile { request, .. } = editor.open_file("original.txt".into()).remove(0) else {
        panic!()
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            text: "old".into(),
            options: FileOptions {
                encoding: Encoding::Cp932,
                format: FileFormat::Dos,
                endofline: false,
                bom: false,
            },
            roundtrip_warning: warning,
            meta: Some(FileMeta {
                modified: None,
                len: 3,
            }),
            recovery,
        }),
    });
    editor
}
fn edit(editor: &mut Editor) {
    for key in [Key::Char('i'), Key::Char('X'), Key::Escape] {
        editor.handle(Event::Key(key));
    }
}
fn saved(version: u64) -> SavedMeta {
    SavedMeta {
        report: None,
        new_file: false,
        version,
        meta: FileMeta {
            modified: None,
            len: 4,
        },
    }
}

#[test]
fn structured_write_preserves_snapshot_format_metadata_and_force() {
    let mut editor = loaded(false, None);
    edit(&mut editor);
    let effects = editor
        .execute_file_command(write(None, true, false))
        .unwrap();
    let [
        Effect::SaveFile {
            path,
            snapshot,
            options,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!()
    };
    assert_eq!(path.to_str(), Some("original.txt"));
    assert_eq!(snapshot.text(), "Xold");
    assert_eq!(options.format.encoding, Encoding::Cp932);
    assert_eq!(options.format.format, FileFormat::Dos);
    assert!(!options.format.endofline);
    assert_eq!(options.expected.as_ref().unwrap().len, 3);
    assert!(options.force);
    assert!(editor.is_modified());
}

#[test]
fn unnamed_failure_does_not_reserve_a_save_and_exact_paths_are_not_trimmed() {
    let mut editor = Editor::default();
    assert!(
        editor
            .execute_file_command(write(None, false, false))
            .is_err()
    );
    let effects = editor
        .execute_file_command(write(Some("new file "), false, false))
        .unwrap();
    let [
        Effect::SaveFile {
            path,
            options,
            request,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!()
    };
    assert_eq!(path.to_str(), Some("new file "));
    assert_eq!(*request, RequestId(1));
    assert!(!options.format.endofline);
}

#[test]
fn dirty_quit_is_an_error_until_force_is_explicit() {
    let mut editor = loaded(false, None);
    edit(&mut editor);
    assert!(
        editor
            .execute_file_command(FileCommand::Quit { force: false })
            .is_err()
    );
    assert_eq!(
        editor
            .execute_file_command(FileCommand::Quit { force: true })
            .unwrap(),
        vec![Effect::Quit]
    );
}

#[test]
fn roundtrip_warning_requires_force_without_losing_the_original_metadata() {
    let mut editor = loaded(true, None);
    assert!(
        editor
            .execute_file_command(write(None, false, false))
            .is_err()
    );
    let effects = editor
        .execute_file_command(write(None, true, false))
        .unwrap();
    let [Effect::SaveFile { options, .. }] = effects.as_slice() else {
        panic!()
    };
    assert!(options.roundtrip_warning && options.force);
    assert_eq!(options.expected.as_ref().unwrap().len, 3);
}

#[test]
fn pending_save_rejects_a_second_write_and_ignores_stale_completion() {
    let mut editor = loaded(false, None);
    edit(&mut editor);
    let effects = editor
        .execute_file_command(write(None, false, true))
        .unwrap();
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!()
    };
    assert!(
        editor
            .execute_file_command(write(None, false, false))
            .is_err()
    );
    assert!(
        editor
            .handle(Event::FileSaved {
                request: RequestId(request.0 + 1),
                result: Ok(saved(snapshot.version()))
            })
            .is_empty()
    );
    assert!(editor.is_modified());
    assert_eq!(
        editor.handle(Event::FileSaved {
            request: *request,
            result: Ok(saved(snapshot.version()))
        }),
        vec![Effect::Quit]
    );
    assert!(!editor.is_modified());
}

#[test]
fn a_failed_save_keeps_dirty_content_and_allows_retry_with_a_new_request() {
    let mut editor = loaded(false, None);
    edit(&mut editor);
    let effects = editor
        .execute_file_command(write(None, false, true))
        .unwrap();
    let [Effect::SaveFile { request, .. }] = effects.as_slice() else {
        panic!()
    };
    assert!(
        editor
            .handle(Event::FileSaved {
                request: *request,
                result: Err(IoError("disk full".into()))
            })
            .is_empty()
    );
    assert_eq!(editor.buffer().text(), "Xold");
    assert!(editor.is_modified());
    let retry = editor
        .execute_file_command(write(None, false, false))
        .unwrap();
    let [Effect::SaveFile { request: retry, .. }] = retry.as_slice() else {
        panic!()
    };
    assert_ne!(retry, request);
}

#[test]
fn recovery_is_explicit_and_forced_write_cannot_skip_it() {
    let recovery = RecoveryInfo {
        backup: "backup".into(),
        expected: FileMeta {
            modified: None,
            len: 3,
        },
    };
    let mut editor = loaded(true, Some(recovery.clone()));
    assert!(
        editor
            .execute_file_command(write(None, true, false))
            .is_err()
    );
    let effects = editor.execute_file_command(FileCommand::Recover).unwrap();
    let [
        Effect::RecoverFile {
            path,
            recovery: actual,
            version,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!()
    };
    assert_eq!(path.to_str(), Some("original.txt"));
    assert_eq!(actual, &recovery);
    assert_eq!(*version, 0);
    assert!(
        Editor::default()
            .execute_file_command(FileCommand::Recover)
            .is_err()
    );
}
