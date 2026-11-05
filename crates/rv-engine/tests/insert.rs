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
fn newline_and_backspace_join_lines() {
    let mut editor = Editor::with_text("tail".into());
    type_keys(&mut editor, "ia\n\u{7f}b\u{1b}");
    assert_eq!(editor.buffer().text(), "abtail");
    assert_eq!(editor.cursor(), (0, 1));
}

#[test]
fn backspace_removes_whole_graphemes_and_stops_at_start() {
    let mut editor = Editor::default();
    type_keys(&mut editor, "i\u{7f}e\u{301}\u{7f}🇯🇵\u{7f}👨‍👩\u{7f}\u{1b}");
    assert_eq!(editor.buffer().text(), "");
    assert_eq!(editor.cursor(), (0, 0));
}
