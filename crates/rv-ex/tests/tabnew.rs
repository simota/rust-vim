use rv_engine::{Editor, Effect, Event, Key, Layout};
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

#[test]
fn move_preserves_the_active_split_and_dirty_buffer_through_navigation() {
    let mut ed = editor();
    ed.execute_ex("split");
    let split = ed.active_window_id();
    for key in [Key::Char('i'), Key::Char('!'), Key::Escape] {
        ed.handle(Event::Key(key));
    }
    assert!(ed.is_modified());
    ed.execute_ex("tabnew | tabnew | tabrewind");
    let layout = ed.tab_layout(0).unwrap().clone();
    ed.execute_ex("tabmove");
    assert_eq!(ed.active_tab_index(), 2);
    assert_eq!(ed.tab_layout(2), Some(&layout));
    assert_eq!(ed.active_window_id(), split);
    assert!(ed.is_modified());
    for key in "gt".chars() {
        ed.handle(Event::Key(Key::Char(key)));
    }
    assert_eq!(ed.active_tab_index(), 0);
    for key in "2gt".chars() {
        ed.handle(Event::Key(Key::Char(key)));
    }
    assert_eq!(ed.active_tab_index(), 1);
    for key in "2gT".chars() {
        ed.handle(Event::Key(Key::Char(key)));
    }
    assert_eq!(ed.active_window_id(), split);
    assert_eq!(ed.buffer().text(), "!one\ntwo");
}

#[test]
fn tab_positions_use_tab_numbers_and_reject_invalid_moves_atomically() {
    for (command, expected) in [
        ("tabmove 1", 1),
        ("tabmove +2", 3),
        ("tabmove -", 0),
        ("-tabmove", 0),
        ("0tabmove", 0),
        ("$tabmove", 3),
        ("3tabmove", 2),
        ("3-1tabmove", 1),
        ("tabnext +2", 3),
        ("-tabnext", 0),
        ("tabnext $", 3),
        ("tablast", 3),
    ] {
        let mut ed = editor();
        ed.execute_ex("tabnew | tabnew | tabnew | tabnext 2");
        ed.execute_ex(command);
        assert_eq!(ed.message(), None, "{command}");
        assert_eq!(ed.active_tab_index(), expected, "{command}");
    }
    let mut ed = editor();
    ed.execute_ex("tabnew");
    let window = ed.active_window_id();
    for cmd in [
        "tabmove +",
        "tabmove -3",
        "tabmove +0",
        "tabmove 99",
        "tabmove ++1",
        "%tabmove",
        "99tabmove 0",
        "1-1tabmove",
        "tabfirst extra",
    ] {
        ed.execute_ex(&format!("{cmd} | tabfirst"));
        assert!(ed.message().unwrap().starts_with('E'), "{cmd}");
        assert_eq!(ed.active_window_id(), window);
        assert_eq!(ed.active_tab_index(), 1);
    }
    ed.execute_ex("silent! tabmove 9 | tabfirst");
    assert_eq!(ed.active_tab_index(), 0);
}

#[test]
fn last_visited_tab_survives_reordering_and_closing_its_original_pane() {
    let mut ed = editor();
    ed.execute_ex("split | wincmd p | close");
    let first = ed.active_window_id();
    ed.execute_ex("tabnew | tabnew | tabnext 1 | tabmove #");
    assert_eq!(ed.active_tab_index(), 2);
    assert_eq!(ed.active_window_id(), first);
    ed.execute_ex("tabnext #");
    assert_eq!(ed.active_tab_index(), 1);
    for c in ['g', '\t'] {
        ed.handle(Event::Key(Key::Char(c)));
    }
    assert_eq!(ed.active_window_id(), first);
    ed.execute_ex("tabclose | tabnext #");
    assert!(ed.message().unwrap().starts_with("E475"));
    assert_eq!(ed.tab_count(), 2);
}

#[test]
fn tabs_lists_every_window_in_order_with_shared_dirty_state() {
    let mut ed = editor();
    ed.execute_ex("split");
    for key in [Key::Char('i'), Key::Char('X'), Key::Escape] {
        ed.handle(Event::Key(key));
    }
    ed.execute_ex("tabnew");
    let selected = ed.active_window_id();
    ed.execute_ex("tabs");
    assert_eq!(
        ed.history_output().unwrap().lines(),
        [
            "Tab page 1",
            "  + [No Name]",
            "  + [No Name]",
            "Tab page 2",
            ">   [No Name]"
        ]
    );
    assert_eq!(ed.active_window_id(), selected);
    ed.handle(Event::Key(Key::Enter));
    ed.execute_ex("tabmove 0 | tabs");
    assert_eq!(
        ed.history_output().unwrap().lines()[0..3],
        ["Tab page 1", ">   [No Name]", "Tab page 2"]
    );
}

#[test]
fn close_background_tab_protects_edits_and_preserves_current_window() {
    let mut ed = editor();
    let dirty = ed.active_window_id();
    for key in [Key::Char('i'), Key::Char('X'), Key::Escape] {
        ed.handle(Event::Key(key));
    }
    ed.execute_ex("tabnew | tabnew | split");
    let selected = ed.active_window_id();
    for command in [
        "0tabclose",
        "tabclose 4",
        "tabclose -9",
        "tabclose bogus",
        "%tabclose",
        "tabonly 99",
    ] {
        ed.execute_ex(command);
        assert!(ed.message().unwrap().starts_with('E'), "{command}");
        assert_eq!(ed.tab_count(), 3);
        assert_eq!(ed.active_window_id(), selected);
    }
    ed.execute_ex("1tabclose | tablast");
    assert!(ed.message().unwrap().starts_with("E37"));
    assert!(ed.window(dirty).is_some());
    ed.execute_ex("tabclose #");
    assert_eq!(ed.tab_count(), 2);
    assert_eq!(ed.active_window_id(), selected);
    ed.execute_ex("set hidden | tabclose -");
    assert!(ed.window(dirty).is_none());
    assert_eq!(ed.active_window_id(), selected);
    ed.execute_ex("buffer 1");
    assert!(ed.is_modified());
    assert_eq!(ed.buffer().text(), "Xone\ntwo");
}

#[test]
fn only_target_keeps_dirty_tabs_and_supports_a_forced_retry() {
    let mut ed = editor();
    let dirty = ed.active_window_id();
    for key in [Key::Char('i'), Key::Char('X'), Key::Escape] {
        ed.handle(Event::Key(key));
    }
    ed.execute_ex("tabnew | split");
    let keep = ed.active_window_id();
    ed.execute_ex("tabnew | tabonly #");
    assert_eq!(ed.tab_count(), 2);
    assert!(ed.message().unwrap().starts_with("E37"));
    assert_eq!(ed.active_window_id(), keep);
    assert!(ed.window(dirty).is_some());
    ed.execute_ex("$tabonly!");
    assert_eq!(ed.tab_count(), 1);
    assert_eq!(ed.active_window_id(), keep);
    assert_eq!(ed.window_areas().len(), 2);
}

#[test]
fn paged_tab_inventory_defers_cleanup_and_allows_cancellation() {
    for (key, expected_tabs) in [('q', 15), ('G', 1)] {
        let mut ed = editor();
        for _ in 1..15 {
            ed.execute_ex("tabnew");
        }
        ed.execute_ex("tabs | 1tabonly");
        assert!(ed.history_output().unwrap().more());
        assert_eq!(ed.tab_count(), 15);
        ed.handle(Event::Key(Key::Char(key)));
        assert_eq!(ed.tab_count(), expected_tabs);
    }
}

#[test]
fn detaching_the_original_window_preserves_edits_and_both_tab_identities() {
    let mut ed = editor();
    let original = ed.active_window_id();
    ed.execute_ex("vnew | wincmd p");
    for key in [Key::Char('G'), Key::Char('A'), Key::Char('!'), Key::Escape] {
        ed.handle(Event::Key(key));
    }
    let cursor = ed.cursor();
    let remaining = ed.window_areas()[0].window;
    for key in [Key::Char('1'), Key::Control('w'), Key::Char('T')] {
        ed.handle(Event::Key(key));
    }
    assert_eq!(ed.tab_count(), 2);
    assert_eq!(ed.tab_layout(0), Some(&Layout::Leaf(original)));
    assert_eq!(ed.tab_layout(1), Some(&Layout::Leaf(remaining)));
    assert_eq!(ed.previous_tab_index(), Some(1));
    assert_eq!(ed.cursor(), cursor);
    assert!(ed.is_modified());
    assert_eq!(ed.buffer().text(), "one\ntwo!");
    ed.execute_ex("tabnext #");
    assert_eq!(ed.active_window_id(), remaining);
    ed.execute_ex("tabnext # | tabmove");
    assert_eq!(ed.active_window_id(), original);
    assert_eq!(ed.cursor(), cursor);
    assert_eq!(ed.previous_tab_index(), Some(0));
}

#[test]
fn wincmd_t_places_the_window_at_the_requested_tab_position() {
    for (command, index) in [
        ("wincmd T", 2),
        ("0wincmd T", 0),
        ("2wincmd T", 1),
        ("99wincmd T", 3),
    ] {
        let mut ed = editor();
        ed.execute_ex("tabnew | tabnew | tabprevious | split | vsplit");
        let window = ed.active_window_id();
        ed.execute_ex(command);
        assert_eq!(ed.tab_count(), 4, "{command}");
        assert_eq!(ed.active_tab_index(), index);
        assert_eq!(ed.tab_layout(index), Some(&Layout::Leaf(window)));
        ed.execute_ex("tabnext #");
        assert_eq!(ed.window_areas().len(), 2);
        assert!(ed.window_areas().iter().all(|area| area.window != window));
    }
}

#[test]
fn detaching_a_single_window_reports_the_reason_and_allows_the_next_command() {
    let mut ed = editor();
    ed.execute_ex("tabnew | wincmd T");
    assert_eq!(ed.message(), Some("Already only one window"));
    assert_eq!(ed.tab_count(), 2);
    ed.execute_ex("silent wincmd T | tabfirst");
    assert_eq!(ed.active_tab_index(), 0);
}
