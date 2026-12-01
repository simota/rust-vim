use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, FileCommand, Key, RequestId};
use rv_ex::Executor;
use std::{
    path::Path,
    rc::Rc,
    time::{Duration, UNIX_EPOCH},
};

fn meta(len: u64, touched: u64) -> FileMeta {
    FileMeta {
        len,
        modified: Some(UNIX_EPOCH + Duration::from_secs(touched)),
    }
}

fn editor() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    let effects = editor.open_file("original".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            text: "original content".into(),
            options: FileOptions::default(),
            readonly: false,
            recovery: None,
            roundtrip_warning: false,
            meta: Some(meta(16, 0)),
        }),
    });
    editor.clear_message();
    editor
}

fn check(editor: &mut Editor) -> RequestId {
    let events = editor.handle(Event::FocusGained);
    let [Effect::StatFile { request, path }] = events.as_slice() else {
        panic!("{events:?}")
    };
    assert_eq!(path, Path::new("original"));
    *request
}

#[test]
fn shared_windows_issue_one_request_and_unchanged_metadata_is_quiet() {
    let mut editor = editor();
    editor.execute_ex("split");
    let request = check(&mut editor);
    assert!(
        editor
            .handle(Event::FileStat {
                request,
                result: Ok(Some(meta(16, 0)))
            })
            .is_empty()
    );
    assert!(editor.presentation_message().is_none());
    assert_eq!(editor.buffer().text(), "original content");
}

#[test]
fn stale_results_do_not_replace_current_warning_or_the_save_baseline() {
    let mut editor = editor();
    let stale = check(&mut editor);
    let latest = check(&mut editor);
    editor.handle(Event::FileStat {
        request: stale,
        result: Ok(None),
    });
    assert!(editor.presentation_message().is_none());
    editor.handle(Event::Key(Key::Char('x')));
    editor.handle(Event::FileStat {
        request: latest,
        result: Ok(Some(meta(31, 2))),
    });
    assert!(editor.presentation_message().unwrap().contains("W12:"));
    editor.handle(Event::Key(Key::Char('o')));
    let effects = editor
        .execute_file_command(FileCommand::Write {
            path: None,
            force: false,
            quit: false,
        })
        .unwrap();
    let [Effect::SaveFile { options, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(options.expected, Some(meta(16, 0)));
    assert_eq!(editor.buffer().text(), "riginal content");
}

#[test]
fn focus_detects_deleted_file_without_unloading_the_buffer() {
    let mut editor = editor();
    let request = check(&mut editor);
    editor.handle(Event::FileStat {
        request,
        result: Ok(None),
    });
    assert!(editor.presentation_message().unwrap().contains("E211:"));
    assert_eq!(editor.buffer().text(), "original content");
}

fn load_response(editor: &mut Editor, effects: Vec<Effect>, text: &str, metadata: FileMeta) {
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            text: text.into(),
            options: FileOptions::default(),
            readonly: false,
            recovery: None,
            roundtrip_warning: false,
            meta: Some(metadata),
        }),
    });
}

#[test]
fn accepting_reload_updates_the_inactive_buffer_without_changing_the_active_window() {
    let mut editor = editor();
    let original = editor
        .window(editor.active_window_id())
        .unwrap()
        .buffer_id();
    let target_load = editor.execute_ex("split second");
    load_response(&mut editor, target_load, "second content", meta(14, 0));
    let focused = editor.active_window_id();
    let events = editor.handle(Event::FocusGained);
    assert_eq!(events.len(), 2);
    let original_request = events
        .iter()
        .find_map(|effect| match effect {
            Effect::StatFile { request, path } if path == Path::new("original") => Some(*request),
            _ => None,
        })
        .unwrap();
    let result = editor.handle(Event::FileStat {
        request: original_request,
        result: Ok(Some(meta(17, 2))),
    });
    assert!(result.is_empty());
    assert!(editor.presentation_message().unwrap().contains("W11:"));
    let reload = editor.handle(Event::Key(Key::Char('l')));
    load_response(&mut editor, reload, "changed external", meta(17, 2));
    assert_eq!(editor.active_window_id(), focused);
    assert_eq!(editor.buffer().text(), "second content");
    assert_eq!(
        editor.buffer_by_id(original).unwrap().text(),
        "changed external"
    );
}

#[test]
fn autoread_reloads_an_unmodified_buffer_after_focus_returns() {
    let mut editor = editor();
    editor.execute_ex("set autoread");
    let request = check(&mut editor);
    let reload = editor.handle(Event::FileStat {
        request,
        result: Ok(Some(meta(17, 2))),
    });
    load_response(&mut editor, reload, "changed external", meta(17, 2));
    assert_eq!(editor.buffer().text(), "changed external");
    assert!(!editor.is_modified());
}

#[test]
fn autoread_preserves_an_edit_made_before_the_disk_response_arrives() {
    let mut editor = editor();
    editor.execute_ex("set autoread");
    let request = check(&mut editor);
    let reload = editor.handle(Event::FileStat {
        request,
        result: Ok(Some(meta(17, 2))),
    });
    editor.shift_lines_ex(0, 0, false, 1).unwrap();
    let edited = editor.buffer().text();
    assert!(editor.is_modified());
    load_response(&mut editor, reload, "changed external", meta(17, 2));
    assert_eq!(editor.buffer().text(), edited);
    assert!(editor.is_modified());
    let request = check(&mut editor);
    editor.handle(Event::FileStat {
        request,
        result: Ok(Some(meta(17, 2))),
    });
    assert!(editor.file_change_warning().unwrap().contains("W12:"));
}

#[test]
fn autoread_completion_after_closing_its_tab_keeps_the_remaining_buffer() {
    let mut editor = editor();
    editor.execute_ex("set autoread | tabnew");
    let focused = editor.active_window_id();
    let request = check(&mut editor);
    let reload = editor.handle(Event::FileStat {
        request,
        result: Ok(Some(meta(17, 2))),
    });
    editor.close_tab_at(0, false).unwrap();
    load_response(&mut editor, reload, "changed external", meta(17, 2));
    assert_eq!(editor.active_window_id(), focused);
    assert!(editor.buffer().is_empty_buffer());
    assert!(!editor.command_is_pending());
}

#[test]
fn autoread_uses_the_surviving_view_when_a_shared_buffer_loses_its_original_tab() {
    let mut editor = editor();
    editor.execute_ex("set autoread | split | wincmd T");
    let survivor = editor.active_window_id();
    editor.select_tab(0).unwrap();
    let request = check(&mut editor);
    let reload = editor.handle(Event::FileStat {
        request,
        result: Ok(Some(meta(17, 2))),
    });
    editor.close_tab_at(0, false).unwrap();
    load_response(&mut editor, reload, "changed external", meta(17, 2));
    assert_eq!(editor.active_window_id(), survivor);
    assert_eq!(editor.buffer().text(), "changed external");
    assert!(!editor.is_modified());
}

#[test]
fn interrupt_closes_the_external_change_prompt_without_editing() {
    let mut editor = editor();
    let request = check(&mut editor);
    editor.handle(Event::FileStat {
        request,
        result: Ok(Some(meta(18, 3))),
    });
    assert!(editor.file_change_warning().is_some());
    assert!(editor.handle(Event::Interrupt).is_empty());
    assert!(editor.file_change_warning().is_none());
    assert_eq!(editor.buffer().text(), "original content");
}

#[test]
fn either_length_or_mtime_is_enough_to_detect_an_external_change() {
    for observed in [meta(17, 0), meta(16, 2)] {
        let mut editor = editor();
        let request = check(&mut editor);
        editor.handle(Event::FileStat {
            request,
            result: Ok(Some(observed)),
        });
        assert!(editor.file_change_warning().unwrap().contains("W11:"));
    }
}
