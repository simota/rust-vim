use rv_engine::{Editor, Effect, Layout};
use rv_ex::Executor;
use std::rc::Rc;

fn editor() -> Editor {
    Editor::with_text("one\ntwo".into()).with_ex_handler(Rc::new(Executor))
}

#[test]
fn tabnew_opens_an_independent_empty_buffer_and_keeps_the_old_layout() {
    let mut editor = editor();
    let first = editor.active_window_id();
    editor.execute_ex("split");
    let selected = editor.active_window_id();
    assert!(editor.execute_ex("tabnew").is_empty());
    assert_eq!(editor.message(), None);
    let second = editor.active_window_id();
    assert_ne!(second, selected);
    assert!(editor.buffer().is_empty_buffer());
    assert_eq!(
        editor.tab_layout(0),
        Some(&Layout::HSplit(vec![
            (Layout::Leaf(selected), rv_engine::Weight::new(12).unwrap()),
            (Layout::Leaf(first), rv_engine::Weight::new(10).unwrap()),
        ]))
    );
    assert_eq!(editor.tab_layout(1), Some(&Layout::Leaf(second)));

    assert!(editor.execute_ex("tabprevious").is_empty());
    assert_eq!(editor.active_window_id(), selected);
    assert!(editor.window(first).is_some());
    assert_eq!(editor.buffer().text(), "one\ntwo");
}

#[test]
fn a_file_tab_can_be_inserted_before_the_first_tab() {
    let mut editor = editor();
    let first = editor.active_window_id();
    let result = editor.execute_ex("0tabnew other");
    let [Effect::LoadFile { request, path }] = result.as_slice() else {
        panic!("expected file load, got {result:?}");
    };
    assert_eq!(path, std::path::Path::new("other"));
    let second = editor.active_window_id();
    assert_ne!(second, first);
    editor.handle(rv_engine::Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: "four\nfive".into(),
            options: rv_core::FileOptions::default(),
            meta: None,
            readonly: false,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert_eq!(editor.buffer().text(), "four\nfive");
    assert_eq!(editor.tab_layout(0), Some(&Layout::Leaf(second)));
    assert_eq!(editor.tab_layout(1), Some(&Layout::Leaf(first)));
}

#[test]
fn closing_the_last_window_in_a_tab_returns_to_the_remaining_tab() {
    let mut editor = editor();
    let first = editor.active_window_id();
    editor.execute_ex("tabnew");
    let second = editor.active_window_id();
    assert_ne!(second, first);
    assert!(editor.execute_ex("q").is_empty());
    assert_eq!(editor.active_window_id(), first);
    assert!(editor.window(second).is_none());
    assert_eq!(editor.tab_layout(1), None);
    assert_eq!(editor.execute_ex("q"), vec![Effect::Quit]);
}

#[test]
fn the_tab_bar_resizes_the_bottom_pane_of_an_existing_split() {
    let mut editor = editor();
    editor.execute_ex("split");
    editor.execute_ex("tabnew");
    editor.execute_ex("tabprevious");
    let geometry = |editor: &Editor| {
        editor
            .window_areas()
            .iter()
            .map(|pane| (pane.row, pane.rows))
            .collect::<Vec<_>>()
    };
    assert_eq!(geometry(&editor), [(1, 11), (13, 9)]);
    editor.execute_ex("set showtabline=0");
    assert_eq!(geometry(&editor), [(0, 11), (12, 10)]);
}

#[test]
fn tabnew_addresses_are_evaluated_against_tabs_not_buffer_lines() {
    for (command, expected) in [
        ("$tabnew", Some(2)),
        (".tabnew", Some(1)),
        ("-tabnew", Some(0)),
        (".+1tabnew", Some(2)),
        ("1,2tabnew", Some(2)),
        ("3tabnew", None),
    ] {
        let mut editor = editor();
        editor.execute_ex("tabnew");
        editor.execute_ex("tabprevious");
        editor.execute_ex(command);
        if let Some(index) = expected {
            assert_eq!(editor.message(), None, "{command}");
            assert_eq!(editor.active_tab_index(), index, "{command}");
            assert_eq!(editor.tab_count(), 3);
        } else {
            assert!(editor.message().unwrap().starts_with("E16:"));
            assert_eq!(editor.tab_count(), 2);
        }
    }
}
