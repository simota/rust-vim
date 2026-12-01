use rv_core::Pos;
use rv_engine::{Editor, Event, Key};
use rv_ex::Executor;
use std::rc::Rc;

fn editor() -> Editor {
    Editor::with_text("alpha\n  beta\ncharlie\n  delta\ndelta again".into())
        .with_ex_handler(Rc::new(Executor))
}

fn keys(editor: &mut Editor, input: &str) {
    for key in input.chars() {
        assert!(editor.handle(Event::Key(Key::Char(key))).is_empty());
    }
}

#[test]
fn focus_preserves_independent_cursors_and_named_marks_are_shared() {
    let mut editor = editor();
    let original = editor.active_window_id();
    keys(&mut editor, "2G$");
    editor.execute_ex("split");
    let split = editor.active_window_id();
    keys(&mut editor, "4Gma");
    let areas = editor.window_areas();
    editor.execute_ex("wincmd w");
    assert_eq!(editor.window_areas(), areas);
    assert_eq!(editor.active_window_id(), original);
    assert_eq!(editor.cursor(), (1, 5));
    assert_eq!(editor.mark('a'), Some(Pos { line: 3, byte: 2 }));
    keys(&mut editor, "`agg");
    assert_eq!(editor.cursor(), (0, 0));
    keys(&mut editor, "\x17W");
    assert_eq!(editor.active_window_id(), split);
    assert_eq!(editor.cursor(), (3, 2));
    keys(&mut editor, "\x17p");
    assert_eq!(editor.active_window_id(), original);
    assert_eq!(editor.cursor(), (0, 0));
}

#[test]
fn keyboard_and_ex_focus_use_layout_order_and_absolute_counts() {
    let mut editor = editor();
    editor.execute_ex("split | vsplit");
    let windows: Vec<_> = editor
        .window_areas()
        .into_iter()
        .map(|area| area.window)
        .collect();
    for (input, expected) in [
        ("\x17w", windows[1]),
        ("\x17\x17", windows[2]),
        ("\x17w", windows[0]),
        ("\x17W", windows[2]),
        ("1\x17W", windows[0]),
        ("\x173w", windows[2]),
    ] {
        keys(&mut editor, input);
        assert_eq!(editor.active_window_id(), expected, "{input:?}");
    }
    editor.execute_ex("1wincmd w | 99wincmd w");
    assert_eq!(editor.active_window_id(), windows[0]);
    assert!(editor.message().unwrap().starts_with("E16:"));
    keys(&mut editor, "99\x17w");
    assert_eq!(editor.active_window_id(), windows[2]);
    editor.execute_ex("1wincmd w | wincmd p");
    assert_eq!(editor.active_window_id(), windows[2]);
}

#[test]
fn directional_focus_follows_the_screen_geometry_of_nested_splits() {
    let mut editor = editor();
    editor.execute_ex("split | vsplit");
    let windows: Vec<_> = editor
        .window_areas()
        .into_iter()
        .map(|area| area.window)
        .collect();
    for (key, expected) in [('l', 1), ('j', 2), ('k', 0), ('h', 0), ('j', 2), ('k', 0)] {
        keys(&mut editor, &format!("\x17{key}"));
        assert_eq!(editor.active_window_id(), windows[expected], "{key}");
    }
}

#[test]
fn previous_window_is_scoped_to_each_tab_and_closed_panes_are_forgotten() {
    let mut editor = editor();
    let original = editor.active_window_id();
    editor.execute_ex("split");
    let split = editor.active_window_id();
    editor.execute_ex("wincmd p");
    assert_eq!(editor.active_window_id(), original);
    editor.execute_ex("tabnew");
    let tab = editor.active_window_id();
    editor.execute_ex("wincmd p");
    assert_eq!(editor.active_window_id(), tab);
    editor.execute_ex("tabprevious | wincmd p");
    assert_eq!(editor.active_window_id(), split);
    editor.execute_ex("q | wincmd p");
    assert_eq!(editor.active_window_id(), original);
}

#[test]
fn edits_track_the_inactive_cursor_without_using_the_active_cursor() {
    for (starting, command, expected) in [
        ("5G$", "1delete", (3, 10)),
        ("4G$", "3,4delete", (1, 0)),
        ("5G$", "insert above", (5, 10)),
        ("4G$", "delete characters", (3, 2)),
    ] {
        let mut editor = editor();
        let original = editor.active_window_id();
        keys(&mut editor, starting);
        editor.execute_ex("split");
        keys(&mut editor, "gg");
        if command == "insert above" {
            keys(&mut editor, "Onew");
            editor.handle(Event::Key(Key::Escape));
            assert_eq!(editor.buffer().line_count(), 6);
        } else if command == "delete characters" {
            keys(&mut editor, "4G4x");
            assert_eq!(editor.buffer().line(3).as_deref(), Some("  a\n"));
        } else {
            editor.execute_ex(command);
        }
        editor.execute_ex("wincmd w");
        assert_eq!(editor.active_window_id(), original);
        assert_eq!(editor.cursor(), expected, "{command}");
    }
}

#[test]
fn reloading_a_shared_file_does_not_replace_the_inactive_cursor() {
    use rv_core::{FileOptions, Loaded};
    use rv_engine::Effect;
    fn complete(editor: &mut Editor, effects: &[Effect], text: &str) {
        let [Effect::LoadFile { request, .. }] = effects else {
            panic!("{effects:?}")
        };
        editor.handle(Event::FileLoaded {
            request: *request,
            result: Ok(Loaded {
                text: text.into(),
                options: FileOptions::default(),
                readonly: false,
                meta: None,
                recovery: None,
                roundtrip_warning: false,
            }),
        });
    }
    let original_text = "alpha\n  beta\ncharlie\n  delta\ndelta again";
    for (text, remaining_cursor) in [(original_text, (4, 10)), ("alpha\nbeta", (1, 3))] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
        let opened = editor.open_file("shared".into());
        complete(&mut editor, &opened, original_text);
        keys(&mut editor, "5G$");
        editor.execute_ex("split");
        keys(&mut editor, "3G");
        let reloaded = editor.execute_ex("edit!");
        complete(&mut editor, &reloaded, text);
        editor.execute_ex("wincmd w");
        assert_eq!(editor.cursor(), remaining_cursor, "{text:?}");
    }
}

fn window_order(editor: &Editor) -> Vec<rv_engine::WindowId> {
    editor.window_areas().iter().map(|a| a.window).collect()
}

#[test]
fn rotations_move_windows_with_their_text_heights_cursors_and_edits() {
    let mut ed = editor();
    ed.execute_ex("set laststatus=0 | 6new | 3new");
    let order = window_order(&ed);
    keys(&mut ed, "ifirst");
    ed.handle(Event::Key(Key::Escape));
    let heights = ed
        .window_areas()
        .into_iter()
        .map(|a| (a.window, a.rows))
        .collect::<Vec<_>>();
    keys(&mut ed, "\x17r");
    assert_eq!(window_order(&ed), [order[2], order[0], order[1]]);
    assert_eq!(ed.active_window_id(), order[0]);
    assert_eq!(ed.buffer().text(), "first");
    assert!(ed.is_modified());
    assert_eq!(ed.cursor(), (0, 4));
    for area in ed.window_areas() {
        assert!(heights.contains(&(area.window, area.rows)));
    }
    ed.execute_ex("wincmd R");
    assert_eq!(window_order(&ed), order);
    keys(&mut ed, "2\x17\x12");
    assert_eq!(window_order(&ed), [order[1], order[2], order[0]]);
    ed.execute_ex("2wincmd R");
    assert_eq!(window_order(&ed), order);
}

#[test]
fn exchange_focuses_the_other_window_and_remembers_the_previous_one() {
    let mut ed = editor();
    ed.execute_ex("vnew | vnew");
    let order = window_order(&ed);
    ed.execute_ex("3wincmd x");
    assert_eq!(window_order(&ed), [order[2], order[1], order[0]]);
    assert_eq!(ed.active_window_id(), order[2]);
    keys(&mut ed, "\x17p");
    assert_eq!(ed.active_window_id(), order[0]);
    keys(&mut ed, "\x17\x18");
    assert_eq!(window_order(&ed), [order[2], order[0], order[1]]);
    assert_eq!(ed.active_window_id(), order[1]);
    ed.execute_ex("99wincmd x | wincmd r");
    assert!(ed.message().unwrap().starts_with("E16:"));
    keys(&mut ed, "99\x17x");
    assert_eq!(window_order(&ed), [order[2], order[0], order[1]]);
}

#[test]
fn moving_a_nested_window_affects_only_its_row_or_column() {
    let mut ed = editor();
    ed.execute_ex("tabnew | split | vsplit");
    let other_tab = ed.tab_layout(0).unwrap().clone();
    let order = window_order(&ed);
    ed.execute_ex("wincmd r");
    assert_eq!(window_order(&ed), [order[1], order[0], order[2]]);
    ed.execute_ex("wincmd b | wincmd r | wincmd t");
    assert!(ed.message().unwrap().starts_with("E443:"));
    assert_eq!(ed.active_window_id(), order[2]);
    ed.execute_ex("wincmd x");
    assert_eq!(ed.active_window_id(), order[2]);
    assert_eq!(window_order(&ed), [order[1], order[0], order[2]]);
    assert_eq!(ed.tab_layout(0), Some(&other_tab));
}

#[test]
fn full_rotations_and_missing_exchange_targets_allow_following_normal_keys() {
    let mut ed = editor();
    for split in [false, true] {
        if split {
            ed.execute_ex("split");
        }
        let order = window_order(&ed);
        let window = ed.active_window_id();
        for command in ["normal! 2\x17rl", "normal! 99\x17xl", "normal! 1\x17xl"] {
            keys(&mut ed, "0");
            let mut effects = ed.execute_ex(command);
            while effects == [rv_engine::Effect::ContinueInput] {
                effects = ed.handle(Event::ContinueInput);
            }
            assert!(effects.is_empty());
            assert_eq!(ed.cursor(), (0, 1), "{command:?}");
            assert_eq!(ed.active_window_id(), window);
            assert_eq!(window_order(&ed), order);
        }
    }
}

#[test]
fn rotation_in_a_tiny_terminal_preserves_every_window_after_resize() {
    let mut ed = editor();
    ed.execute_ex("vnew | vnew");
    let order = window_order(&ed);
    ed.handle(Event::Resize { cols: 2, rows: 3 });
    keys(&mut ed, "999999998\x17r");
    ed.handle(Event::Resize { cols: 80, rows: 24 });
    assert_eq!(window_order(&ed), [order[1], order[2], order[0]]);
    assert!(
        ed.window_areas()
            .iter()
            .all(|area| area.cols > 0 && area.rows > 0)
    );
    assert_eq!(ed.active_window_id(), order[0]);
}
