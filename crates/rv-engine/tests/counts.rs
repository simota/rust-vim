use rv_core::Pos;
use rv_engine::{Editor, Event, Key};
fn keys(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
}
#[test]
fn counted_motions_keep_desired_column_and_clamp_at_boundaries() {
    let mut editor = Editor::with_text("abcde\nx\nabcde\n  tail".into());
    keys(&mut editor, "3l2j");
    assert_eq!(editor.cursor(), (2, 3));
    keys(&mut editor, "2k");
    assert_eq!(editor.cursor(), (0, 3));
    keys(&mut editor, "2$");
    assert_eq!(editor.cursor(), (1, 0));
    keys(&mut editor, "2j");
    assert_eq!(editor.cursor(), (3, 5));
    keys(&mut editor, "2G");
    assert_eq!(editor.cursor(), (1, 0));
    keys(&mut editor, "4gg");
    assert_eq!(editor.cursor(), (3, 2));
    keys(&mut editor, "999999999999l");
    assert_eq!(editor.cursor(), (3, 5));
    keys(&mut editor, "999999999999k");
    assert_eq!(editor.cursor(), (0, 4));
}
#[test]
fn counted_x_is_one_transaction_with_the_entire_deleted_register() {
    let mut editor = Editor::with_text("a日e\u{301}x\ntail".into());
    editor.set_mark('a', Pos { line: 0, byte: 7 });
    keys(&mut editor, "l2x");
    assert_eq!(editor.buffer().text(), "ax\ntail");
    assert_eq!(editor.buffer().version(), 1);
    assert_eq!(editor.cursor(), (0, 1));
    assert_eq!(
        editor.registers()["\""],
        ["日e\u{301}".to_owned(), "v".to_owned()]
    );
    keys(&mut editor, "999999999x");
    assert_eq!(editor.buffer().text(), "a\ntail");
    assert_eq!(editor.cursor(), (0, 0));
}
#[test]
fn invalid_or_cancelled_prefix_does_not_execute_a_following_insert_entry() {
    let mut editor = Editor::with_text("abc".into());
    keys(&mut editor, "gix");
    assert_eq!(editor.buffer().text(), "bc");
    keys(&mut editor, "2d");
    editor.handle(Event::Key(Key::Escape));
    keys(&mut editor, "l");
    assert_eq!(editor.cursor(), (0, 1));
}
#[test]
fn failed_counted_dollar_keeps_cursor_but_sets_end_for_later_vertical_motion() {
    let mut editor = Editor::with_text("abc\nlongtail".into());
    keys(&mut editor, "Gl2$");
    assert_eq!(editor.cursor(), (1, 1));
    keys(&mut editor, "j");
    assert_eq!(editor.cursor(), (1, 1));
    keys(&mut editor, "k");
    assert_eq!(editor.cursor(), (0, 2));
}
