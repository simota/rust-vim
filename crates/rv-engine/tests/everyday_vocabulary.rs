//! Behaviour of the everyday vocabulary (docs/everyday-vocabulary-plan.md)
//! that the differential corpus against Vim 9.1 cannot check, because pinned
//! Vim 8.2.3995 behaves differently there, or that needs no reference.
use rv_engine::{Editor, Event, Key, Mode};

fn keys(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        let key = match c {
            '\x1b' => Key::Escape,
            '\r' => Key::Enter,
            '\x7f' => Key::Backspace,
            c => Key::Char(c),
        };
        editor.handle(Event::Key(key));
    }
}

#[test]
fn visual_upper_p_replaces_like_p_and_keeps_the_deleted_text_as_in_vim_8_2() {
    // Vim 8.2.3995 (before patch 8.2.4242) treats Visual P like p: the
    // unnamed register receives the replaced text.
    for put in ["p", "P"] {
        let mut editor = Editor::with_text("one two\n".into());
        keys(&mut editor, &format!("yiwwviw{put}"));
        assert_eq!(editor.buffer().text(), "one one\n", "{put}");
        assert_eq!(
            editor.registers()["\""],
            ["two".to_owned(), "v".to_owned()],
            "{put}"
        );
        assert_eq!(
            editor.registers()["0"],
            ["one".to_owned(), "v".to_owned()],
            "{put}"
        );
    }
}

#[test]
fn replace_mode_is_reported_and_backspace_restores_the_original_text() {
    let mut editor = Editor::with_text("abcdef\n".into());
    keys(&mut editor, "lRXY");
    assert_eq!(editor.mode(), Mode::Insert);
    assert!(editor.replace_mode_active());
    assert_eq!(editor.buffer().text(), "aXYdef\n");
    keys(&mut editor, "\x7f\x7f\x7f");
    assert_eq!(editor.buffer().text(), "abcdef\n");
    assert_eq!(editor.cursor(), (0, 0));
    keys(&mut editor, "\x1b");
    assert!(!editor.replace_mode_active());
    keys(&mut editor, "iZ\x1b");
    assert!(!editor.replace_mode_active());
    assert_eq!(editor.buffer().text(), "Zabcdef\n");
}

#[test]
fn find_motions_repeat_with_semicolon_and_comma() {
    let mut editor = Editor::with_text("a,b,c,d\n".into());
    keys(&mut editor, "f,;");
    assert_eq!(editor.cursor(), (0, 3));
    keys(&mut editor, ",");
    assert_eq!(editor.cursor(), (0, 1));
    keys(&mut editor, "dt,");
    assert_eq!(editor.buffer().text(), "a,c,d\n");
}

#[test]
fn shifting_uses_shiftwidth_and_one_undo_step() {
    let mut editor = Editor::with_text("a\n\nb\n".into());
    keys(&mut editor, "3>>");
    assert_eq!(editor.buffer().text(), "\ta\n\n\tb\n");
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "a\n\nb\n");
}

#[test]
fn replace_mode_backspace_after_an_arrow_key_does_not_restore_elsewhere() {
    let mut editor = Editor::with_text("abcde\n".into());
    keys(&mut editor, "RX");
    editor.handle(Event::Key(Key::Right));
    keys(&mut editor, "\x7f\x1b");
    assert_eq!(editor.buffer().text(), "Xbcde\n");
}

#[test]
fn counted_h_and_l_follow_pinned_8_2_outside_and_inside_an_operator() {
    // Vim 8.2.3995 counts H from the top line without stopping at the
    // window; cursor_correct() only applies outside an operator.
    let text: String = (0..60).map(|i| format!("line{i}\n")).collect();
    let mut editor = Editor::with_text(text.clone());
    keys(&mut editor, "d30H");
    assert_eq!(editor.buffer().line(0).unwrap(), "line30\n");
    let mut editor = Editor::with_text(text);
    keys(&mut editor, "30H");
    assert_eq!(editor.cursor().0, 22);
}
