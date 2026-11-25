use rv_core::Pos;
use rv_engine::{Editor, Event, Key, RegisterName};
fn keys(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(if c == '\x1b' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
}
#[test]
fn marks_jump_to_exact_columns_or_the_first_nonblank() {
    for (input, cursor) in [("llmaj0`a", (0, 2)), ("llmaj0'a", (0, 0))] {
        let mut e = Editor::with_text("abc def\n  second\nlast".into());
        keys(&mut e, input);
        assert_eq!(e.cursor(), cursor);
        assert_eq!(e.buffer().mark('a'), Some(Pos { line: 0, byte: 2 }));
    }
}
#[test]
fn mark_motions_apply_the_operator_and_dot_uses_the_current_mark() {
    for (input, expected, reg) in [
        ("llmaj0d`a", "ab\n  second\nlast", "c def"),
        ("llmaj0d'a", "last", "abc def\n  second\n"),
        ("llmaj0c`aQ\x1b", "abQ\n  second\nlast", "c def"),
        ("llma0d`a.", "def\n  second\nlast", "c "),
    ] {
        let mut e = Editor::with_text("abc def\n  second\nlast".into());
        keys(&mut e, input);
        assert_eq!(e.buffer().text(), expected, "{input:?}");
        assert_eq!(
            e.register(RegisterName::new('"').unwrap())
                .unwrap()
                .text
                .as_str(),
            reg
        );
    }
}
#[test]
fn marks_after_edits_are_clamped_only_when_the_cursor_jumps() {
    let mut e = Editor::with_text("abcdef\nnext".into());
    keys(&mut e, "$ma0xxxx`a");
    assert_eq!(e.cursor(), (0, 1));
    assert_eq!(e.buffer().mark('a'), Some(Pos { line: 0, byte: 5 }));
}
#[test]
fn an_unset_mark_stops_generated_keys_but_allows_later_typed_input() {
    let mut e = Editor::with_text("abc".into());
    keys(&mut e, "qaiX\x1b`zix\x1bq@a\x1b");
    assert_eq!(e.buffer().text(), "XxXabc");
}

#[test]
fn a_single_line_mark_delete_updates_both_delete_histories() {
    let mut e = Editor::with_text("abcdef".into());
    keys(&mut e, "llma0d`a");
    for name in ['1', '-'] {
        assert_eq!(
            e.register(RegisterName::new(name).unwrap())
                .unwrap()
                .text
                .as_str(),
            "ab"
        );
    }
}

#[test]
fn uppercase_and_numbered_marks_support_exact_and_linewise_jumps() {
    for name in ['A', 'Z', '0', '9'] {
        for (prefix, expected) in [('`', (1, 2)), ('\'', (1, 2))] {
            let mut e = Editor::with_text("abc def\n  second\nlast".into());
            keys(&mut e, &format!("jllm{name}G{prefix}{name}"));
            assert_eq!(e.cursor(), expected, "{name} {prefix}");
            assert_eq!(e.buffer().mark(name), Some(Pos { line: 1, byte: 2 }));
        }
    }
}

#[test]
fn uppercase_marks_follow_history_instead_of_restoring_saved_positions() {
    let mut e = Editor::with_text("abc def\n  second\nlast".into());
    keys(&mut e, "jllmAddu");
    assert_eq!(e.buffer().mark('A'), Some(Pos { line: 2, byte: 2 }));
    keys(&mut e, "`A");
    assert_eq!(e.cursor(), (2, 2));
}

fn open(e: &mut Editor, name: &str, text: &str) {
    let rv_engine::Effect::LoadFile { request, .. } = e.open_file(name.into())[0] else {
        panic!("load")
    };
    e.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            recovery: None,
            text: text.into(),
            options: rv_core::FileOptions::default(),
            roundtrip_warning: false,
            meta: None,
        }),
    });
}

#[test]
fn file_marks_jump_between_loaded_buffers_and_are_unique_across_buffers() {
    let mut e = Editor::default();
    e.set_option("hidden", rv_engine::OptionValue::Bool(true))
        .unwrap();
    open(&mut e, "first", "abc def\n  second\nlast");
    let first = e.window(e.active_window_id()).unwrap().buffer_id();
    keys(&mut e, "jllmA");
    open(&mut e, "second", "  other\nend");
    let second = e.window(e.active_window_id()).unwrap().buffer_id();
    keys(&mut e, "`A");
    assert_eq!(e.window(e.active_window_id()).unwrap().buffer_id(), first);
    assert_eq!(e.cursor(), (1, 2));
    keys(&mut e, "mB");
    open(&mut e, "second", "  other\nend");
    keys(&mut e, "llmA`B`A");
    assert_eq!(e.window(e.active_window_id()).unwrap().buffer_id(), second);
    assert_eq!(e.cursor(), (0, 2));
}

#[test]
fn cross_buffer_mark_operators_and_jumps_from_modified_buffers_do_not_switch() {
    let mut e = Editor::default();
    open(&mut e, "first", "abc def\n  second\nlast");
    keys(&mut e, "jllmA");
    open(&mut e, "second", "  other\nend");
    let second = e.window(e.active_window_id()).unwrap().buffer_id();
    keys(&mut e, "d`A");
    assert_eq!(e.buffer().text(), "  other\nend");
    keys(&mut e, "iQ\x1b`A");
    assert_eq!(e.window(e.active_window_id()).unwrap().buffer_id(), second);
    assert_eq!(e.buffer().text(), "Q  other\nend");
}

#[test]
fn a_cross_file_visual_mark_jump_ends_the_selection_before_switching() {
    let mut e = Editor::default();
    open(&mut e, "first", "abc def\n  second\nlast");
    keys(&mut e, "jllmA");
    open(&mut e, "second", "  other\nend");
    keys(&mut e, "$v`A");
    assert_eq!(e.buffer().text(), "abc def\n  second\nlast");
    assert_eq!(e.mode(), rv_engine::Mode::Normal);
    assert_eq!(e.cursor(), (1, 2));
}

#[test]
fn leaving_a_buffer_updates_its_last_cursor_mark_for_a_later_file_mark_jump() {
    let mut e = Editor::default();
    open(&mut e, "first", "abc def\n  second\nlast");
    keys(&mut e, "jllmA");
    open(&mut e, "second", "  other\nend");
    keys(&mut e, "$`A");
    assert_eq!(e.mark('"'), Some(Pos { line: 1, byte: 2 }));
}
