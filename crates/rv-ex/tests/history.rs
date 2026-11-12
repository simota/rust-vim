use rv_engine::{Editor, Effect, Event, ExHandler, Key};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::with_text("abcdef\nnext".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn input(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        let mut effects = editor.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
        while effects.contains(&Effect::ContinueInput) {
            effects = editor.handle(Event::ContinueInput);
        }
    }
}

#[test]
fn numeric_earlier_and_later_follow_change_numbers() {
    for (keys, text, cursor) in [
        ("xx:earlier\r", "bcdef\nnext", (0, 0)),
        ("xxx:earlier 2\r", "bcdef\nnext", (0, 0)),
        ("xxuu:later\r", "bcdef\nnext", (0, 0)),
        ("xxuu:later 2\r", "cdef\nnext", (0, 0)),
        ("xx:earlier 01\r", "bcdef\nnext", (0, 0)),
    ] {
        let mut editor = editor();
        input(&mut editor, keys);
        assert_eq!(editor.buffer().text(), text, "{keys:?}");
        assert_eq!(editor.cursor(), cursor, "{keys:?}");
    }
}

#[test]
fn numeric_history_traversal_crosses_old_and_new_branches() {
    for (keys, text, cursor) in [
        ("xxuiZ\x1b:earlier 1\r", "cdef\nnext", (0, 0)),
        ("xxuiZ\x1b:earlier 2\r", "bcdef\nnext", (0, 0)),
        ("xxuiZ\x1b:earlier 1\r:later 1\r", "Zbcdef\nnext", (0, 0)),
    ] {
        let mut editor = editor();
        input(&mut editor, keys);
        assert_eq!(editor.buffer().text(), text, "{keys:?}");
        assert_eq!(editor.cursor(), cursor, "{keys:?}");
    }
}

#[test]
fn zero_and_out_of_range_counts_preserve_or_clamp_the_target() {
    for (keys, text, cursor) in [
        ("xxx:earlier 0\r", "def\nnext", (0, 0)),
        ("xxx:earlier 20\r", "abcdef\nnext", (0, 0)),
        ("xxuu:later 20\r", "cdef\nnext", (0, 0)),
        ("xx:earlier 1\r:later 0\r", "bcdef\nnext", (0, 0)),
    ] {
        let mut editor = editor();
        input(&mut editor, keys);
        assert_eq!(editor.buffer().text(), text, "{keys:?}");
        assert_eq!(editor.cursor(), cursor, "{keys:?}");
    }
}

#[test]
fn invalid_history_counts_do_not_change_the_buffer_or_cursor() {
    for name in ["earlier", "later"] {
        for argument in ["-1", "+1", "2x", "0x1", "1.5", "2 3"] {
            let mut editor = editor();
            input(&mut editor, "xx");
            let text = editor.buffer().text();
            let cursor = editor.cursor();
            let result = rv_ex::Executor.execute(&mut editor, &format!("{name} {argument}"));
            assert!(result.is_err(), "{name} {argument}");
            assert_eq!(editor.buffer().text(), text, "{name} {argument}");
            assert_eq!(editor.cursor(), cursor, "{name} {argument}");
        }
    }
}

#[test]
fn invalid_history_argument_with_a_remaining_command_preserves_colon_register() {
    for (command, expected) in [
        ("earlier 1x", "earlier 1x"),
        ("earlier 1x|d", "set noignorecase"),
        ("earlier 1x|", "earlier 1x|"),
        ("later 1x|d", "set noignorecase"),
        ("set ignorecase|earlier 1x", "set ignorecase|earlier 1x"),
        ("set ignorecase|earlier 1x|d", "set noignorecase"),
        ("bogus|d", "bogus|d"),
        ("1earlier 1|d", "1earlier 1|d"),
        ("earlier! 1|d", "earlier! 1|d"),
    ] {
        let mut editor = editor();
        input(&mut editor, &format!(":set noignorecase\rxx:{command}\r"));
        assert_eq!(
            editor
                .register(rv_engine::RegisterName::new(':').unwrap())
                .unwrap()
                .text
                .as_str(),
            expected,
            "{command}"
        );
        assert_eq!(editor.buffer().text(), "cdef\nnext", "{command}");
    }
}

fn named_editor() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let Effect::LoadFile { request, .. } = editor.open_file("history.txt".into()).remove(0) else {
        panic!("load");
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            recovery: None,
            text: "abcdef\nnext".into(),
            options: rv_core::FileOptions::default(),
            roundtrip_warning: false,
            meta: None,
        }),
    });
    editor
}

fn input_with_saves(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        let mut effects = editor.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
        while !effects.is_empty() {
            let mut next = Vec::new();
            for effect in effects {
                match effect {
                    Effect::ContinueInput => next.extend(editor.handle(Event::ContinueInput)),
                    Effect::SaveFile {
                        request, snapshot, ..
                    } => next.extend(editor.handle(Event::FileSaved {
                        request,
                        result: Ok(rv_core::SavedMeta {
                            report: None,
                            new_file: false,
                            meta: rv_core::FileMeta {
                                modified: None,
                                len: snapshot.text().len() as u64,
                            },
                            version: snapshot.version(),
                        }),
                    })),
                    effect => panic!("unexpected effect: {effect:?}"),
                }
            }
            effects = next;
        }
    }
}

#[test]
fn file_counts_follow_saved_states_and_unsaved_changes() {
    for (keys, text) in [
        ("x:w\rx:earlier 1f\r", "bcdef\nnext"),
        ("x:w\rx:w\r:earlier 1f\r", "bcdef\nnext"),
        ("x:w\rx:w\r:earlier 2f\r", "abcdef\nnext"),
        ("xx:earlier 1f\r", "abcdef\nnext"),
        ("x:w\rxx:earlier 1f\r:later 1f\r", "def\nnext"),
        ("x:w\rx:w\rxx:earlier 2f\r", "bcdef\nnext"),
    ] {
        let mut editor = named_editor();
        input_with_saves(&mut editor, keys);
        assert_eq!(editor.buffer().text(), text, "{keys:?}");
    }
}

#[test]
fn zero_file_counts_and_repeated_saves_follow_native_targets() {
    for (keys, text) in [
        ("xx:earlier 0f\r", "abcdef\nnext"),
        ("x:w\rx:earlier 0f\r", "bcdef\nnext"),
        ("x:w\rx:later 0f\r", "bcdef\nnext"),
        ("x:w\r:w\rx:earlier 1f\r", "bcdef\nnext"),
        ("x:w\r:w\rx:earlier 2f\r", "abcdef\nnext"),
        ("x:w\r:w\rx:earlier 1f\r:later 1f\r", "cdef\nnext"),
    ] {
        let mut editor = named_editor();
        input_with_saves(&mut editor, keys);
        assert_eq!(editor.buffer().text(), text, "{keys:?}");
    }
}

#[test]
fn saving_inside_a_mapping_preserves_its_single_undo_group() {
    for keys in ["Q", "Qu", "Q:earlier 1f\r"] {
        let mut editor = named_editor();
        input_with_saves(&mut editor, ":nmap Q iA<Esc>:w<CR>iB<Esc>\r");
        input_with_saves(&mut editor, keys);
        let expected = if keys == "Q" {
            "BAabcdef\nnext"
        } else {
            "abcdef\nnext"
        };
        assert_eq!(editor.buffer().text(), expected, "{keys}");
        assert_eq!(editor.buffer().latest_undo_sequence(), 1);
        assert_eq!(editor.buffer().latest_undo_save_number(), 1);
    }
}

#[test]
fn equidistant_saved_states_follow_native_branch_walk_order() {
    let mut editor = named_editor();
    input_with_saves(&mut editor, "x:w\rx:w\r:w\rx:w\r:earlier 4f\r:later 2f\r");
    assert_eq!(editor.buffer().text(), "bcdef\nnext");
}

#[test]
fn maximum_history_counts_follow_native_signed_long_arithmetic() {
    for (keys, expected) in [
        ("xxxx:earlier 3\r:later 9223372036854775807\r", "cdef\nnext"),
        (":w\rxxuu:later 9223372036854775807f\r", "abcdef\nnext"),
        (
            "x:w\rx:w\rxx:earlier 2f\r:later 9223372036854775807f\r",
            "cdef\nnext",
        ),
        (
            "xxxx:earlier 3\r:later 999999999999999999999999999999\r",
            "cdef\nnext",
        ),
    ] {
        let mut editor = named_editor();
        input_with_saves(&mut editor, keys);
        assert_eq!(editor.buffer().text(), expected, "{keys:?}");
    }
}
