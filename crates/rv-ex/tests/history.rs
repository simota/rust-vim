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
