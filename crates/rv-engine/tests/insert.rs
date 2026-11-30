use rv_engine::{Editor, Event, Key, Mode};

fn type_keys(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(match c {
            '\u{1b}' => Key::Escape,
            '\n' => Key::Enter,
            '\u{7f}' => Key::Backspace,
            '\u{2326}' => Key::Special {
                name: *b"kD",
                modifiers: 0,
            },
            c => Key::Char(c),
        }));
    }
}

#[test]
fn insert_changes_buffer_and_escape_moves_left() {
    let mut editor = Editor::default();
    type_keys(&mut editor, "i日本語\u{1b}");
    assert_eq!(editor.buffer().text(), "日本語");
    assert_eq!(editor.cursor(), (0, 6));
    assert_eq!(editor.mode(), Mode::Normal);
    assert_eq!(editor.buffer().version(), 3);
}

fn vi_backspace(editor: &mut Editor) {
    editor
        .set_option("backspace", rv_engine::OptionValue::Str("".into()))
        .unwrap();
}

#[test]
fn default_backspace_joins_lines_and_crosses_insert_start() {
    let mut editor = Editor::with_text("ab\ncd".into());
    type_keys(&mut editor, "jI\u{7f}\u{7f}X\u{1b}");
    assert_eq!(editor.buffer().text(), "aXcd");
    assert_eq!(editor.cursor(), (0, 1));
    type_keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "ab\ncd");
}

#[test]
fn delete_removes_the_character_under_the_cursor_and_joins_at_line_end() {
    let mut editor = Editor::with_text("ab\ncd".into());
    type_keys(&mut editor, "i\u{2326}\u{1b}A\u{2326}X\u{1b}");
    assert_eq!(editor.buffer().text(), "bXcd");
    assert_eq!(editor.cursor(), (0, 1));
    type_keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "b\ncd");
}

#[test]
fn delete_does_not_join_the_last_line_or_without_eol() {
    let mut editor = Editor::with_text("ab\ncd".into());
    type_keys(&mut editor, "jA\u{2326}X\u{1b}");
    assert_eq!(editor.buffer().text(), "ab\ncdX");
    vi_backspace(&mut editor);
    type_keys(&mut editor, "kA\u{2326}Y\u{1b}");
    assert_eq!(editor.buffer().text(), "abY\ncdX");
}

#[test]
fn backspace_flags_are_validated_and_numeric_levels_are_accepted() {
    let mut editor = Editor::default();
    assert_eq!(
        editor.option("backspace"),
        Some(&rv_engine::OptionValue::Str("indent,eol,start".into()))
    );
    for value in ["", "eol", "start,indent", "eol,", "nostop", "0", "3"] {
        editor
            .set_option("backspace", rv_engine::OptionValue::Str(value.into()))
            .unwrap_or_else(|error| panic!("{value:?}: {error}"));
    }
    for value in ["bogus", "4", "12"] {
        assert!(
            editor
                .set_option("backspace", rv_engine::OptionValue::Str(value.into()))
                .is_err(),
            "{value:?}"
        );
    }
}

#[test]
fn vi_backspace_preserves_inserted_line_boundary() {
    let mut editor = Editor::with_text("tail".into());
    vi_backspace(&mut editor);
    type_keys(&mut editor, "ia\n\u{7f}b\u{1b}");
    assert_eq!(editor.buffer().text(), "a\nbtail");
    assert_eq!(editor.cursor(), (1, 0));
}

#[test]
fn backspace_removes_whole_graphemes_and_stops_at_start() {
    let mut editor = Editor::default();
    type_keys(&mut editor, "i\u{7f}e\u{301}\u{7f}🇯🇵\u{7f}👨‍👩\u{7f}\u{1b}");
    assert_eq!(editor.buffer().text(), "");
    assert_eq!(editor.cursor(), (0, 0));
}

#[test]
fn insert_entries_select_the_expected_insertion_position() {
    for (initial, keys, expected, cursor) in [
        ("tail", "aX\u{1b}", "tXail", (0, 1)),
        ("  tail", "IX\u{1b}", "  Xtail", (0, 2)),
        ("tail", "AX\u{1b}", "tailX", (0, 4)),
        ("tail", "oX\u{1b}", "tail\nX", (1, 0)),
        ("tail", "OX\u{1b}", "X\ntail", (0, 0)),
        ("", "aX\u{1b}", "X", (0, 0)),
        ("  ", "IX\u{1b}", "  X", (0, 2)),
    ] {
        let mut editor = Editor::with_text(initial.into());
        type_keys(&mut editor, keys);
        assert_eq!(editor.buffer().text(), expected, "{keys:?}");
        assert_eq!(editor.cursor(), cursor, "{keys:?}");
    }
}

#[test]
fn vi_backspace_cannot_delete_before_insert_start() {
    let mut editor = Editor::with_text("tail".into());
    vi_backspace(&mut editor);
    type_keys(&mut editor, "A\u{7f}X\u{1b}");
    assert_eq!(editor.buffer().text(), "tailX");
}

#[test]
fn tab_is_inserted_as_a_literal_byte() {
    let mut editor = Editor::default();
    type_keys(&mut editor, "i\tX\u{1b}");
    assert_eq!(editor.buffer().text(), "\tX");
    assert_eq!(editor.cursor(), (0, 1));
}

#[test]
fn unassigned_ascii_alt_inserts_its_native_meta_character() {
    let mut editor = Editor::with_text("abcdef".into());
    type_keys(&mut editor, "i");
    editor.handle(Event::Key(Key::Alt('a')));
    type_keys(&mut editor, "\x1b");
    assert_eq!(editor.buffer().text(), "áabcdef");
    assert_eq!(editor.cursor(), (0, 0));
    type_keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "abcdef");
    type_keys(&mut editor, ".");
    assert_eq!(editor.buffer().text(), "áabcdef");
}

#[test]
fn escape_del_protocol_inserts_and_repeats_the_native_meta_del_character() {
    let mut editor = Editor::with_text("abcdef".into());
    type_keys(&mut editor, "i");
    editor.handle(Event::Key(Key::Alt('\x7f')));
    type_keys(&mut editor, "\x1b");
    assert_eq!(editor.buffer().text(), "ÿabcdef");
    assert_eq!(editor.cursor(), (0, 0));
    type_keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "abcdef");
    type_keys(&mut editor, ".");
    assert_eq!(editor.buffer().text(), "ÿabcdef");
}

#[test]
fn deletion_marks_match_vim_including_the_joined_line_change_mark() {
    // Observed with Vim 9.1 and backspace=indent,eol,start.
    let pos = |line, byte| Some(rv_core::Pos { line, byte });
    for (initial, keys, text, dot, start, end) in [
        (
            "ab\ncd",
            "jI\u{7f}\u{1b}",
            "abcd",
            pos(1, 0),
            pos(0, 2),
            pos(0, 2),
        ),
        (
            "ab\ncd\nef",
            "jjix\u{1b}k0i\u{7f}\u{1b}",
            "abcd\nxef",
            pos(1, 0),
            pos(0, 2),
            pos(0, 2),
        ),
        (
            "ab\ncd",
            "A\u{2326}\u{1b}",
            "abcd",
            pos(1, 0),
            pos(0, 2),
            pos(0, 2),
        ),
        (
            "ab\ncd\nef",
            "Ax\u{2326}\u{1b}",
            "abxcd\nef",
            pos(1, 0),
            pos(0, 2),
            pos(0, 3),
        ),
        (
            "abc\ncd",
            "i\u{2326}\u{1b}",
            "bc\ncd",
            pos(0, 0),
            pos(0, 0),
            pos(0, 0),
        ),
        (
            "abc\ncd",
            "$a\u{7f}\u{1b}",
            "ab\ncd",
            pos(0, 2),
            pos(0, 3),
            pos(0, 2),
        ),
    ] {
        let mut editor = Editor::with_text(initial.into());
        type_keys(&mut editor, keys);
        assert_eq!(editor.buffer().text(), text, "{keys:?}");
        assert_eq!(
            (editor.mark('.'), editor.mark('['), editor.mark(']')),
            (dot, start, end),
            "{keys:?}"
        );
    }
}
