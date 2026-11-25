use rv_core::{FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key};
use rv_ex::Executor;
use std::path::Path;
use std::rc::Rc;

const SOURCE: &str = "alpha\n  beta\ncharlie\n  delta\ndelta again";
const OTHER: &str = "other alpha\n  other beta\nother charlie\nother delta\nother end";

fn load(editor: &mut Editor, effects: &[Effect], path: &str, body: &str) {
    let [
        Effect::LoadFile {
            request,
            path: requested,
        },
    ] = effects
    else {
        panic!("expected a load of {path}, got {effects:?}");
    };
    assert_eq!(requested, Path::new(path));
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

fn editor() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    let effects = editor.open_file("source".into());
    load(&mut editor, &effects, "source", SOURCE);
    editor.execute_ex("clearjumps");
    editor
}

fn keys(editor: &mut Editor, input: &str) -> Vec<Effect> {
    input
        .chars()
        .flat_map(|key| {
            let key = if key == '\x1b' {
                Key::Escape
            } else {
                Key::Char(key)
            };
            editor.handle(Event::Key(key))
        })
        .collect()
}

#[test]
fn goes_back_and_forward_with_counts_and_preserves_the_departure_column() {
    let mut editor = editor();
    keys(&mut editor, "l4G2G$");
    for (input, cursor) in [("\x0f", (3, 2)), ("\x0f", (0, 1)), ("2\t", (1, 5))] {
        assert!(keys(&mut editor, input).is_empty());
        assert_eq!(editor.cursor(), cursor, "{input:?}");
    }
    keys(&mut editor, "42\x0f");
    assert_eq!(editor.cursor(), (1, 5));
}

#[test]
fn same_line_entries_keep_the_most_recent_column() {
    let mut editor = editor();
    keys(&mut editor, "4G2G4G$5G");
    keys(&mut editor, "\x0f");
    assert_eq!(editor.cursor(), (3, 6));
    keys(&mut editor, "\x0f");
    assert_eq!(editor.cursor(), (1, 2));
}

#[test]
fn a_split_copies_the_list_and_then_tracks_its_own_jumps() {
    let mut editor = editor();
    let original = editor.active_window_id();
    keys(&mut editor, "4G2G");
    editor.execute_ex("split");
    assert_ne!(editor.active_window_id(), original);
    keys(&mut editor, "5G\x0f");
    assert_eq!(editor.cursor(), (1, 2));
    editor.execute_ex("q");
    assert_eq!(editor.active_window_id(), original);
    assert_eq!(editor.cursor(), (1, 2));
    keys(&mut editor, "\x0f");
    assert_eq!(editor.cursor(), (3, 2));
}

#[test]
fn crosses_an_unloaded_buffer_and_restores_the_exact_cursor_after_reading() {
    let mut editor = editor();
    keys(&mut editor, "4G$");
    let opened = editor.execute_ex("edit other");
    load(&mut editor, &opened, "other", OTHER);
    keys(&mut editor, "3G$");
    let older_file = keys(&mut editor, "2\x0f");
    load(&mut editor, &older_file, "source", SOURCE);
    assert_eq!(editor.cursor(), (3, 6));
    let newer_file = keys(&mut editor, "\t");
    load(&mut editor, &newer_file, "other", OTHER);
    assert_eq!(editor.cursor(), (0, 0));
}

#[test]
fn jumps_lists_native_columns_and_the_current_history_index() {
    let mut editor = editor();
    keys(&mut editor, "l4G2G$\x0f");
    editor.execute_ex("jumps");
    assert_eq!(
        editor.history_output().unwrap().lines(),
        [
            " jump line  col file/text",
            "   1     1    1 alpha",
            ">  0     4    2 delta",
            "   1     2    5 beta",
        ]
    );
}

#[test]
fn clearjumps_clears_only_the_active_windows_history() {
    let mut editor = editor();
    keys(&mut editor, "4G2G");
    editor.execute_ex("split");
    editor.execute_ex("silent clearjumps");
    keys(&mut editor, "\x0f");
    assert_eq!(editor.cursor(), (1, 2));
    editor.execute_ex("q");
    keys(&mut editor, "\x0f");
    assert_eq!(editor.cursor(), (3, 2));
}

#[test]
fn line_insertion_shifts_jumps_in_all_windows_showing_the_buffer() {
    let mut editor = editor();
    keys(&mut editor, "4G2Ggg");
    editor.execute_ex("split");
    keys(&mut editor, "Onew\x1b\x0f");
    assert_eq!(editor.cursor(), (2, 2));
    editor.execute_ex("q");
    keys(&mut editor, "\x0f");
    assert_eq!(editor.cursor(), (2, 2));
}

#[test]
fn a_named_file_mark_reads_an_unloaded_buffer_before_jumping() {
    for (key, expected) in [("`A", (3, 6)), ("'A", (3, 2))] {
        let mut editor = editor();
        keys(&mut editor, "4G$mA");
        let opened = editor.execute_ex("edit other");
        load(&mut editor, &opened, "other", OTHER);
        let older_file = keys(&mut editor, key);
        load(&mut editor, &older_file, "source", SOURCE);
        assert_eq!(editor.cursor(), expected, "{key}");
        let previous = keys(&mut editor, "\x0f");
        load(&mut editor, &previous, "other", OTHER);
        assert_eq!(editor.cursor(), (0, 0), "{key}");
    }
}

#[test]
fn a_new_tab_copies_history_and_records_the_position_in_the_old_tab() {
    for named in [false, true] {
        let mut editor = editor();
        let original = editor.active_window_id();
        keys(&mut editor, "4G2G$");
        let effects = editor.execute_ex(if named { "tabnew other" } else { "tabnew" });
        if named {
            load(&mut editor, &effects, "other", OTHER);
        } else {
            assert!(effects.is_empty());
        }
        assert_eq!(editor.ex_filename('#'), Some(Path::new("source")));
        keys(&mut editor, "\x0f");
        assert_eq!(editor.ex_filename('%'), Some(Path::new("source")));
        assert_eq!(editor.cursor(), (1, 5));
        editor.execute_ex("tabprevious");
        assert_eq!(editor.active_window_id(), original);
        assert_eq!(editor.cursor(), (1, 5));
        keys(&mut editor, "\x0f");
        assert_eq!(editor.cursor(), (3, 2));
    }
}

#[test]
fn window_option_defaults_follow_the_window_across_buffer_changes() {
    use rv_engine::OptionValue::{Bool, Int};
    let mut editor = editor();
    editor.execute_ex("setglobal number numberwidth=7");
    let opened = editor.execute_ex("tabnew other");
    load(&mut editor, &opened, "other", OTHER);
    assert_eq!(editor.option("number"), Some(&Bool(true)));
    assert_eq!(editor.option("numberwidth"), Some(&Int(7)));
    editor.execute_ex("setglobal nonumber numberwidth=3");
    assert_eq!(editor.global_option("number"), Some(&Bool(false)));
    assert_eq!(editor.option("number"), Some(&Bool(true)));
    editor.execute_ex("tabprevious");
    assert_eq!(editor.global_option("number"), Some(&Bool(true)));
    assert_eq!(editor.global_option("numberwidth"), Some(&Int(7)));
    assert_eq!(editor.option("number"), Some(&Bool(false)));
    let opened = editor.execute_ex("edit third");
    load(&mut editor, &opened, "third", OTHER);
    assert_eq!(editor.option("number"), Some(&Bool(true)));
    assert_eq!(editor.option("numberwidth"), Some(&Int(7)));
}

#[test]
fn scroll_uses_the_pane_height_and_its_own_global_template() {
    use rv_engine::OptionValue::Int;
    for (command, expected) in [("split", 5), ("vsplit", 11)] {
        let mut editor = editor();
        editor.execute_ex("setglobal scroll=7");
        assert_eq!(editor.option("scroll"), Some(&Int(11)));
        editor.execute_ex(command);
        assert_eq!(editor.option("scroll"), Some(&Int(expected)));
        assert_eq!(editor.global_option("scroll"), Some(&Int(0)));
        editor.execute_ex("setglobal scroll=3");
        assert_eq!(editor.option("scroll"), Some(&Int(expected)));
        assert_eq!(editor.global_option("scroll"), Some(&Int(3)));
        editor.execute_ex("q");
        assert_eq!(editor.global_option("scroll"), Some(&Int(7)));
    }
}
