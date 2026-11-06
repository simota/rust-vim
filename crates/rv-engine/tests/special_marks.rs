use rv_core::Pos;
use rv_engine::{Editor, Event, Key};
fn keys(e: &mut Editor, text: &str) {
    for c in text.chars() {
        e.handle(Event::Key(if c == '\x1b' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
}
#[test]
fn normal_operations_record_their_bounds_and_change_position() {
    for (input, start, end, changed) in [
        ("jllx", (1, 2), (1, 2), Some((1, 2))),
        ("jllxx", (1, 2), (1, 2), Some((1, 2))),
        ("jll dd", (1, 2), (1, 2), Some((1, 0))),
        ("jyy", (1, 0), (1, i32::MAX as usize - 1), None),
        ("jllrQ", (1, 2), (1, 2), Some((1, 2))),
        ("jllcwQ\x1b", (1, 2), (1, 3), Some((1, 2))),
    ] {
        let input = input.replace(' ', "");
        let mut e = Editor::with_text("abc def\n  second\nlast".into());
        keys(&mut e, &input);
        let pos = |(line, byte)| Pos { line, byte };
        assert_eq!(e.mark('['), Some(pos(start)), "{input} start");
        assert_eq!(e.mark(']'), Some(pos(end)), "{input} end");
        assert_eq!(e.mark('.'), changed.map(pos), "{input} change");
    }
}
#[test]
fn insert_exit_and_history_have_distinct_special_positions() {
    let mut e = Editor::with_text("abc".into());
    keys(&mut e, "iXY\x1b");
    assert_eq!(e.mark('^'), Some(Pos { line: 0, byte: 2 }));
    assert_eq!(e.mark('.'), Some(Pos { line: 0, byte: 1 }));
    keys(&mut e, "u");
    assert_eq!(e.mark('^'), Some(Pos { line: 0, byte: 2 }));
    assert_eq!(e.mark('.'), Some(Pos::default()));
}

#[test]
fn replacement_preserves_registers_and_records_count_newline_and_history() {
    for (text, input, expected, cursor) in [
        ("abcdef", "2rQ", "QQcdef", (0, 1)),
        ("abcdef", "9rQ", "abcdef", (0, 0)),
        ("abcdef", "3r\r", "\ndef", (1, 0)),
        ("日本語abc", "2r日", "日日語abc", (0, 3)),
        ("éabc", "rQ", "Qabc", (0, 0)),
        ("abcdef", "2rQ.u\x12", "QQQdef", (0, 1)),
    ] {
        let mut e = Editor::with_text(text.into());
        keys(&mut e, input);
        assert_eq!(e.buffer().text(), expected, "{input:?}");
        assert_eq!(e.cursor(), cursor, "{input:?}");
        assert!(
            e.register(rv_engine::RegisterName::new('1').unwrap())
                .is_none()
        );
    }
}

#[test]
fn context_marks_swap_jump_positions_and_preserve_explicit_no_move_marks() {
    for (input, cursor, context) in [
        ("jG", (2, 0), (1, 0)),
        ("jgg", (0, 0), (1, 0)),
        ("jllm'G``", (1, 2), (2, 0)),
        ("jllm`G''", (1, 2), (2, 0)),
        ("llmaG`a", (0, 2), (2, 0)),
        ("jllm'", (1, 2), (1, 2)),
        ("jllm'G````", (2, 0), (1, 2)),
        ("iXY\x1bu", (0, 0), (0, 1)),
    ] {
        let mut e = Editor::with_text("abc def\n  second\nlast".into());
        keys(&mut e, input);
        assert_eq!(e.cursor(), cursor, "{input:?}");
        for name in ['\'', '`'] {
            assert_eq!(
                e.mark(name),
                Some(Pos {
                    line: context.0,
                    byte: context.1
                }),
                "{input:?}"
            );
        }
    }
}

#[test]
fn a_single_line_delete_keeps_its_original_column_for_undo() {
    let mut e = Editor::with_text("abc def\n  second\nlast".into());
    keys(&mut e, "jllmAddu");
    assert_eq!(e.cursor(), (1, 2));
    keys(&mut e, "\x12");
    assert_eq!(e.cursor(), (1, 2));
}

#[test]
fn an_empty_put_records_the_attempted_operator_position() {
    let mut e = Editor::with_text("abc def\n  second\nlast".into());
    keys(&mut e, "jllp");
    for name in ['[', ']'] {
        assert_eq!(e.mark(name), Some(Pos { line: 1, byte: 2 }));
    }
}

#[test]
fn a_space_motion_changes_the_previous_context_saved_by_redo() {
    let mut e = Editor::with_text("abc def\n  second\nlast".into());
    keys(&mut e, "jllmAdd u\x12");
    assert_eq!(e.mark('\''), Some(Pos { line: 1, byte: 1 }));
}

#[test]
fn a_default_last_cursor_mark_is_not_invalidated_by_editing_the_first_line() {
    let mut e = Editor::with_text("abc\nnext".into());
    keys(&mut e, "ddu\x12");
    assert_eq!(e.mark('"'), Some(Pos::default()));
}

#[test]
fn replacement_sets_the_last_insert_register_without_yanking() {
    for input in ["2rQ", "2rQu\x12"] {
        let mut e = Editor::with_text("abcdef".into());
        keys(&mut e, input);
        assert_eq!(e.special_registers()["."], ["Q", "v"]);
    }
}

#[test]
fn a_linewise_put_records_inserted_text_bounds_and_change_start() {
    let mut e = Editor::with_text("abc def\n  second\nlast".into());
    keys(&mut e, "yyp");
    assert_eq!(e.mark('['), Some(Pos { line: 1, byte: 0 }));
    assert_eq!(e.mark(']'), Some(Pos { line: 1, byte: 6 }));
    assert_eq!(e.mark('.'), Some(Pos { line: 1, byte: 0 }));
}

#[test]
fn loading_indented_text_sets_context_to_the_first_nonblank_without_moving_cursor() {
    for (text, byte) in [("  abc", 2), ("   ", 2), ("\t", 0), ("\t abc", 2)] {
        let e = Editor::with_text(text.into());
        assert_eq!(e.cursor(), (0, 0));
        assert_eq!(e.mark('\''), Some(Pos { line: 0, byte }));
    }
}

#[test]
fn a_normal_exclusive_yank_observes_its_motion_endpoint() {
    let mut e = Editor::with_text("abc def".into());
    keys(&mut e, "y ");
    assert_eq!(e.mark(']'), Some(Pos { line: 0, byte: 1 }));
}

#[test]
fn a_first_counted_motion_checks_the_initial_previous_context() {
    let mut e = Editor::with_text("\t abc\nnext".into());
    keys(&mut e, "2 ");
    assert_eq!(e.mark('\''), Some(Pos::default()));
}

#[test]
fn a_yank_wrapping_to_the_next_line_start_ends_at_the_last_byte() {
    let mut e = Editor::with_text("abc def\nnext".into());
    keys(&mut e, "$2y ");
    assert_eq!(e.mark(']'), Some(Pos { line: 0, byte: 6 }));
}

#[test]
fn put_history_keeps_the_preliminary_empty_undo_reservation() {
    let mut e = Editor::with_text("abc def\n  second\nlast".into());
    keys(&mut e, "yypu\x12");
    assert_eq!(e.mark(']'), Some(Pos { line: 2, byte: 0 }));
    let mut e = Editor::with_text("".into());
    keys(&mut e, "yypu");
    assert_eq!(e.mark('['), Some(Pos::default()));
    assert_eq!(e.mark('\''), None);
}

#[test]
fn undo_of_an_empty_delete_and_change_uses_the_saved_line_only() {
    for input in ["jllxu", "jllxu\x12", "jllcwQ\x1bu", "jllcwQ\x1bu\x12"] {
        let mut e = Editor::with_text("\t abc\n\nlong last".into());
        keys(&mut e, input);
        for name in ['[', ']', '.'] {
            assert_eq!(
                e.mark(name),
                Some(Pos { line: 1, byte: 0 }),
                "{input:?} {name}"
            );
        }
    }
    let mut e = Editor::with_text("".into());
    keys(&mut e, "yypu");
    assert_eq!(e.mark('.'), Some(Pos { line: 1, byte: 0 }));
}
