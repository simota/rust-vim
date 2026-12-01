use rv_core::{FileFormat, FileMeta, FileOptions, IoError, Loaded, SavedMeta};
use rv_engine::{
    CommandLineCompletion, Editor, Effect, Event, ExHandler, Key, OptionValue, RequestId,
    ScriptContext, ScriptEdit, ScriptEvent, ScriptHook,
};
use rv_ex::Executor;
use std::{path::Path, rc::Rc};

fn load(editor: &mut Editor, effects: Vec<Effect>, path: &str) {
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
    });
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
