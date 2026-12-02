use rv_core::{FileFormat, FileMeta, FileOptions, IoError, Loaded, SavedMeta};
use rv_engine::{
    CommandLineCompletion, Editor, Effect, Event, ExHandler, Key, OptionValue, RequestId,
    ScriptContext, ScriptEdit, ScriptEvent, ScriptHook,
};
use rv_ex::Executor;
use std::{path::Path, rc::Rc};

fn load(editor: &mut Editor, effects: Vec<Effect>, path: &str) -> Vec<Effect> {
    let [
        Effect::LoadFile {
            request,
            path: actual,
        },
    ] = effects.as_slice()
    else {
        panic!("expected a load, got {effects:?}");
    };
    assert_eq!(actual, Path::new(path));
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            text: "one\n  two\nthree".into(),
            options: FileOptions::default(),
            readonly: false,
            meta: Some(FileMeta {
                modified: None,
                len: path.len() as u64,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    })
}

fn new_editor() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    let effects = editor.open_file("first".into());
    load(&mut editor, effects, "first");
    editor
}

fn modify(editor: &mut Editor, key: char) {
    for key in [Key::Char('i'), Key::Char(key), Key::Escape] {
        editor.handle(Event::Key(key));
    }
    assert!(editor.is_modified());
}

fn dirty_buffers() -> Editor {
    let mut editor = new_editor();
    modify(&mut editor, 'A');
    editor.execute_ex("setlocal ff=dos noeol");
    editor.execute_ex("badd clean");
    editor.execute_ex("set hidden");
    let effects = editor.execute_ex("edit second");
    load(&mut editor, effects, "second");
    modify(&mut editor, 'B');
    editor
}

fn save_request(effects: &[Effect], target: &str, prefix: &str) -> (RequestId, u64) {
    let [
        Effect::SaveFile {
            request,
            path,
            snapshot,
            ..
        },
    ] = effects
    else {
        panic!("expected a save, got {effects:?}");
    };
    assert_eq!(path, Path::new(target));
    assert!(snapshot.text().starts_with(prefix));
    (*request, snapshot.version())
}

fn saved(editor: &mut Editor, (request, version): (RequestId, u64)) -> Vec<Effect> {
    editor.handle(Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            meta: FileMeta {
                modified: None,
                len: 16,
            },
            version,
        }),
    })
}

fn with_arguments() -> Editor {
    let mut editor = new_editor();
    editor.set_startup_arguments(vec!["first".into(), "second".into(), "first".into()]);
    editor.add_buffer("second".into());
    editor
}

#[test]
fn arguments_keep_launch_order_and_independent_window_positions() {
    let mut editor = with_arguments();
    editor.execute_ex("badd unrelated");
    editor.execute_ex("args");
    assert_eq!(
        editor.history_output().unwrap().lines(),
        ["[first]", " second ", " first "]
    );
    editor.handle(Event::Key(Key::Enter));

    let original = editor.active_window_id();
    editor.execute_ex("split");
    let effects = editor.execute_ex("2next | set number");
    assert!(effects.is_empty(), "duplicate name shares its buffer");
    assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
    assert_eq!(editor.argument_index(), 2);
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
    editor.execute_ex("next");
    assert!(editor.message().unwrap().contains("E165:"));

    editor.execute_ex("wincmd p");
    assert_eq!(editor.active_window_id(), original);
    assert_eq!(editor.argument_index(), 0);
    editor.execute_ex("previous");
    assert!(editor.message().unwrap().contains("E164:"));
    let effects = editor.execute_ex("2argument +2");
    load(&mut editor, effects, "second");
    assert_eq!(editor.argument_index(), 1);
    assert_eq!(editor.cursor(), (1, 2));
    editor.execute_ex("tabnew");
    assert_eq!(editor.argument_index(), 1);
}

#[test]
fn argument_navigation_waits_for_autowrite_and_successful_load() {
    let mut editor = with_arguments();
    modify(&mut editor, 'X');
    assert!(editor.execute_ex("next").is_empty());
    assert!(editor.message().unwrap().contains("E37:"));
    assert_eq!(editor.argument_index(), 0);

    editor.execute_ex("set autowrite");
    let save = save_request(&editor.execute_ex("next | set number"), "first", "X");
    let effects = saved(&mut editor, save);
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("expected a load after saving");
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Err(IoError("unreadable".into())),
    });
    assert_eq!(editor.argument_index(), 0);
    assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));

    let effects = editor.execute_ex("next | set number");
    load(&mut editor, effects, "second");
    assert_eq!(editor.argument_index(), 1);
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
    modify(&mut editor, 'Y');
    editor.execute_ex("set noautowrite");
    let effects = editor.execute_ex("rewind!");
    load(&mut editor, effects, "first");
    assert_eq!(editor.argument_index(), 0);
    assert!(editor.execute_ex("last").is_empty());
    assert_eq!(editor.argument_index(), 2);
    assert!(editor.execute_ex("previous").is_empty());
    assert_eq!(editor.argument_index(), 1);
    assert!(editor.buffer().text().starts_with('Y'));
    assert!(editor.is_modified());
}

#[test]
fn argument_list_changes_preserve_buffer_state_and_each_windows_selection() {
    let mut editor = with_arguments();
    let original = editor.active_window_id();
    editor.execute_ex("split");
    let effects = editor.execute_ex("next");
    load(&mut editor, effects, "second");
    modify(&mut editor, 'X');

    let effects = editor.execute_ex("0argadd 新規\\ file");
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(editor.argument_index(), 2, "{:?}", editor.message());
    assert_eq!(editor.argument_list()[0], Path::new("新規 file"));
    editor.execute_ex("$argadd");
    assert_eq!(editor.argument_list()[4], Path::new("second"));
    assert_eq!(editor.startup_arguments().len(), 3);
    editor.execute_ex("wincmd p");
    assert_eq!(editor.active_window_id(), original);
    assert_eq!(editor.argument_index(), 1);

    editor.execute_ex("1,2argdelete");
    assert_eq!(editor.argument_index(), 0);
    editor.execute_ex("wincmd p");
    assert_eq!(editor.argument_index(), 0);
    assert_eq!(editor.ex_filename('%'), Some(Path::new("second")));
    assert!(editor.is_modified());
    editor.execute_ex("%argdelete");
    assert!(editor.argument_list().is_empty());
    assert_eq!(editor.listed_buffer_numbers(), [1, 2, 3]);
    editor.execute_ex("argadd");
    assert_eq!(editor.argument_list(), [Path::new("second")]);
}

#[test]
fn argument_list_keeps_raw_filenames_and_expansion_in_sync() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let mut editor = new_editor();
    let input = rv_core::ByteText::from_bytes(b"argadd raw\xff");
    assert!(
        Executor
            .execute_text(&mut editor, &input)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        editor.argument_list()[0],
        Path::new(OsStr::from_bytes(b"raw\xff"))
    );
    editor.execute_ex("args");
    assert_eq!(editor.history_output().unwrap().lines(), ["[raw<ff>]"]);
    editor.handle(Event::Key(Key::Enter));
    let effects = editor.execute_ex("read ##");
    assert!(matches!(effects.as_slice(), [Effect::LoadFile { path, .. }]
        if path.as_os_str().as_bytes() == b"raw\xff"));
}

#[test]
fn argument_add_waits_for_filename_resolution_and_preserves_quoted_separators() {
    let mut editor = new_editor();
    let effects = editor.execute_ex("argadd draft* | set number");
    let [
        Effect::ExpandFilename {
            request, pattern, ..
        },
    ] = effects.as_slice()
    else {
        panic!("expected filename expansion, got {effects:?}");
    };
    assert_eq!(pattern, Path::new("draft*"));
    assert!(editor.argument_list().is_empty());
    editor.handle(Event::FilenameResolved {
        request: *request,
        result: Err(IoError("E77: Too many file names".into())),
    });
    assert!(editor.argument_list().is_empty());
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));

    let effects = editor.execute_ex("argadd draft* | set number");
    let [Effect::ExpandFilename { request, .. }] = effects.as_slice() else {
        panic!("expected filename expansion, got {effects:?}");
    };
    assert!(
        editor
            .handle(Event::FilenameResolved {
                request: *request,
                result: Ok("draft.txt".into()),
            })
            .is_empty()
    );
    assert_eq!(editor.argument_list(), [Path::new("draft.txt")]);
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));

    assert!(editor.execute_ex(r"$argadd name\|qall!").is_empty());
    assert_eq!(editor.argument_list()[1], Path::new("name|qall!"));
    assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
}

#[test]
fn sbuffer_completes_and_opens_a_lazy_buffer_without_losing_the_source_edit() {
    let mut editor = new_editor();
    editor.execute_ex("badd second");
    modify(&mut editor, 'X');
    let original = editor.active_window_id();
    let source = editor.ex_filename_buffer('%');
    let CommandLineCompletion::Matches { matches, .. } =
        Executor.complete_command_line(&editor, "sb sec")
    else {
        panic!("expected buffer completion");
    };
    assert_eq!(matches.len(), 1);

    let effects = editor.execute_ex("sbuffer +2 second | set number");
    load(&mut editor, effects, "second");
    assert_eq!(editor.window_areas().len(), 2);
    assert_eq!(editor.ex_filename('%'), Some(Path::new("second")));
    assert_eq!(editor.cursor(), (1, 2));
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));

    assert!(editor.execute_ex("1sbuffer").is_empty());
    assert_eq!(editor.window_areas().len(), 3);
    assert_eq!(editor.ex_filename_buffer('%'), source);
    assert!(editor.is_modified());
    assert!(editor.buffer().text().starts_with('X'));
    assert_ne!(editor.active_window_id(), original);
}

#[test]
fn sbuffer_shares_unnamed_changes_and_rejects_invalid_splits() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    modify(&mut editor, 'X');
    let original = editor.active_window_id();
    let source = editor.ex_filename_buffer('%');
    assert!(editor.execute_ex("sbuffer 99").is_empty());
    assert!(editor.message().unwrap().contains("E86:"));
    assert_eq!(editor.active_window_id(), original);
    assert_eq!(editor.window_areas().len(), 1);

    editor.handle(Event::Resize { cols: 80, rows: 2 });
    assert!(editor.execute_ex("sb").is_empty());
    assert!(editor.message().unwrap().contains("E36:"));
    assert_eq!(editor.window_areas().len(), 1);
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    assert!(editor.execute_ex("sb").is_empty());
    assert_eq!(editor.window_areas().len(), 2);
    assert_eq!(editor.ex_filename_buffer('%'), source);
    modify(&mut editor, 'Y');
    editor.execute_ex("wincmd p");
    assert_eq!(editor.active_window_id(), original);
    assert_eq!(editor.buffer().text(), "YX");
}

#[test]
fn badd_and_balt_keep_dirty_work_and_seek_after_the_lazy_load() {
    let mut editor = new_editor();
    modify(&mut editor, 'A');
    let window = editor.active_window_id();
    let cursor = editor.cursor();
    let contents = editor.buffer().text();
    assert!(
        editor
            .execute_ex("bad +2 未読\\ file | set hidden")
            .is_empty()
    );
    assert_eq!(editor.listed_buffer_numbers(), [1, 2]);
    assert_eq!(
        editor.buffer_name_by_number(2),
        Some(Path::new("未読 file"))
    );
    assert_eq!(editor.ex_filename('#'), None);
    assert!(editor.execute_ex("balt ./未読\\ file").is_empty());
    assert_eq!(editor.listed_buffer_numbers(), [1, 2]);
    assert_eq!(editor.ex_filename('#'), Some(Path::new("未読 file")));
    assert_eq!(editor.active_window_id(), window);
    assert_eq!(editor.cursor(), cursor);
    assert_eq!(editor.buffer().text(), contents);
    assert!(editor.is_modified());

    let effects = editor.execute_ex("buffer #");
    load(&mut editor, effects, "未読 file");
    assert_eq!(editor.cursor(), (1, 2));
    assert_eq!(editor.ex_filename('#'), Some(Path::new("first")));
}

#[test]
fn badd_relists_and_balt_of_the_current_file_keeps_the_alternate() {
    let mut editor = new_editor();
    editor.execute_ex("balt second");
    editor.execute_ex("balt first");
    assert_eq!(editor.ex_filename('#'), Some(Path::new("second")));
    editor.execute_ex("bdelete 2");
    assert_eq!(editor.listed_buffer_numbers(), [1]);
    assert!(editor.execute_ex("badd second").is_empty());
    assert_eq!(editor.listed_buffer_numbers(), [1, 2]);
}

#[test]
fn bdelete_failed_replacement_preserves_the_list_splits_and_edits() {
    let mut editor = new_editor();
    editor.execute_ex("split | balt second");
    modify(&mut editor, 'X');
    let panes = editor.window_areas();
    let active = editor.active_window_id();
    let effects = editor.execute_ex("bd! | set number");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("expected a replacement load, got {effects:?}");
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Err(IoError("replacement read failed".into())),
    });
    assert_eq!(editor.message(), Some("replacement read failed"));
    assert_eq!(editor.listed_buffer_numbers(), [1, 2]);
    assert_eq!(editor.window_areas(), panes);
    assert_eq!(editor.active_window_id(), active);
    assert_eq!(editor.ex_filename('#'), Some(Path::new("second")));
    assert!(editor.buffer().text().starts_with("Xone"));
    assert!(editor.is_modified());
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));

    let retry = editor.execute_ex("bd! | set number");
    load(&mut editor, retry, "second");
    assert_eq!(editor.listed_buffer_numbers(), [2]);
    assert_eq!(editor.window_areas().len(), 1);
    assert_eq!(editor.active_window_id(), active);
    assert_eq!(editor.ex_filename('#'), Some(Path::new("first")));
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
}

#[test]
fn bdelete_interrupt_discards_the_old_response_during_a_retry() {
    for command in ["bd!", "bd! | set number"] {
        let mut editor = new_editor();
        editor.execute_ex("badd second");
        modify(&mut editor, 'X');
        let old = editor.execute_ex(command);
        editor.handle(Event::Interrupt);
        assert!(!editor.command_is_pending(), "{command}");
        let retry = editor.execute_ex("bd! | set hidden");
        load(&mut editor, old, "second");
        assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
        assert!(editor.buffer().text().starts_with("Xone"));
        assert_eq!(editor.listed_buffer_numbers(), [1, 2]);
        assert!(editor.command_is_pending());
        load(&mut editor, retry, "second");
        assert_eq!(editor.ex_filename('%'), Some(Path::new("second")));
        assert_eq!(editor.listed_buffer_numbers(), [2]);
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
        assert_eq!(editor.option("hidden"), Some(&OptionValue::Bool(true)));
    }
}

#[test]
fn interrupt_cancels_a_delete_started_through_the_editor_api() {
    let mut editor = new_editor();
    editor.add_buffer("second".into());
    let original = editor.ex_filename_buffer('%').unwrap();
    let pending = editor.delete_buffer(original, false).unwrap();
    editor.handle(Event::Interrupt);
    assert!(!editor.command_is_pending());
    load(&mut editor, pending, "second");
    assert_eq!(editor.ex_filename_buffer('%'), Some(original));
    assert_eq!(editor.listed_buffer_numbers(), [1, 2]);
}

#[test]
fn bdelete_resets_the_deleted_journal_on_the_matching_reply() {
    let mut editor = new_editor();
    editor.enable_journaling();
    editor.execute_ex("set hidden | badd second");
    modify(&mut editor, 'A');
    let original = editor.ex_filename_buffer('%').unwrap();
    let pending = editor.execute_ex("bd!");
    let effects = load(&mut editor, pending, "second");
    assert_eq!(
        effects
            .iter()
            .filter(|effect| matches!(
                effect, Effect::ResetJournal { buffer } if *buffer == original
            ))
            .count(),
        1
    );
    assert!(
        !editor
            .handle(Event::Resize { cols: 80, rows: 24 })
            .contains(&Effect::ResetJournal { buffer: original })
    );
}

#[test]
fn bdelete_keeps_edits_made_after_the_delete_was_requested() {
    for command in ["bd | set number", "bd! | set number"] {
        let mut editor = new_editor();
        editor.execute_ex("badd second");
        let pending = editor.execute_ex(command);
        editor.shift_lines_ex(0, 0, false, 1).unwrap();
        let edited = editor.buffer().text();
        load(&mut editor, pending, "second");
        assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
        assert_eq!(editor.buffer().text(), edited);
        assert!(editor.is_modified());
        assert_eq!(editor.listed_buffer_numbers(), [1, 2]);
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    }
}

#[test]
fn bdelete_rechecks_unsaved_file_options_after_the_replacement_load() {
    let mut editor = new_editor();
    editor.execute_ex("badd second");
    let pending = editor.execute_ex("bd | set number");
    editor
        .set_option("fileformat", OptionValue::Str("dos".into()))
        .unwrap();
    assert!(editor.is_modified());
    load(&mut editor, pending, "second");
    assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
    assert_eq!(editor.file_options().format, FileFormat::Dos);
    assert!(editor.is_modified());
    assert_eq!(editor.listed_buffer_numbers(), [1, 2]);
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
}

#[test]
fn bdelete_unloads_the_source_before_a_trailing_buffer_command_reopens_it() {
    let mut editor = new_editor();
    editor.execute_ex("set hidden | badd second");
    modify(&mut editor, 'X');
    let pending = editor.execute_ex("bd! | buffer #");
    let reopen = load(&mut editor, pending, "second");
    assert_eq!(editor.ex_filename('%'), Some(Path::new("second")));
    load(&mut editor, reopen, "first");
    assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
    assert_eq!(editor.buffer().text(), "one\n  two\nthree");
    assert!(!editor.is_modified());
    assert_eq!(editor.listed_buffer_numbers(), [1, 2]);
}

#[test]
fn bdelete_rechecks_whether_another_tab_shows_the_source_at_completion() {
    let mut editor = new_editor();
    editor.execute_ex("badd second");
    let active = editor.active_window_id();
    let pending = editor.execute_ex("bd | set number");
    editor
        .split_window(rv_engine::SplitDirection::Horizontal, None)
        .unwrap();
    editor.move_window_to_tab(None, rv_engine::ExSilence::Inherit);
    editor.select_tab(0).unwrap();
    load(&mut editor, pending, "second");
    assert_eq!(editor.active_window_id(), active);
    assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
    assert_eq!(editor.listed_buffer_numbers(), [1, 2]);
    assert_eq!(editor.tab_count(), 2);
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    assert!(editor.execute_ex("bd!").is_empty());
    assert!(editor.message().unwrap().starts_with("E89:"));
}

#[test]
fn a_file_open_cannot_overwrite_another_buffers_newer_edits() {
    let mut editor = new_editor();
    let first = editor.active_window_id();
    let split = editor.execute_ex("split second");
    load(&mut editor, split, "second");
    editor.focus_window(rv_engine::WindowFocus::Previous, None);
    let pending = editor.open_file("second".into());
    editor.focus_window(rv_engine::WindowFocus::Previous, None);
    editor.shift_lines_ex(0, 0, false, 1).unwrap();
    let changed = editor.ex_filename_buffer('%').unwrap();
    let edited = editor.buffer().text();
    editor.focus_window(rv_engine::WindowFocus::Previous, None);
    load(&mut editor, pending, "second");
    assert_eq!(editor.active_window_id(), first);
    assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
    assert_eq!(editor.buffer_by_id(changed).unwrap().text(), edited);
    assert!(!editor.command_is_pending());
}

#[test]
fn edit_reload_keeps_text_changed_after_the_read_started() {
    for command in ["edit | set number", "edit! | set number"] {
        let mut editor = new_editor();
        let pending = editor.execute_ex(command);
        editor.shift_lines_ex(0, 0, false, 1).unwrap();
        let edited = editor.buffer().text();
        load(&mut editor, pending, "first");
        assert_eq!(editor.buffer().text(), edited);
        assert!(editor.is_modified());
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
        assert!(!editor.command_is_pending());
    }
}

#[test]
fn edit_reload_keeps_file_options_changed_after_the_read_started() {
    for command in ["edit | set number", "edit! | set number"] {
        let mut editor = new_editor();
        let pending = editor.execute_ex(command);
        editor
            .set_option("fileformat", OptionValue::Str("dos".into()))
            .unwrap();
        load(&mut editor, pending, "first");
        assert_eq!(editor.file_options().format, FileFormat::Dos);
        assert!(editor.is_modified());
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
        assert!(!editor.command_is_pending());
    }
}

#[test]
fn badd_and_balt_complete_paths_after_the_line_argument() {
    for command in ["badd +2 日", "balt +2 日"] {
        let completion = Executor.complete_command_line(&new_editor(), command);
        let CommandLineCompletion::Files { start, pattern, .. } = completion else {
            panic!("expected filename completion, got {completion:?}");
        };
        assert_eq!(start, command.find('日').unwrap());
        assert_eq!(pattern.as_str(), "日");
    }
}

#[test]
fn invalid_multi_file_commands_do_not_change_buffers_or_start_writes() {
    let mut editor = dirty_buffers();
    let buffers = editor.listed_buffer_numbers();
    for (command, diagnostic) in [
        ("badd", "E471:"),
        ("badd! missing", "E477:"),
        ("1wall", "E481:"),
        ("wall out", "E488:"),
    ] {
        assert!(editor.execute_ex(command).is_empty());
        assert!(
            editor.message().unwrap().starts_with(diagnostic),
            "{command}"
        );
        assert_eq!(editor.listed_buffer_numbers(), buffers);
        assert!(editor.is_modified());
    }
}

#[test]
fn wall_keeps_its_issuing_view_across_the_second_save() {
    let mut editor = dirty_buffers();
    let effects = editor.execute_ex("wall | set number");
    let first = save_request(&effects, "first", "Aone");
    editor
        .split_window(rv_engine::SplitDirection::Horizontal, None)
        .unwrap();
    let effects = saved(&mut editor, first);
    saved(&mut editor, save_request(&effects, "second", "Bone"));
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.execute_ex("qall"), [Effect::Quit]);
}

#[test]
fn wall_saves_dirty_buffers_in_order_using_each_buffers_options() {
    let mut editor = dirty_buffers();
    let window = editor.active_window_id();
    let current = editor.ex_filename_buffer('%');
    let alternate = editor.ex_filename_buffer('#');
    let cursor = editor.cursor();
    let first = editor.execute_ex("wa | set number");
    let request = save_request(&first, "first", "Aone");
    let [Effect::SaveFile { options, .. }] = first.as_slice() else {
        unreachable!()
    };
    assert_eq!(options.format.format, FileFormat::Dos);
    assert!(!options.format.endofline);
    assert_eq!(options.expected.as_ref().unwrap().len, 5);
    let second = saved(&mut editor, request);
    let request = save_request(&second, "second", "Bone");
    let [Effect::SaveFile { options, .. }] = second.as_slice() else {
        unreachable!()
    };
    assert_eq!(options.format.format, FileFormat::Unix);
    assert!(options.format.endofline);
    assert_eq!(options.expected.as_ref().unwrap().len, 6);
    assert!(
        saved(&mut editor, save_request(&first, "first", "Aone")).is_empty(),
        "a late duplicate must not advance the batch"
    );
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    assert!(saved(&mut editor, request).is_empty());
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
    assert_eq!(editor.active_window_id(), window);
    assert_eq!(editor.ex_filename_buffer('%'), current);
    assert_eq!(editor.ex_filename_buffer('#'), alternate);
    assert_eq!(editor.cursor(), cursor);
    assert!(!editor.is_modified());
    assert_eq!(editor.execute_ex("qall"), [Effect::Quit]);
}

#[test]
fn wqall_finishes_other_writes_after_failure_and_only_retries_dirty_buffers() {
    let mut editor = dirty_buffers();
    let first = editor.execute_ex("wqa | set number");
    let (request, _) = save_request(&first, "first", "Aone");
    let second = editor.handle(Event::FileSaved {
        request,
        result: Err(IoError("E212: Can't open file for writing".into())),
    });
    let request = save_request(&second, "second", "Bone");
    assert!(saved(&mut editor, request).is_empty());
    assert!(editor.message().unwrap().contains("E212:"));
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    assert!(!editor.is_modified());
    let retry = editor.execute_ex("xall");
    let request = save_request(&retry, "first", "Aone");
    assert_eq!(saved(&mut editor, request), [Effect::Quit]);
}

#[test]
fn readonly_and_unnamed_buffers_keep_the_editor_open_even_with_silence() {
    let mut editor = dirty_buffers();
    editor.execute_ex("setlocal readonly");
    let writes = editor.execute_ex("silent! wqall | set number");
    let request = save_request(&writes, "first", "Aone");
    assert!(saved(&mut editor, request).is_empty());
    assert!(editor.is_modified());
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));

    editor.execute_ex("enew");
    modify(&mut editor, 'C');
    let writes = editor.execute_ex("wqall! ++ff=mac");
    let request = save_request(&writes, "second", "Bone");
    let [Effect::SaveFile { options, .. }] = writes.as_slice() else {
        unreachable!()
    };
    assert!(options.force);
    assert_eq!(options.format.format, FileFormat::Mac);
    assert!(saved(&mut editor, request).is_empty());
    assert!(editor.message().unwrap().contains("E141:"));
    assert!(editor.is_modified());
}

#[test]
fn interrupted_batch_does_not_start_the_next_save_or_quit() {
    let mut editor = dirty_buffers();
    let writes = editor.execute_ex("wqall | set number");
    let request = save_request(&writes, "first", "Aone");
    editor.handle(Event::Key(Key::Char('\x03')));
    assert!(saved(&mut editor, request).is_empty());
    assert!(editor.is_modified());
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    let next = editor.execute_ex("wall");
    save_request(&next, "second", "Bone");
}

struct StampWrite;

impl ScriptHook for StampWrite {
    fn run(&self, context: ScriptContext<'_>) -> Result<Vec<ScriptEdit>, String> {
        if context.event != ScriptEvent::BufWrite {
            return Ok(Vec::new());
        }
        let name = context.path.unwrap().to_str().unwrap();
        Ok(vec![ScriptEdit {
            range: 0..0,
            text: format!("{name}: "),
        }])
    }
}

#[test]
fn addressed_quit_runs_the_write_hook_in_the_target_windows_context() {
    let mut editor = new_editor().with_script_hook(Rc::new(StampWrite));
    let target = editor.active_window_id();
    modify(&mut editor, 'A');
    let cursor = rv_core::Pos { line: 0, byte: 2 };
    editor.set_cursor(cursor);
    editor.execute_ex("set autowriteall");
    let effects = editor.execute_ex("split second");
    load(&mut editor, effects, "second");
    let foreground = editor.active_window_id();
    let foreground_cursor = editor.cursor();

    let effects = editor.execute_ex("2quit");
    let (request, _) = save_request(&effects, "first", "first: Aone");
    editor.handle(Event::FileSaved {
        request,
        result: Err(IoError("failed".into())),
    });
    assert_eq!(editor.active_window_id(), foreground);
    assert_eq!(editor.cursor(), foreground_cursor);
    assert_eq!(editor.window(target).unwrap().cursor(), cursor);
    assert_eq!(editor.buffer().text(), "one\n  two\nthree");
}

#[test]
fn wall_passes_the_hidden_buffers_snapshot_and_path_to_the_write_hook() {
    let mut editor = dirty_buffers().with_script_hook(Rc::new(StampWrite));
    let first = editor.execute_ex("wall");
    let request = save_request(&first, "first", "first: Aone");
    assert!(editor.buffer().text().starts_with("Bone"));
    let second = saved(&mut editor, request);
    let request = save_request(&second, "second", "second: Bone");
    assert!(saved(&mut editor, request).is_empty());
    assert!(editor.buffer().text().starts_with("second: Bone"));
    assert!(!editor.is_modified());
}

#[test]
fn split_argument_review_preserves_dirty_source_and_uses_the_new_window_index() {
    let mut editor = with_arguments();
    let source = editor.active_window_id();
    modify(&mut editor, 'X');
    let effects = editor.execute_ex("sn +2 | set number");
    load(&mut editor, effects, "second");
    assert_eq!((editor.argument_index(), editor.cursor()), (1, (1, 2)));
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
    editor.execute_ex("sla");
    assert_eq!(editor.argument_index(), 2);
    assert!(editor.is_modified());
    assert_eq!(editor.window_areas().len(), 3);
    editor.execute_ex("snext | set hidden");
    assert!(editor.message().unwrap().contains("E165:"));
    assert_eq!(editor.option("hidden"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.window_areas().len(), 3);
    editor.execute_ex("close | close");
    assert_eq!(editor.active_window_id(), source);
    assert_eq!(editor.argument_index(), 0);
    assert!(editor.buffer().text().starts_with('X'));
}

#[test]
fn split_argument_aliases_resolve_positions_including_repeated_filenames() {
    for (command, expected) in [
        ("3sa", 2),
        ("sa 3", 2),
        ("2sn", 2),
        ("sNext", 1),
        ("spr 2", 0),
        ("sre!", 0),
        ("sfir!", 0),
    ] {
        let mut ed = with_arguments();
        if !matches!(command, "3sa" | "sa 3" | "2sn") {
            ed.execute_ex("last");
        }
        let effects = ed.execute_ex(command);
        if expected == 1 {
            load(&mut ed, effects, "second");
        }
        assert_eq!(ed.window_areas().len(), 2, "{command}");
        assert_eq!(ed.argument_index(), expected, "{command}");
    }
}

#[test]
fn split_buffer_navigation_uses_list_order_and_can_revisit_hidden_edits() {
    let mut ed = dirty_buffers();
    for (command, target) in [
        ("sbf", "first"),
        ("sbl", "second"),
        ("sbr", "first"),
        ("sbn 2", "second"),
        ("2sbp", "first"),
        ("sbN", "second"),
        ("sbm", "first"),
    ] {
        let count = ed.window_areas().len();
        let effects = ed.execute_ex(command);
        assert!(effects.is_empty(), "{command}: {effects:?}");
        assert_eq!(ed.window_areas().len(), count + 1, "{command}");
        assert_eq!(ed.ex_filename('%'), Some(Path::new(target)), "{command}");
    }
}

#[test]
fn invalid_split_targets_and_too_small_windows_preserve_the_original_view() {
    let mut ed = with_arguments();
    let original = ed.active_window_id();
    for (command, code) in [
        ("spr", "E164"),
        ("9sa", "E16"),
        ("sbm", "E84"),
        ("sbnext!", "E477"),
        ("2sbfirst", "E481"),
    ] {
        ed.execute_ex(command);
        assert!(
            ed.message().unwrap().contains(code),
            "{command}: {:?}",
            ed.message()
        );
        assert_eq!(ed.window_areas().len(), 1);
    }
    ed.handle(Event::Resize { cols: 80, rows: 2 });
    ed.execute_ex("snext");
    assert!(ed.message().unwrap().contains("E36:"));
    assert_eq!(ed.active_window_id(), original);
    assert_eq!(ed.argument_index(), 0);
}

#[test]
fn navigation_completes_the_initial_command_at_its_original_offset() {
    let editor = with_arguments();
    for input in [
        "snext +setl",
        "2sargument +setl",
        "sbmodified +setl",
        "bnext +setl",
        "next +setl",
    ] {
        let CommandLineCompletion::Matches { start, matches } =
            Executor.complete_command_line(&editor, input)
        else {
            panic!("expected command completion for {input}");
        };
        assert_eq!(start, input.find("setl").unwrap());
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].as_str(), "setlocal");
    }
}

#[test]
fn failed_split_argument_read_can_retry_without_losing_either_window_position() {
    let mut editor = with_arguments();
    modify(&mut editor, 'X');
    let original = editor.active_window_id();
    let effects = editor.execute_ex("snext | set hidden");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("expected a file read");
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Err(IoError("unreadable".into())),
    });
    assert_eq!(editor.window_areas().len(), 2);
    assert_ne!(editor.active_window_id(), original);
    assert_eq!(editor.argument_index(), 0);
    assert!(editor.buffer().text().starts_with('X'));
    assert_eq!(editor.option("hidden"), Some(&OptionValue::Bool(false)));
    let retry = editor.execute_ex("next");
    load(&mut editor, retry, "second");
    assert_eq!(editor.argument_index(), 1);
    editor.execute_ex("wincmd p");
    assert_eq!(editor.active_window_id(), original);
    assert_eq!(editor.argument_index(), 0);
    assert!(editor.is_modified());
}

#[test]
fn dedupe_preserves_first_spelling_and_redirects_each_window_to_its_file() {
    let mut ed = with_arguments();
    ed.set_working_directory("/project".into());
    ed.execute_ex("$argadd /project/./first | $argadd FIRST");
    let original = ed.active_window_id();
    let effects = ed.execute_ex("snext");
    load(&mut ed, effects, "second");
    ed.execute_ex("sargument 3");
    modify(&mut ed, 'X');
    ed.execute_ex("set fileignorecase | argded | argdedupe");
    assert_eq!(
        ed.argument_list(),
        [Path::new("first"), Path::new("second")]
    );
    assert_eq!(ed.argument_index(), 0);
    assert!(ed.is_modified());
    ed.execute_ex("wincmd p");
    assert_ne!(ed.active_window_id(), original);
    assert_eq!(ed.argument_index(), 1);
    assert_eq!(ed.startup_arguments().len(), 3);
}

#[test]
fn argument_patterns_remove_noncontiguous_names_without_touching_dirty_buffers() {
    let mut ed = with_arguments();
    ed.execute_ex(r"$argadd logs/old.obj | $argadd note\ draft");
    modify(&mut ed, 'X');
    ed.execute_ex(r"argdelete *.obj note\ draft % | set number");
    assert_eq!(ed.argument_list(), [Path::new("second")]);
    assert_eq!(ed.argument_index(), 0);
    assert!(ed.is_modified());
    assert_eq!(ed.ex_filename('%'), Some(Path::new("first")));
    assert_eq!(ed.option("number"), Some(&OptionValue::Bool(true)));
}

#[test]
fn invalid_argument_patterns_leave_the_list_and_command_tail_intact() {
    let mut ed = with_arguments();
    let before = ed.argument_list().to_vec();
    for (cmd, error) in [
        ("argd first missing", "E480"),
        ("argd first {second", "E220"),
        ("2argd first", "E474"),
    ] {
        ed.execute_ex(&format!("{cmd} | set number"));
        assert!(
            ed.message().unwrap().contains(error),
            "{cmd}: {:?}",
            ed.message()
        );
        assert_eq!(ed.argument_list(), before);
        assert_eq!(ed.option("number"), Some(&OptionValue::Bool(false)));
    }
}

#[test]
fn cleanup_remaps_an_argument_switch_awaiting_io() {
    let mut ed = with_arguments();
    let pending = ed.execute_ex("next");
    ed.delete_argument_patterns(&["first".into()]).unwrap();
    load(&mut ed, pending, "second");
    assert_eq!(ed.argument_index(), 0);
    assert_eq!(ed.argument_list(), [Path::new("second")]);
}

#[cfg(unix)]
#[test]
fn argument_cleanup_preserves_raw_names_and_quotes_command_separators() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let mut ed = new_editor();
    let raw = Path::new(OsStr::from_bytes(b"draft\xff"));
    ed.set_startup_arguments(vec![raw.into(), "one|two".into(), raw.into(), "one".into()]);
    ed.execute_ex(r"argdedupe | argdelete one\|two");
    assert_eq!(ed.argument_list(), [raw, Path::new("one")]);
    ed.execute_ex_text(&rv_core::ByteText::from_bytes(b"argdelete draft\xff"));
    assert_eq!(ed.argument_list(), [Path::new("one")]);
}

#[test]
fn dedupe_remaps_an_argument_waiting_for_autowrite() {
    let mut ed = with_arguments();
    ed.execute_ex("0argadd first | set autowrite");
    modify(&mut ed, 'A');
    let save = save_request(&ed.execute_ex("next"), "first", "A");
    ed.deduplicate_arguments();
    let effects = saved(&mut ed, save);
    load(&mut ed, effects, "second");
    assert_eq!(ed.argument_index(), 1);
    assert_eq!(
        ed.argument_list(),
        [Path::new("first"), Path::new("second")]
    );
}

#[test]
fn argument_cleanup_handles_empty_lists_and_overlapping_patterns() {
    let mut ed = with_arguments();
    ed.execute_ex("argdelete {first,second} se?ond | argdedupe");
    assert!(ed.argument_list().is_empty());
    assert_eq!(ed.argument_index(), 0);
    ed.execute_ex("argadd | argdedupe");
    assert_eq!(ed.argument_list(), [Path::new("first")]);
}

#[test]
fn batch_argadd_keeps_order_quoted_names_and_all_window_positions() {
    let mut ed = with_arguments();
    ed.execute_ex("slast");
    ed.execute_ex(r"0argadd A B\ C name\|qall | set number");
    assert_eq!(
        ed.argument_list(),
        ["A", "B C", "name|qall", "first", "second", "first"].map(Path::new)
    );
    assert_eq!(ed.argument_index(), 5);
    ed.execute_ex("wincmd p");
    assert_eq!(ed.argument_index(), 3);
    ed.execute_ex("$argadd ##");
    assert_eq!(ed.argument_list().len(), 12);
    assert_eq!(ed.argument_list()[..6], ed.argument_list()[6..]);
}

#[test]
fn argedit_registers_a_batch_and_enters_only_the_first_at_the_requested_line() {
    let mut ed = with_arguments();
    let effects = ed.execute_ex("0arge +2 draft appendix | set number");
    load(&mut ed, effects, "draft");
    assert_eq!(ed.cursor().0, 1);
    assert_eq!(ed.argument_index(), 0);
    assert_eq!(ed.argument_list()[1], Path::new("appendix"));
    assert_eq!(ed.option("number"), Some(&OptionValue::Bool(true)));
    let effects = ed.execute_ex("snext");
    load(&mut ed, effects, "appendix");
}

#[test]
fn refused_argedit_keeps_the_batch_ready_for_retry_and_retains_changes() {
    let mut ed = new_editor();
    modify(&mut ed, 'X');
    ed.execute_ex("arge draft next | set number");
    assert!(ed.message().unwrap().contains("E37"));
    assert_eq!(ed.argument_list(), ["draft", "next"].map(Path::new));
    assert_eq!(ed.option("number"), Some(&OptionValue::Bool(false)));
    assert!(ed.is_modified());
    let effects = ed.execute_ex("sfirst");
    load(&mut ed, effects, "draft");
}

#[test]
fn batch_argadd_resolves_every_word_before_inserting_any() {
    let mut ed = with_arguments();
    let before = ed.argument_list().to_vec();
    for fail in [true, false] {
        let effects = ed.execute_ex(r"$argadd fixed a* middle b* | set number");
        let [
            Effect::ExpandFilename {
                request, pattern, ..
            },
        ] = effects.as_slice()
        else {
            panic!("first glob: {effects:?}");
        };
        assert_eq!(pattern, Path::new("a*"));
        let effects = ed.handle(Event::FilenameResolved {
            request: *request,
            result: Ok("a file".into()),
        });
        let [
            Effect::ExpandFilename {
                request, pattern, ..
            },
        ] = effects.as_slice()
        else {
            panic!("second glob: {effects:?}");
        };
        assert_eq!(pattern, Path::new("b*"));
        assert_eq!(ed.argument_list(), before);
        let result = if fail {
            Err(IoError("lookup failed".into()))
        } else {
            Ok("b|qall".into())
        };
        ed.handle(Event::FilenameResolved {
            request: *request,
            result,
        });
        if fail {
            assert_eq!(ed.argument_list(), before);
            assert_eq!(ed.option("number"), Some(&OptionValue::Bool(false)));
        }
    }
    assert_eq!(
        &ed.argument_list()[3..],
        ["fixed", "a file", "middle", "b|qall"].map(Path::new)
    );
    assert_eq!(ed.option("number"), Some(&OptionValue::Bool(true)));
}

#[test]
fn invalid_argedit_does_not_change_the_argument_list() {
    let mut ed = with_arguments();
    let before = ed.argument_list().to_vec();
    for (command, error) in [
        ("arge", "E471"),
        ("9arge draft", "E16"),
        ("arge ++enc=utf-8 draft", "E474"),
    ] {
        ed.execute_ex(command);
        assert!(
            ed.message().unwrap().contains(error),
            "{command}: {:?}",
            ed.message()
        );
        assert_eq!(ed.argument_list(), before);
    }
}

#[test]
fn argedit_autowrites_then_runs_the_initial_command_without_inserting_twice() {
    let mut ed = with_arguments();
    modify(&mut ed, 'X');
    ed.execute_ex("set autowrite");
    let effects = ed.execute_ex(r"arge +2 new\ file appendix | set number");
    let request = save_request(&effects, "first", "X");
    let effects = saved(&mut ed, request);
    load(&mut ed, effects, "new file");
    assert_eq!(ed.argument_list().len(), 5);
    assert_eq!(ed.argument_index(), 1);
    assert_eq!(ed.cursor().0, 1);
    assert_eq!(ed.option("number"), Some(&OptionValue::Bool(true)));
}

#[test]
fn argedit_completes_the_initial_command_and_later_filenames() {
    let ed = new_editor();
    let input = "arge +setl";
    let CommandLineCompletion::Matches { start, matches } =
        Executor.complete_command_line(&ed, input)
    else {
        panic!("expected command completion");
    };
    assert_eq!(start, input.find("setl").unwrap());
    assert!(matches.iter().any(|m| m.as_str() == "setlocal"));
    for input in [
        r"arge +2 first\ file 日",
        r"argadd first\ file 日",
        r"args +2 first 日",
        r"next first 日",
        r"snext first 日",
    ] {
        let CommandLineCompletion::Files { start, pattern, .. } =
            Executor.complete_command_line(&ed, input)
        else {
            panic!("expected path completion for {input}");
        };
        assert_eq!(start, input.find('日').unwrap());
        assert_eq!(pattern.as_str(), "日");
    }
}

#[test]
fn argadd_batch_keeps_raw_names_as_separate_entries() {
    use std::os::unix::ffi::OsStrExt;
    let mut ed = new_editor();
    ed.execute_ex_text(&rv_core::ByteText::from_bytes(
        b"argadd raw\xff two\\ names raw\xfe",
    ));
    assert_eq!(
        ed.argument_list()
            .iter()
            .map(|p| p.as_os_str().as_bytes())
            .collect::<Vec<_>>(),
        [b"raw\xff".as_slice(), b"two names", b"raw\xfe"]
    );
}

#[test]
fn replace_argument_list_then_visit_the_next_file() {
    for command in ["args", "next"] {
        let mut ed = with_arguments();
        let effects = ed.execute_ex(&format!(
            r"{command} +2 draft\ notes ## appendix | set number"
        ));
        load(&mut ed, effects, "draft notes");
        assert_eq!(ed.cursor().0, 1);
        assert_eq!(
            ed.argument_list(),
            ["draft notes", "first", "second", "first", "appendix"].map(Path::new)
        );
        assert_eq!(ed.argument_index(), 0);
        assert_eq!(ed.option("number"), Some(&OptionValue::Bool(true)));
        let effects = ed.execute_ex("last");
        load(&mut ed, effects, "appendix");
        assert_eq!(ed.argument_index(), 4);
    }
}

#[test]
fn replacement_waits_for_a_successful_autowrite() {
    let mut ed = with_arguments();
    let old = ed.argument_list().to_vec();
    modify(&mut ed, 'X');
    ed.execute_ex("args draft appendix | set number");
    assert!(ed.message().unwrap().contains("E37"));
    assert_eq!(ed.argument_list(), old);
    ed.execute_ex("set autowrite");
    for fail in [true, false] {
        let effects = ed.execute_ex("next draft appendix | set number");
        let request = save_request(&effects, "first", "X");
        assert_eq!(ed.argument_list(), old);
        if fail {
            ed.handle(Event::FileSaved {
                request: request.0,
                result: Err(IoError("write failed".into())),
            });
            assert!(ed.is_modified());
            assert_eq!(ed.argument_list(), old);
            assert_eq!(ed.option("number"), Some(&OptionValue::Bool(false)));
        } else {
            let effects = saved(&mut ed, request);
            load(&mut ed, effects, "draft");
            assert_eq!(ed.argument_list(), ["draft", "appendix"].map(Path::new));
            assert_eq!(ed.option("number"), Some(&OptionValue::Bool(true)));
        }
    }
}

#[test]
fn replace_arguments_in_a_split_preserves_the_dirty_source() {
    let mut ed = with_arguments();
    ed.execute_ex("last");
    assert_eq!(ed.argument_index(), 2);
    let original = ed.active_window_id();
    modify(&mut ed, 'X');
    let effects = ed.execute_ex("snext draft appendix | set number");
    load(&mut ed, effects, "draft");
    assert_ne!(ed.active_window_id(), original);
    assert_eq!(ed.argument_index(), 0);
    assert_eq!(ed.option("number"), Some(&OptionValue::Bool(true)));
    ed.execute_ex("wincmd p");
    assert_eq!(ed.active_window_id(), original);
    assert_eq!(ed.argument_index(), 1);
    assert!(ed.is_modified());
    assert_eq!(ed.argument_list(), ["draft", "appendix"].map(Path::new));
}

#[test]
fn forced_replacement_skips_autowrite_and_reloads_even_the_current_file() {
    for first in ["first", "new"] {
        let mut ed = with_arguments();
        modify(&mut ed, 'X');
        ed.execute_ex("set autowrite");
        let effects = ed.execute_ex(&format!("args! {first} tail"));
        load(&mut ed, effects, first);
        assert!(!ed.is_modified());
        assert_eq!(ed.argument_list(), [first, "tail"].map(Path::new));
    }
}

fn continue_batch(editor: &mut Editor, mut effects: Vec<Effect>) -> Vec<Effect> {
    while effects == [Effect::ContinueInput] {
        effects = editor.handle(Event::ContinueInput);
    }
    effects
}

fn run_batch(editor: &mut Editor, command: &str) -> Vec<Effect> {
    let effects = editor.execute_ex(command);
    continue_batch(editor, effects)
}

#[test]
fn argdo_runs_the_entire_ex_chain_and_waits_for_each_write() {
    let mut editor = with_arguments();
    let effects = run_batch(&mut editor, "1,2argdo %s/one/done/ | update");
    let first = save_request(&effects, "first", "done\n");
    assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
    let effects = saved(&mut editor, first);
    let effects = continue_batch(&mut editor, effects);
    let effects = load(&mut editor, effects, "second");
    let effects = continue_batch(&mut editor, effects);
    let second = save_request(&effects, "second", "done\n");
    let effects = saved(&mut editor, second);
    assert!(continue_batch(&mut editor, effects).is_empty());
    assert!(!editor.command_is_pending());
    assert_eq!(editor.argument_index(), 1);
    assert_eq!(editor.ex_filename('%'), Some(Path::new("second")));
    assert!(!editor.is_modified());
}

#[test]
fn bufdo_selects_listed_buffer_numbers_and_keeps_unsaved_edits() {
    let mut editor = with_arguments();
    editor.add_buffer("third".into());
    editor.add_buffer("fourth".into());
    assert!(editor.execute_ex("2bdelete").is_empty());
    let effects = run_batch(&mut editor, "2,4bufdo! %s/one/done/");
    let effects = load(&mut editor, effects, "third");
    let effects = continue_batch(&mut editor, effects);
    let effects = load(&mut editor, effects, "fourth");
    assert!(continue_batch(&mut editor, effects).is_empty());
    assert_eq!(editor.ex_filename('%'), Some(Path::new("fourth")));
    assert_eq!(editor.buffer().text(), "done\n  two\nthree");
    assert!(editor.is_modified());
    assert!(editor.execute_ex("3buffer!").is_empty());
    assert_eq!(editor.buffer().text(), "done\n  two\nthree");
    editor.handle(Event::Key(Key::Char('u')));
    assert_eq!(editor.buffer().text(), "one\n  two\nthree");
}

#[test]
fn argdo_stops_on_an_unsaved_buffer_and_allows_a_safe_retry() {
    let mut editor = with_arguments();
    assert!(run_batch(&mut editor, "1,2argdo %s/one/done/").is_empty());
    assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
    assert_eq!(editor.buffer().text(), "done\n  two\nthree");
    assert!(editor.message().unwrap().contains("E37"));
    let effects = run_batch(&mut editor, "2argdo! %s/one/done/");
    let effects = load(&mut editor, effects, "second");
    assert!(continue_batch(&mut editor, effects).is_empty());
    assert!(editor.execute_ex("1argument!").is_empty());
    assert_eq!(editor.buffer().text(), "done\n  two\nthree");
}

#[test]
fn interrupted_or_failed_batch_load_cannot_execute_the_body_in_another_buffer() {
    for interrupt in [false, true] {
        let mut editor = with_arguments();
        let effects = run_batch(&mut editor, "2,3argdo delete");
        let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
            panic!("expected a load, got {effects:?}");
        };
        let effects = if interrupt {
            editor.handle(Event::Interrupt);
            load(&mut editor, effects, "second")
        } else {
            editor.handle(Event::FileLoaded {
                request: *request,
                result: Err(IoError("read failed".into())),
            })
        };
        assert!(continue_batch(&mut editor, effects).is_empty());
        assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
        assert_eq!(editor.buffer().text(), "one\n  two\nthree");
        assert!(!editor.is_modified());
    }
}

#[test]
fn errors_and_nested_batch_requests_stop_iteration() {
    for command in [
        "argdo badcommand",
        "argdo bufdo delete",
        "argdo set nomodifiable | delete",
        "argdo argdelete second",
    ] {
        let mut editor = with_arguments();
        assert!(run_batch(&mut editor, command).is_empty(), "{command}");
        assert!(editor.message().is_some(), "{command}");
        assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
        assert_eq!(editor.buffer().text(), "one\n  two\nthree");
    }
}

#[test]
fn argdo_waits_for_autowrite_when_moving_to_the_next_argument() {
    let mut editor = with_arguments();
    editor.execute_ex("set autowrite");
    let effects = run_batch(&mut editor, "1,2argdo %s/one/done/");
    let first = save_request(&effects, "first", "done\n");
    let effects = saved(&mut editor, first);
    let effects = continue_batch(&mut editor, effects);
    let effects = load(&mut editor, effects, "second");
    assert!(continue_batch(&mut editor, effects).is_empty());
    assert_eq!(editor.buffer().text(), "done\n  two\nthree");
    assert!(editor.is_modified());
}

#[test]
fn a_failed_batch_write_keeps_the_current_edit_and_stops_before_the_next_file() {
    let mut editor = with_arguments();
    let effects = run_batch(&mut editor, "1,2argdo %s/one/done/ | update");
    let (request, _) = save_request(&effects, "first", "done\n");
    let effects = editor.handle(Event::FileSaved {
        request,
        result: Err(IoError("disk full".into())),
    });
    assert!(continue_batch(&mut editor, effects).is_empty());
    assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
    assert_eq!(editor.buffer().text(), "done\n  two\nthree");
    assert!(editor.is_modified());
    assert!(
        editor
            .message()
            .is_some_and(|message| message.contains("disk full"))
    );
}

#[test]
fn batch_argument_and_buffer_addresses_use_their_own_domains() {
    let mut editor = new_editor();
    assert!(run_batch(&mut editor, "argdo delete").is_empty());
    assert!(editor.message().unwrap().starts_with("E163"));
    assert!(run_batch(&mut editor, "%argdo delete").is_empty());
    assert!(editor.message().is_none());
    assert!(run_batch(&mut editor, "5argdo delete").is_empty());
    assert!(editor.message().unwrap().starts_with("E16"));
    assert_eq!(editor.buffer().text(), "one\n  two\nthree");

    editor.add_argument(0, "first".into());
    assert!(run_batch(&mut editor, "0bufdo delete").is_empty());
    assert!(editor.message().unwrap().starts_with("E16"));
    assert!(run_batch(&mut editor, "5argdo delete").is_empty());
    assert!(editor.message().unwrap().starts_with("E16"));
    assert!(run_batch(&mut editor, "0argdo delete").is_empty());
    assert_eq!(editor.buffer().text(), "  two\nthree");
}

#[test]
fn windo_runs_a_chain_at_each_selected_window_even_when_buffers_are_shared() {
    let mut editor = new_editor();
    let other_tab = editor.active_window_id();
    for cmd in ["tabnew", "split", "vsplit"] {
        editor.execute_ex(cmd);
    }
    let windows = editor.window_areas();
    assert_eq!(windows.len(), 3);
    assert!(run_batch(&mut editor, "2,$wind setlocal cursorline | setlocal number").is_empty());
    assert_eq!(editor.active_window_id(), windows[2].window);
    assert!(!editor.window_cursorline_enabled(other_tab));
    assert!(!editor.window_cursorline_enabled(windows[0].window));
    for area in &windows[1..] {
        assert!(editor.window_cursorline_enabled(area.window));
    }
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
}

#[test]
fn tabdo_visits_only_the_selected_window_of_each_page() {
    let mut editor = new_editor();
    editor.execute_ex("split");
    let first = editor.active_window_id();
    let inactive = editor.window_areas()[1].window;
    editor.execute_ex("tabnew");
    let second = editor.active_window_id();
    editor.execute_ex("tabnew");
    let third = editor.active_window_id();
    assert!(run_batch(&mut editor, "1,2tabd setlocal cursorline").is_empty());
    assert_eq!(editor.active_window_id(), second);
    for window in [first, second] {
        assert!(editor.window_cursorline_enabled(window));
    }
    for window in [inactive, third] {
        assert!(!editor.window_cursorline_enabled(window));
    }
}

#[test]
fn windo_stops_at_the_window_with_the_error() {
    let mut editor = new_editor();
    editor.execute_ex("split");
    let windows = editor.window_areas();
    run_batch(&mut editor, "windo setlocal cursorline | badcommand");
    assert!(editor.window_cursorline_enabled(windows[0].window));
    assert!(!editor.window_cursorline_enabled(windows[1].window));
    assert_eq!(editor.active_window_id(), windows[0].window);
}

#[test]
fn tabdo_windo_visits_every_split_and_can_be_retried_after_a_body_error() {
    let mut editor = new_editor();
    editor.execute_ex("split");
    let mut windows = editor.window_areas();
    editor.execute_ex("tabnew");
    editor.execute_ex("vsplit");
    windows.extend(editor.window_areas());
    run_batch(&mut editor, "tabdo windo setlocal cursorline | badcommand");
    assert!(editor.window_cursorline_enabled(windows[0].window));
    for area in &windows[1..] {
        assert!(!editor.window_cursorline_enabled(area.window));
    }
    run_batch(&mut editor, "tabdo windo setlocal cursorline");
    for area in &windows {
        assert!(editor.window_cursorline_enabled(area.window));
    }
    assert_eq!(editor.active_window_id(), windows.last().unwrap().window);
}

#[test]
fn tabdo_waits_for_a_save_and_stops_in_the_unsaved_tab_on_failure() {
    let mut editor = new_editor();
    let effects = editor.execute_ex("tabnew second");
    load(&mut editor, effects, "second");
    let effects = run_batch(&mut editor, "tabdo %s/one/done/ | update");
    let (request, _) = save_request(&effects, "first", "done\n");
    let effects = editor.handle(Event::FileSaved {
        request,
        result: Err(IoError("disk full".into())),
    });
    assert!(continue_batch(&mut editor, effects).is_empty());
    assert_eq!(editor.active_tab_index(), 0);
    assert!(editor.is_modified());
    assert!(editor.message().unwrap().contains("disk full"));
    editor.execute_ex("tabnext");
    assert_eq!(editor.buffer().text(), "one\n  two\nthree");
    assert!(!editor.is_modified());
}
