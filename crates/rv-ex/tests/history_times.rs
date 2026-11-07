use rv_engine::{Editor, Effect, Event, ExHandler, Key};
use std::rc::Rc;

fn editor() -> Editor {
    Editor::with_text("abcdef\nnext".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}

fn input(editor: &mut Editor, keys: &str, clock: &[(usize, isize)]) {
    for (index, c) in keys.chars().enumerate() {
        if let Some((_, time)) = clock.iter().find(|(at, _)| *at == index) {
            editor.set_time(*time);
        }
        let mut effects = editor.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
        while !effects.is_empty() {
            assert!(
                effects
                    .iter()
                    .all(|effect| *effect == Effect::ContinueInput)
            );
            effects = editor.handle(Event::ContinueInput);
        }
    }
}

fn assert_case(
    keys: &str,
    clock: &[(usize, isize)],
    text: &str,
    time: isize,
    cursor: (usize, usize),
) {
    let mut editor = editor();
    input(&mut editor, keys, clock);
    assert_eq!(editor.buffer().text(), text, "{keys:?}");
    assert_eq!(editor.buffer().undo_time(), time, "{keys:?}");
    assert_eq!(editor.cursor(), cursor, "{keys:?}");
}

#[test]
fn seconds_minutes_hours_and_days_match_controlled_native_time() {
    assert_case(
        "xxx:earlier 1s\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "cdef\nnext",
        1020,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 10s\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "bcdef\nnext",
        1010,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 11s\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "bcdef\nnext",
        1010,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 20s\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "abcdef\nnext",
        1000,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 21s\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "abcdef\nnext",
        1000,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 0s\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "def\nnext",
        1021,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 20s\r:later 10s\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "cdef\nnext",
        1010,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 1m\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "abcdef\nnext",
        1000,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 1h\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "abcdef\nnext",
        1000,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 1d\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "abcdef\nnext",
        1000,
        (0, 0),
    );
}

#[test]
fn same_second_changes_use_the_outer_history_sequence() {
    assert_case(
        "xxx:earlier 1s\r",
        &[(0, 1000)],
        "abcdef\nnext",
        1000,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 1s\r:later 1s\r",
        &[(0, 1000)],
        "def\nnext",
        1000,
        (0, 0),
    );
}

#[test]
fn large_time_counts_keep_native_unit_multiplication_and_target_wrap() {
    assert_case(
        "xxx:earlier 9223372036854775807m\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "def\nnext",
        1021,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 9223372036854775807h\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "def\nnext",
        1021,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 9223372036854775807d\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "def\nnext",
        1021,
        (0, 0),
    );
    assert_case(
        "xxx:later 9223372036854775807m\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "abcdef\nnext",
        1000,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 9223372036854775807s\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "abcdef\nnext",
        1000,
        (0, 0),
    );
    assert_case(
        "xxx:later 9223372036854775807s\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "def\nnext",
        1021,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 1d\r:later 9223372036854775807s\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "bcdef\nnext",
        1000,
        (0, 0),
    );
    assert_case(
        "xxx:earlier 1d\r:later 9223372036854775807m\r",
        &[(0, 1000), (1, 1010), (2, 1020)],
        "abcdef\nnext",
        1000,
        (0, 0),
    );
}

#[test]
fn invalid_time_arguments_preserve_text_cursor_and_history_time() {
    for name in ["earlier", "later"] {
        for argument in ["s", "-1s", "+1s", "1sm", "1 s", "1S", "1.5s", "1ms"] {
            let mut editor = editor();
            input(&mut editor, "xxx", &[(0, 1000), (1, 1010), (2, 1020)]);
            let result = rv_ex::Executor.execute(&mut editor, &format!("{name} {argument}"));
            assert!(result.is_err(), "{name} {argument}");
            assert_eq!(editor.buffer().text(), "def\nnext");
            assert_eq!(editor.buffer().undo_time(), 1021);
            assert_eq!(editor.cursor(), (0, 0));
        }
    }
}

#[test]
fn clock_adjustments_keep_native_closest_time_sentinels() {
    assert_case(
        "xxx:earlier 20s\r:later 10s\r",
        &[(0, 1000), (1, 1010), (2, 1020), (16, 1009)],
        "bcdef\nnext",
        1000,
        (0, 0),
    );
    assert_case(
        "xu:later 1s\r",
        &[(0, 1010), (2, 1009)],
        "abcdef\nnext",
        1010,
        (0, 0),
    );
}

#[test]
fn stopping_before_an_alternate_branch_keeps_native_sequence_and_redo() {
    for (keys, text, sequence, time) in [
        ("xxuiZ\x1buiY\x1b:earlier 10s\r", "bcdef\nnext", 2, 1030),
        (
            "xxuiZ\x1buiY\x1b:earlier 10s\r\x12",
            "Zbcdef\nnext",
            3,
            1020,
        ),
        (
            "xxuiZ\x1buiY\x1b:earlier 10s\r:later 1\r",
            "Zbcdef\nnext",
            3,
            1020,
        ),
        (
            "xxuiZ\x1buiY\x1b:earlier 10s\r:earlier 1\r",
            "bcdef\nnext",
            2,
            1030,
        ),
    ] {
        let mut editor = editor();
        input(
            &mut editor,
            keys,
            &[(0, 1000), (1, 1010), (3, 1020), (7, 1030)],
        );
        assert_eq!(editor.buffer().text(), text, "{keys:?}");
        assert_eq!(editor.buffer().undo_sequence(), sequence, "{keys:?}");
        assert_eq!(editor.buffer().latest_undo_sequence(), 4);
        assert_eq!(editor.buffer().undo_time(), time, "{keys:?}");
        assert_eq!(editor.buffer().undo_save_number(), 0);
        assert_eq!(editor.buffer().latest_undo_save_number(), 0);
    }
}
