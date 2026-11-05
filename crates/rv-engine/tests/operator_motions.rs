use rv_core::{Buffer, Pos};
use rv_engine::{
    Editor, Event, Key, Mode, Motion, MotionKind, MotionResult, Operator, resolve_operator_motion,
};
fn keys(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        editor.handle(Event::Key(if c == '\u{1b}' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
}
#[test]
fn motion_ranges_are_pure_and_distinguish_exclusive_inclusive_and_linewise() {
    let buffer = Buffer::new("abc def\nxyz".into());
    let snapshot = buffer.snapshot();
    for (motion, count, expected) in [
        (
            Motion::Right,
            None,
            MotionResult {
                range: Pos { line: 0, byte: 0 }..Pos { line: 0, byte: 1 },
                kind: MotionKind::Exclusive,
            },
        ),
        (
            Motion::LineEnd,
            None,
            MotionResult {
                range: Pos { line: 0, byte: 0 }..Pos { line: 0, byte: 6 },
                kind: MotionKind::Inclusive,
            },
        ),
        (
            Motion::Down,
            None,
            MotionResult {
                range: Pos { line: 0, byte: 0 }..Pos { line: 1, byte: 0 },
                kind: MotionKind::Linewise,
            },
        ),
        (
            Motion::WordForward,
            Some(2),
            MotionResult {
                range: Pos { line: 0, byte: 0 }..Pos { line: 0, byte: 7 },
                kind: MotionKind::Exclusive,
            },
        ),
    ] {
        assert_eq!(
            resolve_operator_motion(&buffer, Pos::default(), motion, count, Operator::Delete),
            Some(expected)
        );
    }
    assert!(buffer.snapshot().shares_text(&snapshot));
    assert_eq!(buffer.version(), 0);
}
#[test]
fn operator_counts_multiply_and_cw_preserves_trailing_spaces() {
    let mut editor = Editor::with_text("a b c d e f g h".into());
    keys(&mut editor, "2d3w");
    assert_eq!(editor.buffer().text(), "g h");
    assert_eq!(editor.buffer().version(), 1);
    for (keys_, expected) in [
        ("cwX\u{1b}", "X bar"),
        ("ecwX\u{1b}", "foX bar"),
        ("eceX\u{1b}", "foX"),
        ("c2wX\u{1b}", "X"),
    ] {
        let mut editor = Editor::with_text("foo bar".into());
        keys(&mut editor, keys_);
        assert_eq!(editor.buffer().text(), expected);
        assert_eq!(editor.mode(), Mode::Normal);
    }
}
#[test]
fn final_dw_stops_at_line_end_but_an_earlier_count_can_cross_it() {
    let mut editor = Editor::with_text("foo bar\nbaz".into());
    keys(&mut editor, "wdw");
    assert_eq!(editor.buffer().text(), "foo \nbaz");
    assert_eq!(editor.registers()["-"], ["bar".to_owned(), "v".to_owned()]);
    let mut editor = Editor::with_text("foo bar\nbaz".into());
    keys(&mut editor, "w2dw");
    assert_eq!(editor.buffer().text(), "foo ");
    assert_eq!(
        editor.registers()["1"],
        ["bar\nbaz".to_owned(), "v".to_owned()]
    );
}
#[test]
fn reverse_and_vertical_motions_select_the_correct_rows_and_cursor() {
    let mut editor = Editor::with_text("abc\ndef\nghi".into());
    keys(&mut editor, "jdb");
    assert_eq!(editor.buffer().text(), "def\nghi");
    assert_eq!(
        editor.registers()["1"],
        ["abc\n".to_owned(), "V".to_owned()]
    );
    let mut editor = Editor::with_text("abc\ndef\nghi".into());
    keys(&mut editor, "Gdk");
    assert_eq!(editor.buffer().text(), "abc");
    assert_eq!(editor.cursor(), (0, 0));
}
#[test]
fn empty_change_can_enter_insert_without_changing_registers() {
    let mut editor = Editor::with_text("abc".into());
    keys(&mut editor, "c0X\u{1b}");
    assert_eq!(editor.buffer().text(), "Xabc");
    assert_eq!(editor.registers()["\""], [String::new(), String::new()]);
    let mut editor = Editor::with_text("abc".into());
    keys(&mut editor, "$dl");
    assert_eq!(editor.buffer().text(), "ab");
}
#[test]
fn operator_word_scanning_never_steps_past_the_final_empty_line() {
    for text in ["", "abc\n"] {
        for motion in [Motion::WordForward, Motion::WordEnd] {
            let buffer = Buffer::new(text.into());
            let pos = Pos {
                line: buffer.line_count() - 1,
                byte: 0,
            };
            let result =
                resolve_operator_motion(&buffer, pos, motion, Some(2), Operator::Yank).unwrap();
            assert_eq!(result.range, pos..pos);
        }
    }
}
#[test]
fn backward_word_distinguishes_initial_failure_from_reaching_the_first_word() {
    let mut editor = Editor::with_text("abc".into());
    keys(&mut editor, "cbX\u{1b}");
    assert_eq!(editor.buffer().text(), "abc");
    assert_eq!(editor.mode(), Mode::Normal);
    keys(&mut editor, "l9yb");
    assert_eq!(editor.cursor(), (0, 0));
    assert_eq!(editor.registers()["0"], ["a".to_owned(), "v".to_owned()]);
    let mut editor = Editor::with_text("\na".into());
    keys(&mut editor, "j2cbX\u{1b}");
    assert_eq!(editor.buffer().text(), "\na");
    assert_eq!(editor.mode(), Mode::Normal);
    assert_eq!(editor.cursor(), (0, 0));
    assert_eq!(editor.registers()["0"], [String::new(), String::new()]);
}
#[test]
fn uppercase_x_after_a_failed_change_is_a_normal_backward_deletion() {
    let mut editor = Editor::with_text("abc def".into());
    keys(&mut editor, "lcjX\u{1b}");
    assert_eq!(editor.buffer().text(), "bc def");
    assert_eq!(editor.cursor(), (0, 0));
    let mut editor = Editor::with_text("abcd".into());
    keys(&mut editor, "$2X");
    assert_eq!(editor.buffer().text(), "ad");
    assert_eq!(editor.cursor(), (0, 1));
    assert_eq!(editor.registers()["-"], ["bc".to_owned(), "v".to_owned()]);
}
#[test]
fn linewise_yank_moves_to_a_backward_target_in_the_same_line() {
    let mut editor = Editor::with_text("abc def".into());
    keys(&mut editor, "lygg");
    assert_eq!(editor.cursor(), (0, 0));
    assert_eq!(editor.buffer().version(), 0);
}

#[test]
fn inclusive_change_on_an_empty_row_records_empty_text_unless_the_buffer_is_empty() {
    let mut editor = Editor::with_text("\n".into());
    keys(&mut editor, "c$X\u{1b}");
    assert_eq!(editor.buffer().text(), "X\n");
    assert_eq!(editor.registers()["-"], [String::new(), "v".to_owned()]);
    let mut editor = Editor::default();
    keys(&mut editor, "c$X\u{1b}");
    assert_eq!(editor.registers()["-"], [String::new(), String::new()]);
}
#[test]
fn w_from_an_empty_row_stops_before_the_next_rows_indentation() {
    let mut editor = Editor::with_text("\n  abc".into());
    keys(&mut editor, "dw");
    assert_eq!(editor.buffer().text(), "  abc");
    assert_eq!(editor.cursor(), (0, 2));
    assert_eq!(editor.registers()["1"], ["\n".to_owned(), "V".to_owned()]);
}
#[test]
fn operator_endpoints_never_split_a_space_with_combining_marks() {
    let buffer = Buffer::new(" \u{301}abc".into());
    let result = resolve_operator_motion(
        &buffer,
        Pos { line: 0, byte: 5 },
        Motion::FirstNonBlank,
        None,
        Operator::Delete,
    )
    .unwrap();
    assert_eq!(result.range.start, Pos { line: 0, byte: 0 });
    assert!(
        buffer
            .line_content(0)
            .unwrap()
            .is_grapheme_boundary(result.range.start.byte)
    );
}
