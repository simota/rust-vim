use rv_engine::{Editor, Event, Key, Mode};

fn type_keys(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(match c {
            '\u{1b}' => Key::Escape,
            '\n' => Key::Enter,
            '\u{7f}' => Key::Backspace,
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

#[test]
fn default_backspace_preserves_inserted_line_boundary() {
    let mut editor = Editor::with_text("tail".into());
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
fn backspace_cannot_delete_before_insert_start() {
    let mut editor = Editor::with_text("tail".into());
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
