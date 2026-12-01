use rv_engine::{Editor, Event, FileCommand, Key, Layout};
use rv_ex::Executor;
use std::rc::Rc;

fn editor() -> Editor {
    Editor::with_text("one\ntwo".into()).with_ex_handler(Rc::new(Executor))
}

#[test]
fn quitting_a_background_split_updates_its_own_tabs_selected_window() {
    let mut editor = editor();
    let sibling = editor.active_window_id();
    editor.execute_ex("split");
    let target = editor.active_window_id();
    editor.execute_ex("tabnew | setlocal scroll=3");
    let foreground = editor.active_window_id();

    let effects = editor
        .execute_file_command(FileCommand::QuitWindow {
            window: target,
            force: false,
        })
        .unwrap();
    assert!(effects.is_empty());
    assert_eq!(editor.tab_count(), 2);
    assert_eq!(editor.active_window_id(), foreground);
    assert_eq!(
        editor.option("scroll"),
        Some(&rv_engine::OptionValue::Int(3))
    );
    assert_eq!(editor.tab_layout(0), Some(&Layout::Leaf(sibling)));
    assert!(editor.window(target).is_none());
    editor.execute_ex("tabnext #");
    assert_eq!(editor.active_window_id(), sibling);
    assert_eq!(editor.buffer().text(), "one\ntwo");
}

#[test]
fn quitting_the_only_window_of_a_background_tab_keeps_the_foreground_layout() {
    let mut editor = editor();
    let target = editor.active_window_id();
    editor.execute_ex("tabnew | split");
    let foreground = editor.active_window_id();
    let panes: Vec<_> = editor
        .window_areas()
        .iter()
        .map(|area| area.window)
        .collect();

    let effects = editor
        .execute_file_command(FileCommand::QuitWindow {
            window: target,
            force: false,
        })
        .unwrap();
    assert!(effects.is_empty());
    assert_eq!(editor.tab_count(), 1);
    assert_eq!(editor.active_tab_index(), 0);
    assert_eq!(editor.active_window_id(), foreground);
    assert_eq!(
        editor
            .window_areas()
            .iter()
            .map(|area| area.window)
            .collect::<Vec<_>>(),
        panes
    );
    assert!(editor.window(target).is_none());
    assert_eq!(editor.previous_tab_index(), None);
}

#[test]
fn autowrite_quit_closes_the_requested_window_after_switching_tabs() {
    let mut editor = editor();
    let sibling = editor.active_window_id();
    let effects = editor.execute_ex("split other");
    load(&mut editor, &effects, "saved");
    let target = editor.active_window_id();
    editor.execute_ex("tabnew");
    let foreground = editor.active_window_id();
    editor.execute_ex("tabprevious | set autowriteall");
    for key in [Key::Char('A'), Key::Char('!'), Key::Escape] {
        editor.handle(Event::Key(key));
    }
    let effects = editor.execute_ex("quit");
    let [
        rv_engine::Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("expected save, got {effects:?}");
    };
    assert_eq!(snapshot.text(), "saved!");
    editor.select_tab(1).unwrap();
    let effects = editor.handle(Event::FileSaved {
        request: *request,
        result: Ok(rv_core::SavedMeta {
            version: snapshot.version(),
            meta: rv_core::FileMeta {
                modified: None,
                len: 7,
            },
            report: None,
            new_file: false,
        }),
    });
    assert!(effects.is_empty());
    assert_eq!(editor.tab_count(), 2);
    assert_eq!(editor.active_window_id(), foreground);
    assert_eq!(editor.tab_layout(0), Some(&Layout::Leaf(sibling)));
    assert!(editor.window(target).is_none());
}

#[test]
fn quitting_a_split_of_a_modified_shared_buffer_closes_only_one_window() {
    let mut editor = editor();
    let original = editor.active_window_id();
    assert!(editor.execute_ex("split").is_empty());
    let split = editor.active_window_id();
    for key in [Key::Char('i'), Key::Char('Z'), Key::Escape] {
        editor.handle(Event::Key(key));
    }
    assert!(editor.is_modified());

    assert!(editor.execute_ex("q").is_empty());
    assert_eq!(editor.message(), None);
    assert_eq!(editor.active_window_id(), original);
    assert_eq!(editor.layout(), &Layout::Leaf(original));
    assert!(editor.window(split).is_none());
    assert!(editor.is_modified());
    assert_eq!(editor.buffer().text(), "Zone\ntwo");
}

#[test]
fn quitting_a_nested_window_collapses_its_split_node() {
    let mut editor = editor();
    editor.execute_ex("split");
    let previous = editor.active_window_id();
    editor.execute_ex("vsplit");
    assert!(editor.execute_ex("q!").is_empty());
    assert_eq!(editor.active_window_id(), previous);
    let Layout::HSplit(children) = editor.layout() else {
        panic!("expected remaining horizontal split");
    };
    assert_eq!(children.len(), 2);
    assert_eq!(children[0].0, Layout::Leaf(previous));
}

fn load(editor: &mut Editor, effects: &[rv_engine::Effect], text: &str) {
    let [rv_engine::Effect::LoadFile { request, .. }] = effects else {
        panic!("expected load, got {effects:?}");
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: text.into(),
            options: rv_core::FileOptions::default(),
            readonly: false,
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
}

#[test]
fn quitting_the_last_view_of_a_dirty_file_requires_force_and_discards_it() {
    let mut editor = editor();
    let original = editor.active_window_id();
    let effects = editor.execute_ex("split other");
    load(&mut editor, &effects, "four\nfive");
    let split = editor.active_window_id();
    for key in [Key::Char('i'), Key::Char('Z'), Key::Escape] {
        editor.handle(Event::Key(key));
    }
    assert!(editor.execute_ex("q").is_empty());
    assert!(editor.message().unwrap().starts_with("E37:"));
    assert_eq!(editor.active_window_id(), split);

    assert!(editor.execute_ex("q! | set number").is_empty());
    assert_eq!(editor.active_window_id(), original);
    assert_eq!(editor.layout(), &Layout::Leaf(original));
    assert!(editor.window(split).is_none());
    assert_eq!(
        editor.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
    let effects = editor.execute_ex("split other");
    load(&mut editor, &effects, "four\nfive");
    assert_eq!(editor.buffer().text(), "four\nfive");
    assert!(!editor.is_modified());
}

#[test]
fn write_quit_closes_the_window_only_after_a_successful_save() {
    let mut editor = editor();
    let original = editor.active_window_id();
    let effects = editor.execute_ex("split other");
    load(&mut editor, &effects, "four\nfive");
    let split = editor.active_window_id();
    for key in [Key::Char('i'), Key::Char('Z'), Key::Escape] {
        editor.handle(Event::Key(key));
    }
    let effects = editor.execute_ex("wq");
    let [
        rv_engine::Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("expected save, got {effects:?}");
    };
    assert_eq!(editor.active_window_id(), split);
    assert_eq!(snapshot.text(), "Zfour\nfive");
    editor.handle(Event::FileSaved {
        request: *request,
        result: Err(rv_core::IoError("failed save".into())),
    });
    assert_eq!(editor.active_window_id(), split);
    assert!(editor.is_modified());

    let effects = editor.execute_ex("wq");
    let [
        rv_engine::Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("expected save, got {effects:?}");
    };
    let effects = editor.handle(Event::FileSaved {
        request: *request,
        result: Ok(rv_core::SavedMeta {
            version: snapshot.version(),
            meta: rv_core::FileMeta {
                modified: None,
                len: 11,
            },
            report: None,
            new_file: false,
        }),
    });
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(editor.active_window_id(), original);
    assert_eq!(editor.layout(), &Layout::Leaf(original));
    assert!(editor.window(split).is_none());
}

#[test]
fn numeric_quits_use_window_order_and_keep_focus_when_closing_an_inactive_window() {
    for (command, removed) in [
        ("0q", Some(0)),
        ("1q", Some(0)),
        ("2q", Some(1)),
        ("3q", Some(2)),
        ("4q", None),
        ("q 2", Some(1)),
        ("q 9", Some(2)),
        ("$q", Some(2)),
        ("1,2q", Some(1)),
        ("2q 1", Some(0)),
        (".+1q", Some(1)),
    ] {
        let mut editor = editor();
        let first = editor.active_window_id();
        editor.execute_ex("split");
        let second = editor.active_window_id();
        editor.execute_ex("split");
        let third = editor.active_window_id();
        let mut expected = vec![third, second, first];
        assert!(editor.execute_ex(command).is_empty(), "{command}");
        if let Some(removed) = removed {
            assert_eq!(editor.message(), None, "{command}");
            assert!(
                editor.window(expected.remove(removed)).is_none(),
                "{command}"
            );
        } else {
            assert!(editor.message().unwrap().starts_with("E16:"), "{command}");
        }
        assert_eq!(editor.active_window_id(), expected[0], "{command}");
        assert_eq!(
            editor
                .window_areas()
                .iter()
                .map(|area| area.window)
                .collect::<Vec<_>>(),
            expected,
            "{command}",
        );
    }
}

#[test]
fn numeric_quit_with_autowrite_saves_the_selected_inactive_window() {
    let mut editor = editor();
    let effects = editor.open_file("source".into());
    load(&mut editor, &effects, "one\ntwo");
    let effects = editor.execute_ex("split other");
    load(&mut editor, &effects, "four\nfive");
    let other = editor.active_window_id();
    for key in [Key::Char('i'), Key::Char('Z'), Key::Escape] {
        editor.handle(Event::Key(key));
    }
    editor.execute_ex("split source | set autowriteall");
    let current = editor.active_window_id();
    let effects = editor.execute_ex("2q");
    let [
        rv_engine::Effect::SaveFile {
            request,
            path,
            snapshot,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("expected save, got {effects:?}");
    };
    assert_eq!(path, std::path::Path::new("other"));
    assert_eq!(snapshot.text(), "Zfour\nfive");
    assert_eq!(editor.active_window_id(), current);
    let effects = editor.handle(Event::FileSaved {
        request: *request,
        result: Ok(rv_core::SavedMeta {
            version: snapshot.version(),
            meta: rv_core::FileMeta {
                modified: None,
                len: 11,
            },
            report: None,
            new_file: false,
        }),
    });
    assert!(effects.is_empty());
    assert!(editor.window(other).is_none());
    assert_eq!(editor.active_window_id(), current);
}
