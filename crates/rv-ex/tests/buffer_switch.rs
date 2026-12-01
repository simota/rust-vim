use rv_core::{FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key};
use rv_ex::Executor;
use std::{path::Path, rc::Rc};

fn load(editor: &mut Editor, effects: &[Effect], body: &str) {
    let [Effect::LoadFile { request, .. }] = effects else {
        panic!("expected load, got {effects:?}");
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            text: body.into(),
            options: FileOptions::default(),
            readonly: false,
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
}

fn two_buffers() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    let effects = editor.open_file("source".into());
    load(&mut editor, &effects, "one\ntwo");
    editor.execute_ex("set hidden");
    let effects = editor.execute_ex("edit other");
    load(&mut editor, &effects, "four\nfive");
    editor.execute_ex("set nohidden");
    editor
}

fn modify(editor: &mut Editor) {
    for key in [Key::Char('i'), Key::Char('Z'), Key::Escape] {
        editor.handle(Event::Key(key));
    }
    assert!(editor.is_modified());
}

#[test]
fn buffer_switch_can_address_loaded_buffers_by_name_number_and_alternate() {
    for (command, expected, alternate) in [
        ("b source", "source", "other"),
        ("buffer 1", "source", "other"),
        ("buffer so", "source", "other"),
        ("1buffer", "source", "other"),
        ("buffer #", "source", "other"),
        ("buffer %", "other", "source"),
        ("buffer", "other", "source"),
    ] {
        let mut editor = two_buffers();
        assert!(editor.execute_ex(command).is_empty(), "{command}");
        assert_eq!(editor.message(), None, "{command}");
        assert_eq!(
            editor.ex_filename('%'),
            Some(Path::new(expected)),
            "{command}"
        );
        assert_eq!(
            editor.ex_filename('#'),
            Some(Path::new(alternate)),
            "{command}"
        );
    }
}

#[test]
fn switching_a_dirty_buffer_depends_on_whether_another_window_shows_it() {
    let mut editor = two_buffers();
    modify(&mut editor);
    assert!(editor.execute_ex("buffer source").is_empty());
    assert!(editor.message().unwrap().starts_with("E37:"));
    assert_eq!(editor.ex_filename('%'), Some(Path::new("other")));

    let old = editor.active_window_id();
    editor.execute_ex("split");
    assert!(editor.execute_ex("buffer source").is_empty());
    assert_eq!(editor.message(), None);
    assert_eq!(editor.ex_filename('%'), Some(Path::new("source")));
    let dirty = editor.window(old).unwrap().buffer_id();
    assert_eq!(editor.buffer_by_id(dirty).unwrap().text(), "Zfour\nfive");
}

#[test]
fn buffer_reports_missing_numbers_and_names_without_switching() {
    for (command, diagnostic) in [("buffer 99", "E86:"), ("buffer NoSuchRvBuffer7Q", "E94:")] {
        let mut editor = two_buffers();
        assert!(editor.execute_ex(command).is_empty());
        assert!(
            editor.message().unwrap().starts_with(diagnostic),
            "{command}"
        );
        assert_eq!(editor.ex_filename('%'), Some(Path::new("other")));
    }
}

#[test]
fn bang_and_hidden_keep_dirty_contents_when_leaving_the_last_view() {
    for (option, command) in [(None, "buffer! source"), (Some("hidden"), "buffer source")] {
        let mut editor = two_buffers();
        let dirty = editor.ex_filename_buffer('%').unwrap();
        if let Some(option) = option {
            editor.execute_ex(&format!("set {option}"));
        }
        modify(&mut editor);
        assert!(editor.execute_ex(command).is_empty());
        assert_eq!(editor.ex_filename('%'), Some(Path::new("source")));
        assert!(editor.execute_ex("buffer #").is_empty());
        assert!(editor.is_modified());
        assert_eq!(editor.ex_filename_buffer('%'), Some(dirty));
        assert_eq!(editor.buffer().text(), "Zfour\nfive");
    }
}

#[test]
fn returning_to_an_unloaded_buffer_restores_its_position_and_runs_the_next_command() {
    let mut editor = two_buffers();
    editor.execute_ex("set nostartofline");
    editor.set_cursor(rv_core::Pos { line: 1, byte: 2 });
    editor.execute_ex("buffer source");
    let effects = editor.execute_ex("buffer # | set number");
    assert_eq!(editor.ex_filename('%'), Some(Path::new("source")));
    load(&mut editor, &effects, "four\n  five");
    assert_eq!(editor.ex_filename('%'), Some(Path::new("other")));
    assert_eq!(editor.cursor(), (1, 2));
    assert_eq!(
        editor.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
}

#[test]
fn hidden_dirty_buffer_prevents_exiting_from_another_buffer() {
    for quit in ["q", "q!"] {
        let mut editor = two_buffers();
        let dirty = editor.ex_filename_buffer('%');
        modify(&mut editor);
        editor.execute_ex("buffer! source");
        assert!(editor.execute_ex(quit).is_empty());
        assert_eq!(editor.ex_filename_buffer('%'), dirty);
        assert!(editor.is_modified());
        assert!(editor.message().unwrap().starts_with("E37:"));
    }
}

#[test]
fn buffer_addresses_and_plus_commands_do_not_use_line_addresses() {
    for (command, expected) in [
        ("-buffer", "source"),
        ("$buffer", "other"),
        ("1,2buffer", "other"),
        ("1buffer 2", "other"),
    ] {
        let mut editor = two_buffers();
        assert!(editor.execute_ex(command).is_empty());
        assert_eq!(
            editor.ex_filename('%'),
            Some(Path::new(expected)),
            "{command}"
        );
        assert_eq!(editor.message(), None, "{command}");
    }
    for (command, error) in [
        ("0buffer", "E16:"),
        ("99buffer", "E16:"),
        ("2,1buffer", "E493:"),
        ("1buffer other", "E488:"),
        ("buffer 1 other", "E488:"),
        ("buffer 0", "E939:"),
    ] {
        let mut editor = two_buffers();
        editor.execute_ex(command);
        assert!(editor.message().unwrap().starts_with(error), "{command}");
    }
    let mut editor = two_buffers();
    editor.execute_ex("buffer +2 source | set number");
    assert_eq!(editor.ex_filename('%'), Some(Path::new("source")));
    assert_eq!(editor.cursor(), (1, 0));
    assert_eq!(
        editor.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
}

#[test]
fn buffer_names_use_native_glob_and_anchoring_rules() {
    for (target, expected) in [
        ("so", None),
        ("source", Some("source")),
        ("*source*", Some("source")),
        ("s?ur{ce,vey}", Some("source")),
        ("SON[A-Q]*", Some("sonar")),
    ] {
        let mut editor = two_buffers();
        editor.execute_ex("set hidden");
        let effects = editor.execute_ex("edit sonar");
        load(&mut editor, &effects, "radar");
        editor.execute_ex("set fileignorecase");
        editor.execute_ex(&format!("buffer {target}"));
        if let Some(name) = expected {
            assert_eq!(editor.ex_filename('%'), Some(Path::new(name)), "{target}");
            assert_eq!(editor.message(), None, "{target}");
        } else {
            assert!(editor.message().unwrap().starts_with("E93:"), "{target}");
        }
    }
}

#[test]
fn silent_buffer_failure_can_continue_the_ex_chain() {
    let mut editor = two_buffers();
    modify(&mut editor);
    assert!(
        editor
            .execute_ex("silent! buffer source | set number")
            .is_empty()
    );
    assert_eq!(editor.ex_filename('%'), Some(Path::new("other")));
    assert!(editor.is_modified());
    assert_eq!(
        editor.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
}

#[test]
fn automatic_write_finishes_before_switching_and_failure_preserves_the_text() {
    for (command, succeed, switch) in [
        ("buffer source | set number", true, true),
        ("buffer source | set number", false, false),
        ("buffer! source | set number", false, true),
        ("bnext | set number", true, true),
        ("bprevious | set number", false, false),
        ("bfirst! | set number", false, true),
    ] {
        let mut editor = two_buffers();
        let original = editor.ex_filename_buffer('%').unwrap();
        editor.execute_ex("set autowrite");
        modify(&mut editor);

        let effects = editor.execute_ex(command);
        let [
            Effect::SaveFile {
                request, snapshot, ..
            },
        ] = effects.as_slice()
        else {
            panic!("expected automatic save, got {effects:?}");
        };
        assert_eq!(snapshot.text(), "Zfour\nfive");
        assert_eq!(editor.ex_filename('%'), Some(Path::new("other")));
        let result = if succeed {
            Ok(rv_core::SavedMeta {
                version: snapshot.version(),
                meta: rv_core::FileMeta {
                    modified: None,
                    len: 11,
                },
                report: None,
                new_file: false,
            })
        } else {
            Err(rv_core::IoError("failed save".into()))
        };
        let effects = editor.handle(Event::FileSaved {
            request: *request,
            result,
        });
        assert!(effects.is_empty(), "{effects:?}");
        if switch {
            assert_eq!(editor.ex_filename('%'), Some(Path::new("source")));
        } else {
            assert_eq!(editor.ex_filename('%'), Some(Path::new("other")));
            assert!(editor.is_modified());
        }
        assert_eq!(
            editor.option("number"),
            Some(&rv_engine::OptionValue::Bool(switch))
        );
        if !succeed {
            assert_eq!(editor.buffer_by_id(original).unwrap().text(), "Zfour\nfive");
        }
    }
}

#[test]
fn listing_exposes_numbers_and_combinable_state_filters() {
    let mut editor = two_buffers();
    editor.add_buffer("未読 file".into());
    editor.add_buffer("未読 file".into());
    modify(&mut editor);
    editor.execute_ex("set readonly nomodifiable");
    editor.execute_ex("bfirst!");
    editor.set_cursor(rv_core::Pos { line: 1, byte: 0 });

    for command in ["ls", "buffers", "files!"] {
        let lines = list_buffers(&mut editor, command);
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("  1 %a   \"source\""));
        assert!(lines[0].ends_with("line 2"));
        assert!(lines[1].starts_with("  2 #h-+ \"other\""));
        assert!(lines[2].starts_with("  3      \"未読 file\""));
        assert!(lines[2].ends_with("line 0"));
    }
    let lines = list_buffers(&mut editor, "ls h+-=");
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with("  2 #h-+"));
    list_buffers(&mut editor, "ls a | set number");
    assert_eq!(
        editor.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
    editor.execute_ex("silent buffers");
    assert!(editor.history_output().is_none());
}

fn list_buffers(editor: &mut Editor, command: &str) -> Vec<String> {
    assert!(editor.execute_ex(command).is_empty());
    let lines = editor
        .history_output()
        .expect("buffer listing")
        .raw_lines()
        .to_vec();
    editor.handle(Event::Key(Key::Enter));
    lines
}

#[test]
fn listing_escapes_filename_control_bytes_and_keeps_buffer_numbers_usable() {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::PathBuf};
    let mut editor = two_buffers();
    let path = PathBuf::from(OsString::from_vec(b"file\x1b\xff.txt".to_vec()));
    editor.add_buffer(path.clone());
    let report = list_buffers(&mut editor, "ls").join("\n");
    assert!(report.contains("file^[<ff>.txt"));
    assert!(!report.contains('\u{1b}'));

    let effects = editor.execute_ex("buffer 3");
    assert!(
        matches!(effects.as_slice(), [Effect::LoadFile { path: target, .. }] if target == &path)
    );
}

#[test]
fn cancelling_the_buffer_list_pager_cancels_the_following_command() {
    let mut editor = two_buffers();
    for index in 0..30 {
        editor.add_buffer(format!("queued-{index}").into());
    }
    for key in ":ls | set number".chars() {
        editor.handle(Event::Key(Key::Char(key)));
    }
    editor.handle(Event::Key(Key::Enter));
    assert!(editor.history_output().unwrap().more());
    editor.handle(Event::Key(Key::Char('q')));
    assert_eq!(
        editor.option("number"),
        Some(&rv_engine::OptionValue::Bool(false))
    );
    assert_eq!(editor.ex_filename('%'), Some(Path::new("other")));
}

#[test]
fn cycling_registered_buffers_loads_on_demand_and_runs_following_commands() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    let effects = editor.open_file("first".into());
    load(&mut editor, &effects, "first");
    editor.add_buffer("second".into());
    editor.add_buffer("third".into());
    editor.execute_ex("set hidden");

    let effects = editor.execute_ex("2bn +2 | set number");
    assert!(
        matches!(effects.as_slice(), [Effect::LoadFile { path, .. }] if path == Path::new("third"))
    );
    assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
    load(&mut editor, &effects, "one\ntwo");
    assert_eq!(editor.ex_filename('%'), Some(Path::new("third")));
    assert_eq!(editor.cursor(), (1, 0));
    assert_eq!(
        editor.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );

    assert!(editor.execute_ex("bnext").is_empty());
    assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
    assert!(editor.execute_ex("bN").is_empty());
    assert_eq!(editor.ex_filename('%'), Some(Path::new("third")));
    assert!(editor.execute_ex("brewind").is_empty());
    assert_eq!(editor.ex_filename('%'), Some(Path::new("first")));
    assert!(editor.execute_ex("blast").is_empty());
    assert_eq!(editor.ex_filename('%'), Some(Path::new("third")));
}

#[test]
fn modified_navigation_preserves_text_and_reports_when_no_target_exists() {
    let mut editor = two_buffers();
    let dirty = editor.ex_filename_buffer('%').unwrap();
    editor.execute_ex("bmodified");
    assert!(editor.message().unwrap().starts_with("E84:"));
    modify(&mut editor);

    editor.execute_ex("bnext");
    assert!(editor.message().unwrap().starts_with("E37:"));
    assert_eq!(editor.ex_filename_buffer('%'), Some(dirty));
    editor.execute_ex("bnext!");
    assert_eq!(editor.ex_filename('%'), Some(Path::new("source")));
    editor.execute_ex("bmodified");
    assert_eq!(editor.ex_filename_buffer('%'), Some(dirty));
    assert_eq!(editor.buffer().text(), "Zfour\nfive");
    assert!(editor.is_modified());

    for (command, error) in [
        ("bnext 0", "E939:"),
        ("bnext 1 extra", "E488:"),
        ("1ls", "E481:"),
    ] {
        editor.execute_ex(command);
        assert!(editor.message().unwrap().starts_with(error), "{command}");
        assert_eq!(editor.ex_filename_buffer('%'), Some(dirty));
    }
}

#[test]
fn failed_lazy_load_leaves_the_original_buffer_and_stops_the_ex_chain() {
    let mut editor = two_buffers();
    editor.add_buffer("unreadable".into());
    let effects = editor.execute_ex("bnext | set number");
    let [Effect::LoadFile { request, path }] = effects.as_slice() else {
        panic!("expected lazy load, got {effects:?}");
    };
    assert_eq!(path, Path::new("unreadable"));
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Err(rv_core::IoError("could not read file".into())),
    });
    assert_eq!(editor.ex_filename('%'), Some(Path::new("other")));
    assert_eq!(
        editor.option("number"),
        Some(&rv_engine::OptionValue::Bool(false))
    );
}

#[test]
fn buffer_rereads_a_clean_file_left_by_edit_and_keeps_its_named_mark() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    let effects = editor.open_file("source".into());
    load(&mut editor, &effects, "one\ntwo");
    let source = editor.ex_filename_buffer('%');
    editor.set_cursor(rv_core::Pos { line: 1, byte: 1 });
    for key in [Key::Char('m'), Key::Char('a')] {
        editor.handle(Event::Key(key));
    }

    let effects = editor.execute_ex("edit other");
    load(&mut editor, &effects, "four\nfive");

    let effects = editor.execute_ex("buffer source");
    let [Effect::LoadFile { path, .. }] = effects.as_slice() else {
        panic!("expected to reread source, got {effects:?}");
    };
    assert_eq!(path, Path::new("source"));
    load(&mut editor, &effects, "disk replacement\ntwo");
    assert_eq!(editor.ex_filename_buffer('%'), source);
    assert_eq!(editor.buffer().text(), "disk replacement\ntwo");
    assert_eq!(
        editor.buffer().mark('a'),
        Some(rv_core::Pos { line: 1, byte: 1 })
    );
    assert_eq!(editor.cursor(), (1, 0));
}

#[test]
fn edit_only_discards_a_dirty_source_if_it_is_forced_and_not_kept_open() {
    for (setup, command, retained) in [
        (None, "edit! third", false),
        (Some("set hidden"), "edit! third", true),
        (Some("set hidden"), "edit third", true),
        (Some("split"), "edit third", true),
        (Some("split"), "edit! third", true),
    ] {
        let mut editor = two_buffers();
        if let Some(setup) = setup {
            editor.execute_ex(setup);
        }
        modify(&mut editor);
        let original = editor.ex_filename_buffer('%').unwrap();
        let effects = editor.execute_ex(command);
        load(&mut editor, &effects, "third");
        assert_eq!(editor.ex_filename('%'), Some(Path::new("third")));
        assert_eq!(
            editor.buffer_by_id(original).unwrap().text(),
            if retained { "Zfour\nfive" } else { "" }
        );
    }
}

#[test]
fn unloaded_buffer_retains_visual_and_change_marks_in_native_columns() {
    let mut editor = two_buffers();
    for key in [
        Key::Char('V'),
        Key::Char('j'),
        Key::Escape,
        Key::Char('g'),
        Key::Char('g'),
        Key::Char('A'),
        Key::Char('!'),
        Key::Escape,
    ] {
        editor.handle(Event::Key(key));
    }
    let marks = ['.', '^', '<', '>'];
    let before = marks.map(|name| editor.buffer().mark(name).unwrap());
    let effects = editor.execute_ex("buffer! source");
    assert!(effects.is_empty());
    // :buffer! retains the dirty text. Force-edit a different file to unload it.
    editor.execute_ex("buffer other");
    let effects = editor.execute_ex("edit! third");
    load(&mut editor, &effects, "third");
    let effects = editor.execute_ex("buffer other");
    load(&mut editor, &effects, "four!\nfive");
    let after = marks.map(|name| editor.buffer().mark(name).unwrap());
    assert_eq!(before, after);
}
