use rv_engine::{Editor, Layout, Weight, WindowId};
use rv_ex::Executor;
use std::rc::Rc;

fn editor() -> Editor {
    Editor::with_text("one\ntwo\nthree".into()).with_ex_handler(Rc::new(Executor))
}

fn split(editor: &mut Editor, command: &str) -> WindowId {
    let previous = editor.active_window_id();
    assert!(editor.execute_ex(command).is_empty());
    assert_eq!(editor.message(), None, "{command}");
    let current = editor.active_window_id();
    assert_ne!(current, previous);
    current
}

fn leaf(window: WindowId) -> (Layout, Weight) {
    (Layout::Leaf(window), Weight::MIN)
}

#[test]
fn same_axis_splits_keep_one_ordered_group() {
    for command in ["sp", "vs"] {
        let mut editor = editor();
        let first = editor.active_window_id();
        let second = split(&mut editor, command);
        let third = split(&mut editor, command);
        let children = vec![leaf(third), leaf(second), leaf(first)];
        let expected = if command == "sp" {
            Layout::HSplit(children)
        } else {
            Layout::VSplit(children)
        };
        assert_eq!(editor.layout(), &expected);
        assert_eq!(
            editor.window(first).unwrap().buffer_id(),
            editor.window(third).unwrap().buffer_id()
        );
    }
}

#[test]
fn switching_the_split_axis_nests_only_the_active_leaf() {
    let mut horizontal = editor();
    let first = horizontal.active_window_id();
    let second = split(&mut horizontal, "split");
    let third = split(&mut horizontal, "vsplit");
    assert_eq!(
        horizontal.layout(),
        &Layout::HSplit(vec![
            (Layout::VSplit(vec![leaf(third), leaf(second)]), Weight::MIN),
            leaf(first),
        ])
    );

    let mut vertical = editor();
    let first = vertical.active_window_id();
    let second = split(&mut vertical, "vsplit");
    let third = split(&mut vertical, "split");
    assert_eq!(
        vertical.layout(),
        &Layout::VSplit(vec![
            (Layout::HSplit(vec![leaf(third), leaf(second)]), Weight::MIN),
            leaf(first),
        ])
    );
}

#[test]
fn splitbelow_and_splitright_put_the_new_window_after_the_active_window() {
    for (option, command) in [("splitbelow", "split"), ("splitright", "vsplit")] {
        let mut editor = editor();
        let first = editor.active_window_id();
        assert!(editor.execute_ex(&format!("set {option}")).is_empty());
        assert_eq!(editor.message(), None);
        let second = split(&mut editor, command);
        let children = vec![leaf(first), leaf(second)];
        let expected = if option == "splitbelow" {
            Layout::HSplit(children)
        } else {
            Layout::VSplit(children)
        };
        assert_eq!(editor.layout(), &expected);
    }
}

fn finish_load(editor: &mut Editor, effects: &[rv_engine::Effect], file: &str, text: &str) {
    use rv_core::{FileOptions, Loaded};
    use rv_engine::{Effect, Event};
    let [Effect::LoadFile { request, path }] = effects else {
        panic!("expected a load request, got {effects:?}");
    };
    assert_eq!(path, std::path::Path::new(file));
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            text: text.into(),
            options: FileOptions::default(),
            meta: None,
            readonly: false,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
}

#[test]
fn closing_a_loading_split_cancels_the_load_and_its_ex_continuation() {
    let mut editor = editor();
    let source = editor.active_window_id();
    let effects = editor.execute_ex("split incoming | delete");
    editor.close_window(false).unwrap();
    finish_load(&mut editor, &effects, "incoming", "from disk");
    assert_eq!(editor.active_window_id(), source);
    assert_eq!(editor.buffer().text(), "one\ntwo\nthree");
    assert!(!editor.command_is_pending());
}

#[test]
fn leaving_a_loading_split_does_not_run_its_trailing_edit_in_the_new_focus() {
    let mut editor = editor();
    let source = editor.active_window_id();
    let effects = editor.execute_ex("split incoming | delete");
    let split = editor.active_window_id();
    editor.focus_window(rv_engine::WindowFocus::Previous, None);
    assert_eq!(editor.active_window_id(), source);
    finish_load(&mut editor, &effects, "incoming", "from disk");
    assert_eq!(editor.buffer().text(), "one\ntwo\nthree");
    assert_eq!(
        editor.window(split).unwrap().buffer_id(),
        editor.window(source).unwrap().buffer_id()
    );
    assert!(!editor.command_is_pending());
}

fn editor_with_modified_file() -> Editor {
    let mut editor = editor();
    let effects = editor.open_file("source".into());
    finish_load(&mut editor, &effects, "source", "one\ntwo\nthree");
    editor.set_cursor(rv_core::Pos { line: 2, byte: 0 });
    for key in [
        rv_engine::Key::Char('i'),
        rv_engine::Key::Char('Z'),
        rv_engine::Key::Escape,
    ] {
        editor.handle(rv_engine::Event::Key(key));
    }
    assert!(editor.is_modified());
    editor
}

#[test]
fn a_file_split_preserves_the_modified_source_and_runs_the_continuation_after_loading() {
    for (command, line) in [
        ("split other | set number", 0),
        ("vsplit +2 other | set number", 1),
    ] {
        let mut editor = editor_with_modified_file();
        let old = editor.active_window_id();
        let source = editor.window(old).unwrap().buffer_id();
        let effects = editor.execute_ex(command);
        assert_ne!(editor.active_window_id(), old);
        assert_eq!(
            editor.option("number"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
        finish_load(&mut editor, &effects, "other", "four\nfive\nsix");
        assert_eq!(editor.cursor(), (line, 0));
        assert_eq!(
            editor.option("number"),
            Some(&rv_engine::OptionValue::Bool(true))
        );
        assert_eq!(editor.buffer().text(), "four\nfive\nsix");
        assert_eq!(
            editor.buffer_by_id(source).unwrap().text(),
            "one\ntwo\nZthree"
        );
        assert_eq!(editor.window(old).unwrap().cursor().line, 2);
        assert_eq!(
            editor.ex_filename('#'),
            Some(std::path::Path::new("source"))
        );
        assert!(!editor.is_modified());
    }
}

#[test]
fn a_split_of_the_current_path_preserves_the_unsaved_buffer() {
    let mut editor = editor_with_modified_file();
    let old = editor.active_window_id();
    let buffer = editor.window(old).unwrap().buffer_id();
    let current = split(&mut editor, "split source");
    assert_eq!(editor.window(current).unwrap().buffer_id(), buffer);
    assert_eq!(editor.buffer().text(), "one\ntwo\nZthree");
    assert!(editor.is_modified());
}

#[test]
fn a_file_split_reuses_an_open_buffer_with_its_unsaved_edits() {
    let mut editor = editor_with_modified_file();
    let source = editor.active_window_id();
    let effects = editor.execute_ex("split other");
    finish_load(&mut editor, &effects, "other", "four\nfive\nsix");
    let other = editor.active_window_id();
    editor.set_cursor(rv_core::Pos { line: 1, byte: 0 });
    for key in [
        rv_engine::Key::Char('i'),
        rv_engine::Key::Char('Y'),
        rv_engine::Key::Escape,
    ] {
        editor.handle(rv_engine::Event::Key(key));
    }

    let source_copy = split(&mut editor, "split source");
    assert_eq!(
        editor.window(source_copy).unwrap().buffer_id(),
        editor.window(source).unwrap().buffer_id()
    );
    assert_eq!(editor.cursor(), (0, 0));
    let other_copy = split(&mut editor, "split other");
    assert_eq!(
        editor.window(other_copy).unwrap().buffer_id(),
        editor.window(other).unwrap().buffer_id()
    );
    assert_eq!(editor.buffer().text(), "four\nYfive\nsix");
    assert!(editor.is_modified());
    assert_eq!(editor.cursor(), (0, 0));
    assert_eq!(editor.window(other).unwrap().cursor().line, 1);
    assert_eq!(editor.window(source).unwrap().cursor().line, 2);
}
