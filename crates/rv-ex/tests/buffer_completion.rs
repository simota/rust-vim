use rv_core::{FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key};
use rv_ex::Executor;
use std::rc::Rc;

fn editor() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    editor.execute_ex("set hidden");
    for (name, path) in [
        ("zulu", "zulu"),
        ("alpha", "alpha"),
        ("dir/beta", "dir/beta"),
        ("odd\\ name", "odd name"),
    ] {
        let effects = editor.execute_ex(&format!("edit {name}"));
        let [
            Effect::LoadFile {
                request,
                path: requested,
            },
        ] = effects.as_slice()
        else {
            panic!("expected load {path}, got {effects:?}");
        };
        assert_eq!(requested, std::path::Path::new(path));
        editor.handle(Event::FileLoaded {
            request: *request,
            result: Ok(Loaded {
                text: path.into(),
                options: FileOptions::default(),
                readonly: false,
                meta: None,
                recovery: None,
                roundtrip_warning: false,
            }),
        });
    }
    editor
}

fn keys(editor: &mut Editor, text: &str) {
    for key in text.chars() {
        editor.handle(Event::Key(Key::Char(key)));
    }
}

#[test]
fn buffer_names_complete_in_buffer_order_and_escape_spaces() {
    let mut editor = editor();
    keys(&mut editor, ":b ");
    for expected in ["b zulu", "b alpha", "b dir/beta", "b odd\\ name", "b "] {
        keys(&mut editor, "\t");
        assert_eq!(editor.command_line(), Some(expected));
    }
}

#[test]
fn buffer_completion_uses_path_tails_fallback_substrings_and_wildignorecase() {
    for (prefix, want) in [
        ("b bet", "b dir/beta"),
        ("b pha", "b alpha"),
        ("b odd\\ ", "b odd\\ name"),
        ("buffer BETA", "buffer dir/beta"),
    ] {
        let mut editor = editor();
        editor.execute_ex("set wildignorecase");
        keys(&mut editor, &format!(":{prefix}\t"));
        assert_eq!(editor.command_line(), Some(want), "{prefix}");
    }
}

#[test]
fn lastused_orders_by_latest_second_and_places_the_current_first_match_last() {
    let mut editor = editor();
    editor.execute_ex("set wildmode=full:lastused");
    for (second, target) in [(10, "zulu"), (11, "alpha"), (12, "dir/beta")] {
        editor.set_buffer_clock_seconds(second);
        editor.execute_ex(&format!("buffer {target}"));
    }

    keys(&mut editor, ":b ");
    for expected in ["b alpha", "b zulu", "b odd\\ name", "b dir/beta", "b "] {
        keys(&mut editor, "\t");
        assert_eq!(editor.command_line(), Some(expected));
    }
}

#[test]
fn lastused_in_a_later_stage_keeps_the_original_candidate_order() {
    let mut editor = editor();
    editor.execute_ex("set wildmode=list,full:lastused");
    for (second, target) in [(10, "zulu"), (11, "alpha"), (12, "dir/beta")] {
        editor.set_buffer_clock_seconds(second);
        editor.execute_ex(&format!("buffer {target}"));
    }
    keys(&mut editor, ":b \t");
    assert_eq!(editor.command_line(), Some("b "));
    for expected in ["b zulu", "b alpha", "b dir/beta", "b odd\\ name"] {
        keys(&mut editor, "\t");
        assert_eq!(editor.command_line(), Some(expected));
    }
}
