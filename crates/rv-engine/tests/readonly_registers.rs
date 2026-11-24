use rv_core::{FileMeta, FileOptions, IoError, Loaded, SavedMeta};
use rv_engine::{BufferId, Editor, Effect, Event, Key, Register, RegisterKind, RegisterName};
fn name(c: char) -> RegisterName {
    RegisterName::new(c).unwrap()
}
fn keys(editor: &mut Editor, text: &str) -> Vec<Effect> {
    let mut effects = Vec::new();
    for c in text.chars() {
        effects.extend(editor.handle(Event::Key(match c {
            '\x1b' => Key::Escape,
            '\r' | '\n' => Key::Enter,
            '\x7f' => Key::Backspace,
            c => Key::Char(c),
        })));
    }
    effects
}
fn text(editor: &Editor, c: char) -> Option<String> {
    editor.register(name(c)).map(|r| r.text.as_str().to_owned())
}
fn load(editor: &mut Editor, path: &str, text: &str) -> BufferId {
    let effects = editor.open_file(path.into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!()
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            readonly: false,
            text: text.into(),
            options: FileOptions::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    editor
        .window(editor.active_window_id())
        .unwrap()
        .buffer_id()
}
#[test]
fn special_observation_has_charwise_types_even_before_a_value_exists() {
    let editor = Editor::default();
    let special = editor.special_registers();
    assert_eq!(special.len(), 5);
    for c in ".:/%#".chars() {
        assert_eq!(special[&c.to_string()], [String::new(), "v".into()]);
    }
}
#[test]
fn insertion_history_preserves_backspace_codes_and_empty_sessions_replace_it() {
    let mut editor = Editor::with_text("one".into());
    keys(&mut editor, "iabc\x7f\x1b");
    assert_eq!(text(&editor, '.'), Some("abc\u{80}kb".into()));
    keys(&mut editor, "i\x1b");
    assert_eq!(text(&editor, '.'), Some("".into()));
    keys(&mut editor, "oQ\x1b");
    assert_eq!(text(&editor, '.'), Some("Q".into()));
}
#[test]
fn inserting_the_dot_register_replays_keys_and_records_the_expanded_count() {
    let mut editor = Editor::with_text("one".into());
    keys(&mut editor, "iabc\x7f\x1b\".2p");
    assert_eq!(editor.buffer().text(), "abababone");
    assert_eq!(editor.cursor(), (0, 5));
    assert_eq!(text(&editor, '.'), Some("abc\u{80}kbabc\u{80}kb".into()));
    assert!(editor.register(name('"')).is_none());
}
#[test]
fn dot_register_newlines_and_empty_put_have_insert_cursor_rules() {
    let mut editor = Editor::with_text("one\ntwo".into());
    keys(&mut editor, "iabc\rZ\x1b\".P");
    assert_eq!(editor.buffer().text(), "abc\nabc\nZZone\ntwo");
    assert_eq!(editor.cursor(), (2, 0));
    assert_eq!(text(&editor, '.'), Some("abc\nZ".into()));
    keys(&mut editor, "li\x1b\".P");
    assert_eq!(editor.cursor(), (2, 0));
}
#[test]
fn command_history_records_completed_nonempty_input_including_spaces_and_errors() {
    let mut editor = Editor::default();
    keys(&mut editor, ":  invalid  \r");
    assert_eq!(text(&editor, ':'), Some("  invalid  ".into()));
    keys(&mut editor, ":\r:cancel\x1b");
    assert_eq!(text(&editor, ':'), Some("  invalid  ".into()));
    keys(&mut editor, "\":p");
    assert_eq!(editor.buffer().text(), "  invalid  ");
    assert_eq!(text(&editor, ':'), Some("  invalid  ".into()));
}
#[test]
fn search_state_is_charwise_and_independent_of_operator_writes() {
    let mut editor = Editor::with_text("one".into());
    assert!(editor.set_register(
        name('/'),
        Register {
            text: "find\n".into(),
            kind: RegisterKind::Linewise
        }
    ));
    assert_eq!(text(&editor, '/'), Some("find\n".into()));
    assert_eq!(
        editor.register(name('/')).unwrap().kind,
        RegisterKind::Charwise
    );
    keys(&mut editor, "\"/yy\"/p");
    assert_eq!(editor.buffer().text(), "ofind\0ne");
    assert_eq!(text(&editor, '/'), Some("find\n".into()));
    for c in ".:%".chars() {
        assert!(!editor.set_register(
            name(c),
            Register {
                text: "bad".into(),
                kind: RegisterKind::Charwise
            }
        ));
    }
}
#[test]
fn names_follow_buffer_identity_and_preserve_the_provided_spelling() {
    let mut editor = Editor::default();
    let window = editor.active_window_id();
    let a = load(&mut editor, "./a", "one");
    assert_eq!(text(&editor, '%'), Some("./a".into()));
    assert_eq!(text(&editor, '#'), None);
    let b = load(&mut editor, "b", "two");
    assert_ne!(a, b);
    assert_eq!(editor.active_window_id(), window);
    assert_eq!(editor.buffer_by_id(a).unwrap().text(), "one");
    assert_eq!(text(&editor, '#'), Some("./a".into()));
    assert_eq!(load(&mut editor, "./a", "reloaded"), a);
    assert_eq!(text(&editor, '#'), Some("b".into()));
    load(&mut editor, "./a", "same");
    assert_eq!(text(&editor, '#'), Some("b".into()));
    assert!(editor.set_register(
        name('#'),
        Register {
            text: editor.buffer_number(b).unwrap().to_string().into(),
            kind: RegisterKind::Charwise
        }
    ));
    assert_eq!(text(&editor, '#'), Some("b".into()));
    keys(&mut editor, "\"#yy");
    assert_eq!(text(&editor, '0'), Some("same\n".into()));
    assert_eq!(text(&editor, '#'), Some("b".into()));
}
#[test]
fn an_initial_write_sets_the_name_after_preflight_without_faking_saved_metadata() {
    let mut editor = Editor::default();
    keys(&mut editor, "iX\x1b");
    let rejected = keys(&mut editor, ":w existing\r");
    let [Effect::SaveFile { request, .. }] = rejected.as_slice() else {
        panic!()
    };
    editor.handle(Event::FileSaved {
        request: *request,
        result: Err(IoError("E13: File exists (add ! to override)".into())),
    });
    assert_eq!(text(&editor, '%'), None);
    assert_eq!(text(&editor, '#'), Some("existing".into()));
    assert!(editor.file_state().is_none());
    assert!(editor.is_modified());

    let effects = keys(&mut editor, ":w target\r");
    let [Effect::SaveFile { request, .. }] = effects.as_slice() else {
        panic!()
    };
    assert_eq!(text(&editor, '%'), None);
    editor.handle(Event::FileWriteInitialized { request: *request });
    assert_eq!(text(&editor, '%'), Some("target".into()));
    assert_eq!(text(&editor, '#'), None);
    assert!(editor.file_state().is_none());
    editor.handle(Event::FileSaved {
        request: *request,
        result: Err(IoError("denied".into())),
    });
    assert_eq!(text(&editor, '%'), Some("target".into()));
    assert!(editor.is_modified());
    keys(&mut editor, ":w other\r");
    assert_eq!(text(&editor, '%'), Some("target".into()));
    assert_eq!(text(&editor, '#'), Some("other".into()));
}
#[test]
fn saving_another_name_updates_only_the_alternate_name() {
    let mut editor = Editor::default();
    load(&mut editor, "original", "one");
    keys(&mut editor, ":w copy\r");
    assert_eq!(text(&editor, '%'), Some("original".into()));
    assert_eq!(text(&editor, '#'), Some("copy".into()));
    assert_eq!(editor.file_state().unwrap().path.to_str(), Some("original"));
}
#[test]
fn completing_an_old_wq_does_not_quit_a_newly_loaded_buffer() {
    let mut editor = Editor::default();
    load(&mut editor, "old", "one");
    let effects = keys(&mut editor, ":wq\r");
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!()
    };
    let version = snapshot.version();
    load(&mut editor, "new", "two");
    assert!(
        editor
            .handle(Event::FileSaved {
                request: *request,
                result: Ok(SavedMeta {
                    report: None,
                    new_file: false,
                    version,
                    meta: FileMeta {
                        modified: None,
                        len: 4
                    }
                })
            })
            .is_empty()
    );
    assert_eq!(text(&editor, '%'), Some("new".into()));
    assert_eq!(text(&editor, '#'), Some("old".into()));
}

#[test]
fn special_values_with_linefeeds_insert_nuls_inside_one_buffer_line() {
    let mut editor = Editor::default();
    editor.set_search_pattern("a\nb".into());
    keys(&mut editor, "\"/p");
    assert_eq!(editor.buffer().text(), "a\0b");
    assert_eq!(editor.buffer().line_count(), 1);
    assert_eq!(editor.cursor(), (0, 2));
    keys(&mut editor, "yy");
    assert_eq!(text(&editor, '0'), Some("a\0b\n".into()));
}

#[test]
fn reloading_an_existing_name_through_dot_components_keeps_the_original_spelling() {
    let mut editor = Editor::default();
    let first = load(&mut editor, "/tmp/readonly-a", "one");
    let reloaded = load(&mut editor, "/tmp/./readonly-a", "two");
    assert_eq!(first, reloaded);
    assert_eq!(text(&editor, '%'), Some("/tmp/readonly-a".into()));
    assert_eq!(text(&editor, '#'), None);
}
