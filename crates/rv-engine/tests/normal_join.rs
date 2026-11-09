use rv_engine::{Editor, Effect, Event, Key, OptionValue};
fn keys(editor: &mut Editor, keys: &str) -> Vec<Effect> {
    keys.chars()
        .flat_map(|key| editor.handle(Event::Key(Key::Char(key))))
        .collect()
}
#[test]
fn join_strips_indentation_and_repeats_the_saved_count() {
    let mut editor = Editor::with_text("abc\n  def\nlast".into());
    keys(&mut editor, "J");
    assert_eq!(editor.buffer().text(), "abc def\nlast");
    assert_eq!(editor.cursor(), (0, 3));
    keys(&mut editor, ".");
    assert_eq!(editor.buffer().text(), "abc def last");
    assert_eq!(editor.cursor(), (0, 7));
}
#[test]
fn join_uses_the_last_boundary_and_g_join_preserves_indentation() {
    let mut editor = Editor::with_text("abc\n  def\nlast".into());
    keys(&mut editor, "3J");
    assert_eq!(editor.buffer().text(), "abc def last");
    assert_eq!(editor.cursor(), (0, 7));
    assert_eq!(
        editor.buffer().mark('[').unwrap(),
        rv_core::Pos { line: 0, byte: 3 }
    );
    assert_eq!(
        editor.buffer().mark(']').unwrap(),
        rv_core::Pos { line: 0, byte: 12 }
    );
    let mut editor = Editor::with_text("abc\n  def\nlast".into());
    keys(&mut editor, "gJ");
    assert_eq!(editor.buffer().text(), "abc  def\nlast");
}
#[test]
fn readonly_join_waits_and_interrupts_without_changing_text() {
    for interrupted in [false, true] {
        let mut editor = Editor::with_text("abc\nnext".into());
        editor.set_option("ro", OptionValue::Bool(true)).unwrap();
        let effects = keys(&mut editor, "J");
        let request = effects
            .into_iter()
            .find_map(|effect| match effect {
                Effect::WarnReadonly { request } => Some(request),
                _ => None,
            })
            .expect("join must pause");
        assert_eq!(editor.buffer().text(), "abc\nnext");
        assert_eq!(editor.buffer().undo_sequence(), 0);
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted,
        });
        assert_eq!(
            editor.buffer().text(),
            if interrupted { "abc\nnext" } else { "abc next" }
        );
        assert_eq!(editor.buffer().undo_sequence(), 1);
        assert_eq!(editor.is_modified(), !interrupted);
    }
}

#[test]
fn joining_an_empty_following_line_clamps_the_cursor_to_text() {
    let mut editor = Editor::with_text("a \n\nb".into());
    keys(&mut editor, "J");
    assert_eq!(editor.buffer().text(), "a \nb");
    assert_eq!(editor.cursor(), (0, 1));
}
#[test]
fn oversized_count_on_the_last_line_keeps_the_original_cursor() {
    let mut editor = Editor::with_text("abc\ndef\nlast".into());
    keys(&mut editor, "G9J");
    assert_eq!(editor.buffer().text(), "abc\ndef\nlast");
    assert_eq!(editor.cursor(), (2, 0));
    assert_eq!(
        editor.buffer().mark('.').unwrap(),
        rv_core::Pos { line: 2, byte: 4 }
    );
    assert_eq!(editor.buffer().undo_sequence(), 1);
    assert!(editor.is_modified());
}

#[test]
fn dot_uses_the_clamped_join_count_from_the_previous_command() {
    let mut editor = Editor::with_text("aa\nbb\ncc\ndd\nee".into());
    keys(&mut editor, "3j9Jgg.");
    assert_eq!(editor.buffer().text(), "aa bb\ncc\ndd ee");
}
