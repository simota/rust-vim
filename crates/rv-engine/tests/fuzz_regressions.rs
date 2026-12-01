//! Differences from pinned Vim 8.2.3995 found by `scripts/differential-fuzz.py`
//! (docs/bug-ledger.md). Every expected value was observed in Vim through
//! `scripts/differential.py`; the ledger ID is in each test name.
use rv_core::Pos;
use rv_engine::{Editor, Event, Key, Mode};

fn keys(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(match c {
            '\x1b' => Key::Escape,
            '\r' | '\n' => Key::Enter,
            '\x7f' => Key::Backspace,
            c => Key::Char(c),
        }));
    }
}

fn run(text: &str, input: &str) -> Editor {
    let mut editor = Editor::with_text(text.into());
    keys(&mut editor, input);
    editor
}

fn pos(line: usize, byte: usize) -> Option<Pos> {
    Some(Pos { line, byte })
}

fn native_mark(editor: &Editor, name: char) -> Option<(usize, usize)> {
    let mark = editor.mark(name)?;
    Some((mark.line, editor.buffer().native_byte_column(mark)?))
}

#[test]
fn b01_visual_colon_moves_the_cursor_to_the_start_of_the_area() {
    for (text, input, cursor) in [
        ("one\ntwo\nthree", "Vj:\x1b", (0, 0)),
        ("one two\ntwo\nthree", "wvj:\x1b", (0, 4)),
        ("one two\ntwo", "wVj:\x1b", (0, 0)),
        ("one\ntwo\nthree", "jVk:\x1b", (0, 0)),
        // A cursor past the end of the line in Visual mode stays there.
        ("one\nab two", "jwvk:\x1b", (0, 3)),
    ] {
        let editor = run(text, input);
        assert_eq!(editor.mode(), Mode::Normal, "{input:?}");
        assert_eq!(editor.cursor(), cursor, "{text:?} {input:?}");
    }
}

#[test]
fn b02_a_failed_ctrl_a_is_the_repeated_change_and_an_undo_step() {
    assert_eq!(run("long last", "x\x01.").buffer().text(), "ong last");
    assert_eq!(run("long last", "x\x01u").buffer().text(), "ong last");
    assert_eq!(run("long last", "x\x01uu").buffer().text(), "long last");
    assert_eq!(run("long 1", "x\x01.").buffer().text(), "ong 3");
}

#[test]
fn b03_case_operators_on_an_empty_exclusive_region_in_column_zero() {
    assert_eq!(run("X", "gu0").buffer().text(), "x");
    assert_eq!(run("X", "gu5|").buffer().text(), "x");
    assert_eq!(run("XY", "gu^").buffer().text(), "xY");
    let editor = run("AB\nXYZ\nQ", "jgu0");
    assert_eq!(editor.buffer().text(), "AB\nxyz\nQ");
    assert_eq!(native_mark(&editor, ']'), Some((0, 2)));
    assert_eq!(editor.mark('.'), pos(1, 0));
    // Not in column 0: the region stays empty.
    assert_eq!(run("XYZ", "lgu2|").buffer().text(), "XYZ");
}

#[test]
fn b04_paragraph_backward_in_a_one_line_buffer_ends_on_the_last_character() {
    assert_eq!(run("foo", "{").cursor(), (0, 2));
    assert_eq!(run("foo", "$d{").buffer().text(), "fo");
    assert_eq!(run("foo-bar 12", "g~{").buffer().text(), "FOO-BAR 12");
    assert_eq!(run("a\nb", "j{").cursor(), (0, 0));
}

#[test]
fn b05_join_cursor_on_the_last_line_and_after_undo() {
    assert_eq!(run("ab cd", "wvJ").cursor(), (0, 3));
    assert_eq!(run("ab cd", "wvgJ").cursor(), (0, 3));
    assert_eq!(run("ab cd", "w3J").cursor(), (0, 0));
    assert_eq!(run("ab\ncd", "lvjJu").cursor(), (0, 1));
    assert_eq!(run("ab\ncd", "jlVkJu").cursor(), (0, 1));
    let editor = run("a\nb\nc", "jlVJ.");
    assert_eq!(editor.buffer().text(), "a\nb c");
    assert_eq!(editor.cursor(), (1, 1));
}

#[test]
fn b06_linewise_case_operators_keep_the_cursor_column() {
    for input in ["l2g~~", "lg~j", "lgUG", "jlVk~", "jlguk"] {
        assert_eq!(run("abc\nlong last", input).cursor(), (0, 1), "{input:?}");
    }
    assert_eq!(run("abc\nlong last", "lg~~").cursor(), (0, 0));
}

#[test]
fn b07_shift_marks_and_undo_cursor() {
    let editor = run("abc\nlong last", "l>j");
    assert_eq!(native_mark(&editor, '['), Some((0, 1)));
    let editor = run("mn op qr\nlast", "3Aab\x1b2<<");
    assert_eq!(native_mark(&editor, '['), Some((0, 13)));
    // '] is the last byte of the line, inside the multibyte ñ.
    let editor = run("é ü ñ", ">>");
    assert_eq!(native_mark(&editor, ']'), Some((0, 8)));
    assert_eq!(run("end", "l>>u").cursor(), (0, 0));
    assert_eq!(run("abc\nxyz", "jl>ku").cursor(), (0, 1));
}

#[test]
fn b08_ctrl_a_reports_the_change_in_column_zero() {
    assert_eq!(run("foo 12", "\x01").mark('.'), pos(0, 0));
}

#[test]
fn b09_b10_replace_mode_change_marks() {
    assert_eq!(run("foo", "Rxy\x7f\x7f\x1b").mark('.'), pos(0, 0));
    assert_eq!(run("foo", "R日本\x7f\x7f\x1b").mark('.'), pos(0, 0));
    assert_eq!(run("x", "2Rab\x1b").mark('.'), pos(0, 3));
    assert_eq!(run("xyz", "Rab\x1b.").mark('.'), pos(0, 2));
}

#[test]
fn b11_visual_replace_reports_the_change_at_the_start() {
    assert_eq!(run("abc def", "wVr*").mark('.'), pos(0, 0));
    assert_eq!(run("abc", "lvlr*").mark('.'), pos(0, 1));
    assert_eq!(run("abc\nde", "lvjr*").mark('.'), pos(0, 1));
    let editor = run("", "Vr*");
    assert_eq!(editor.mark('.'), None);
    assert_eq!(editor.mark(']'), None);
}

#[test]
fn b12_visual_put_selects_the_put_text_for_gv() {
    let editor = run("one two", "yiwwvlp");
    assert_eq!(native_mark(&editor, '<'), Some((0, 4)));
    assert_eq!(native_mark(&editor, '>'), Some((0, 6)));
    // An empty register still sets '[ '] '< '> to the cursor (E353).
    let editor = run("abc", "$vp");
    for name in ['<', '>', '[', ']'] {
        assert_eq!(native_mark(&editor, name), Some((0, 1)), "{name}");
    }
    let editor = run("long last", "vawP");
    assert_eq!(native_mark(&editor, '>'), Some((0, 0)));
}

#[test]
fn b13_a_linewise_case_operator_ends_on_an_empty_last_line() {
    let editor = run("  \t d\n\n", "gu2j");
    assert_eq!(editor.mark(']'), pos(2, 0));
}

#[test]
fn b14_insert_after_ctrl_o_keeps_the_previous_insert_until_typing() {
    let editor = run("abcd\nefgh", "iab\x0f0\x1bj.");
    assert_eq!(editor.buffer().text(), "ababcd\nabefgh");
    assert_eq!(editor.special_registers()["."][0], "ab");
    let editor = run("abcd\nefgh", "iab\x0f$\x1b");
    assert_eq!(native_mark(&editor, '['), Some((0, 0)));
    assert_eq!(native_mark(&editor, ']'), Some((0, 2)));
    // Typing after the restart starts a new insert.
    let editor = run("abcd\nefgh", "iab\x0f0cd\x1bj.");
    assert_eq!(editor.buffer().text(), "cdababcd\necdfgh");
}

#[test]
fn b15_insert_indent_keys_move_the_insert_start_and_report_the_line() {
    let editor = run("\ta b", "$i\x04\x1b");
    assert_eq!(native_mark(&editor, '['), Some((0, 2)));
    assert_eq!(editor.mark('.'), pos(0, 0));
    let editor = run("a b", "$2i\x14\x1b");
    assert_eq!(native_mark(&editor, '['), Some((0, 4)));
}

#[test]
fn b16_the_pc_mark_is_checked_when_insert_mode_ends() {
    assert_eq!(run("  ab", "Ax\x04\x1b").mark('\''), pos(0, 0));
}

#[test]
fn b17_the_startup_position_is_in_the_jump_list() {
    let mut editor = Editor::with_text("ab".into());
    editor.record_startup_jump();
    keys(&mut editor, "l\x0fx");
    assert_eq!(editor.buffer().text(), "b");
    let mut editor = Editor::with_text("ab\ncd".into());
    editor.record_startup_jump();
    keys(&mut editor, "G\x0f\x0fx");
    assert_eq!(editor.buffer().text(), "b\ncd");
}

#[test]
fn b20_visual_inner_block_grows_from_a_single_position_as_in_8_2() {
    for (text, input, expected) in [
        ("x [a[b]c] y", "5lvi[d", "x [] y"),
        ("x {a{b}c} y", "5lvi{d", "x {} y"),
        ("x <a<b>c> y", "5lvi<d", "x <> y"),
        ("x (a(b)c) y", "5lvi(d", "x () y"),
        ("x [a[bb]c] y", "5lvi[d", "x [a[]c] y"),
    ] {
        assert_eq!(
            run(text, input).buffer().text(),
            expected,
            "{text:?} {input:?}"
        );
    }
}

#[test]
fn b21_a_repeated_characterwise_visual_join_starts_at_the_replayed_end() {
    // The join fails on the last line; the cursor goes to the replayed end
    // (column 0), which is before the old cursor.
    let editor = run("日本語 テキスト\nかな", "vjJ.");
    assert_eq!(editor.buffer().text(), "日本語 テキスト かな");
    assert_eq!(editor.cursor(), (0, 0));
}

#[test]
fn b22_a_deletion_after_ctrl_o_leaves_the_cursor_past_the_end_of_the_line() {
    // check_cursor_col() allows the column after the line while restart_edit
    // is set, so Insert mode resumes after the last character.
    assert_eq!(run("abcd", "$i\x0fxx\x1b").buffer().text(), "abcx");
    let editor = run("x\ty", "wi\x0fx\x1b");
    assert_eq!(editor.buffer().text(), "x\t");
    assert_eq!(editor.cursor(), (0, 1));
    assert_eq!(run("abcd", "lli\x0fD\x1b").cursor(), (0, 1));
    assert_eq!(run("ab cd", "wi\x0fdwZ\x1b").buffer().text(), "ab Z");
}

#[test]
fn b23_insert_resumes_after_the_last_character_when_curswant_is_further_right() {
    assert_eq!(
        run("abcdef\nab", "4li\x0fjZ\x1b").buffer().text(),
        "abcdef\nabZ"
    );
    assert_eq!(
        run("abcd\nab", "lli\x0fjZ\x1b").buffer().text(),
        "abcd\nabZ"
    );
}

#[test]
fn b27_inner_paragraph_after_a_counted_characterwise_v_selects_lines() {
    // current_par() extends only an area spanning lines (or a linewise one
    // whose paragraph starts on the cursor line); `3v` stays on one line.
    assert_eq!(run("one two.three", "3vipd").buffer().text(), "");
    assert_eq!(run("one two.three\n\nx", "2vipd").buffer().text(), "\nx");
    assert_eq!(run("a\n\nb\n\nc", "Vipipd").buffer().text(), "\nc");
}

#[test]
fn b28_a_count_before_z_scrolling_keeps_the_byte_column_and_is_a_jump() {
    let editor = run("abc\ndefgh", "$2zz");
    assert_eq!(editor.cursor(), (1, 2));
    assert_eq!(editor.mark('\''), pos(0, 2));
    // curswant is kept: `j` after `$2zz` goes to the end of the next line.
    assert_eq!(run("abc\ndefgh\nxyz12345", "$2zzj").cursor(), (2, 7));
    assert_eq!(run("abc\ndefgh", "l1zz").mark('\''), pos(0, 0));
}

#[test]
fn b29_a_visual_case_operator_ending_on_the_last_empty_line_decrements_the_end() {
    let editor = run("Q\nQ\nQ", "Gxv~");
    assert_eq!(editor.buffer().text(), "Q\nQ\n");
    assert_eq!(native_mark(&editor, ']'), Some((1, 1)));
}

#[test]
fn b30_ctrl_o_starts_from_the_insert_mode_column_of_a_tab() {
    // In Insert mode the cursor column of a Tab is its first cell, and edit()
    // keeps that curswant for the command typed after Ctrl-O.
    assert_eq!(
        run("x\tyz\nabcdefghij", "li\x0fjZ\x1b").buffer().text(),
        "x\tyz\naZbcdefghij"
    );
}
