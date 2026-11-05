use rv_core::Pos;
use rv_engine::{Editor, Event, Key};

#[test]
fn x_deletes_one_grapheme_and_records_small_delete() {
    for (text, deleted, rest) in [
        ("abc", "a", "bc"),
        ("日本語", "日", "本語"),
        ("e\u{301}x", "e\u{301}", "x"),
        ("か\u{3099}x", "か\u{3099}", "x"),
        ("🇯🇵x", "🇯🇵", "x"),
        ("👨‍👩x", "👨‍👩", "x"),
    ] {
        let mut editor = Editor::with_text(text.into());
        editor.handle(Event::Key(Key::Char('x')));
        assert_eq!(editor.buffer().text(), rest);
        assert_eq!(editor.cursor(), (0, 0));
        assert_eq!(
            editor.registers()["\""],
            [deleted.to_owned(), "v".to_owned()]
        );
        assert_eq!(editor.registers()["-"], editor.registers()["\""]);
        assert_eq!(editor.registers()["1"], [String::new(), String::new()]);
        assert_eq!(editor.buffer().version(), 1);
    }
}

#[test]
fn deleting_last_grapheme_moves_back_and_preserves_newline() {
    let mut editor = Editor::with_text("日本\n語".into());
    editor.set_cursor(Pos { line: 0, byte: 3 });
    editor.handle(Event::Key(Key::Char('x')));
    assert_eq!(editor.buffer().text(), "日\n語");
    assert_eq!(editor.cursor(), (0, 0));
    editor.handle(Event::Key(Key::Char('x')));
    assert_eq!(editor.buffer().text(), "\n語");
    assert_eq!(editor.cursor(), (0, 0));
    let version = editor.buffer().version();
    editor.handle(Event::Key(Key::Char('x')));
    assert_eq!(editor.buffer().text(), "\n語");
    assert_eq!(editor.buffer().version(), version);
    assert_eq!(editor.registers()["-"], ["日".to_owned(), "v".to_owned()]);
}
