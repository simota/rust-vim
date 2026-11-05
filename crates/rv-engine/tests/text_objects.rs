use rv_core::{Buffer, Pos};
use rv_engine::{
    Editor, Event, Key, Mode, MotionKind, MotionResult, Operator, TextObject, resolve_text_object,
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
fn selecting_an_inner_word_is_pure_and_expands_to_both_boundaries() {
    let buffer = Buffer::new("one two".into());
    let before = buffer.snapshot();
    assert_eq!(
        resolve_text_object(
            &buffer,
            Pos { line: 0, byte: 1 },
            TextObject::InnerWord,
            1,
            Operator::Delete
        ),
        Some(MotionResult {
            range: Pos { line: 0, byte: 0 }..Pos { line: 0, byte: 2 },
            kind: MotionKind::Inclusive
        })
    );
    assert!(buffer.snapshot().shares_text(&before));
    assert_eq!(buffer.version(), 0);
}
#[test]
fn words_distinguish_inner_separators_from_around_whitespace() {
    for (keys_, expected) in [
        ("diw", "  two"),
        ("daw", "two"),
        ("$daw", "one"),
        ("2diw", "two"),
        ("2daw", ""),
    ] {
        let mut editor = Editor::with_text("one  two".into());
        keys(&mut editor, keys_);
        assert_eq!(editor.buffer().text(), expected, "{keys_}");
    }
}
#[test]
fn quote_objects_handle_escapes_around_space_and_inner_count_two() {
    let mut editor = Editor::with_text("a \"b\\\"c\"  d".into());
    keys(&mut editor, "ci\"X\u{1b}");
    assert_eq!(editor.buffer().text(), "a \"X\"  d");
    let mut editor = Editor::with_text("a \"b\"  d".into());
    keys(&mut editor, "da\"");
    assert_eq!(editor.buffer().text(), "a d");
    let mut editor = Editor::with_text("\"a\" \"b\"".into());
    keys(&mut editor, "2di\"");
    assert_eq!(editor.buffer().text(), " \"b\"");
}
#[test]
fn parentheses_select_nested_blocks_and_preserve_delimiters_for_inner() {
    let mut editor = Editor::with_text("(a(b)c)".into());
    keys(&mut editor, "3ldi(");
    assert_eq!(editor.buffer().text(), "(a()c)");
    let mut editor = Editor::with_text("(a(b)c)".into());
    keys(&mut editor, "3l2di(");
    assert_eq!(editor.buffer().text(), "()");
    let mut editor = Editor::with_text("x (abc) y".into());
    keys(&mut editor, "da(");
    assert_eq!(editor.buffer().text(), "x  y");
}
#[test]
fn multiline_parentheses_and_empty_objects_share_the_edit_path() {
    let mut editor = Editor::with_text("(\n  b\n)".into());
    keys(&mut editor, "ci(X\u{1b}");
    assert_eq!(editor.buffer().text(), "(\nX\n)");
    assert_eq!(editor.mode(), Mode::Normal);
    for (text, keys_, cursor) in [("()", "di(", (0, 1)), ("\"\"", "di\"", (0, 1))] {
        let mut editor = Editor::with_text(text.into());
        keys(&mut editor, keys_);
        assert_eq!(editor.buffer().text(), text);
        assert_eq!(editor.cursor(), cursor);
    }
}
#[test]
fn missing_delimiters_cancel_change_without_entering_insert() {
    for object in ["i\"", "a\"", "i(", "a("] {
        let mut editor = Editor::with_text("abc".into());
        keys(&mut editor, &format!("c{object}"));
        assert_eq!(editor.mode(), Mode::Normal);
        assert_eq!(editor.buffer().version(), 0);
    }
}
#[test]
fn inner_parentheses_keep_empty_body_rows_in_the_selection() {
    let mut editor = Editor::with_text("(\n\n)".into());
    keys(&mut editor, "di(");
    assert_eq!(editor.buffer().text(), "(\n)");
    assert_eq!(editor.registers()["1"], ["\n".to_owned(), "V".to_owned()]);
}
#[test]
fn parentheses_and_quotes_preserve_vims_distinct_escape_rules_for_combining_marks() {
    let mut editor = Editor::with_text("(a\\\u{301})b)".into());
    keys(&mut editor, "di(");
    assert_eq!(editor.buffer().text(), "()");
    assert_eq!(
        editor.registers()["-"],
        ["a\\\u{301})b".to_owned(), "v".to_owned()]
    );
    let mut editor = Editor::with_text("\"a\\\u{301}\"b\" tail".into());
    keys(&mut editor, "di\"");
    assert_eq!(editor.buffer().text(), "\"\"b\" tail");
}
#[test]
fn around_quote_does_not_consume_a_combining_mark_on_preceding_whitespace() {
    let mut editor = Editor::with_text("x \u{301}\"y\"".into());
    keys(&mut editor, "da\"");
    assert_eq!(editor.buffer().text(), "x \u{301}");
    assert_eq!(editor.cursor(), (0, 1));
    assert_eq!(
        editor.registers()["-"],
        ["\"y\"".to_owned(), "v".to_owned()]
    );
}
#[test]
fn matching_a_closing_parenthesis_skips_balanced_strings_and_character_literals() {
    for (text, expected) in [
        ("(\"a)b\") tail", "() tail"),
        ("(')') tail", "() tail"),
        ("(\"a)b) tail", "()b) tail"),
    ] {
        let mut editor = Editor::with_text(text.into());
        keys(&mut editor, "di(");
        assert_eq!(editor.buffer().text(), expected);
    }
}
#[test]
fn the_inner_quote_can_begin_at_a_combining_character_but_the_cursor_stays_on_a_grapheme() {
    for (op, expected, cursor) in [
        ("d", "\"\"", (0, 1)),
        ("y", "\"\u{301}a\"", (0, 0)),
        ("c", "\"X\"", (0, 1)),
    ] {
        let mut editor = Editor::with_text("\"\u{301}a\"".into());
        keys(
            &mut editor,
            &format!("{op}i\"{}", if op == "c" { "X\u{1b}" } else { "" }),
        );
        assert_eq!(editor.buffer().text(), expected);
        assert_eq!(editor.cursor(), cursor);
        assert_eq!(
            editor.registers()["\""],
            ["\u{301}a".to_owned(), "v".to_owned()]
        );
    }
}
