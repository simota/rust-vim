use rv_core::Pos;
use rv_engine::{Editor, Event, Key, RegisterName};
fn keys(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(if c == '\x1b' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
}
#[test]
fn marks_jump_to_exact_columns_or_the_first_nonblank() {
    for (input, cursor) in [("llmaj0`a", (0, 2)), ("llmaj0'a", (0, 0))] {
        let mut e = Editor::with_text("abc def\n  second\nlast".into());
        keys(&mut e, input);
        assert_eq!(e.cursor(), cursor);
        assert_eq!(e.buffer().mark('a'), Some(Pos { line: 0, byte: 2 }));
    }
}
#[test]
fn mark_motions_apply_the_operator_and_dot_uses_the_current_mark() {
    for (input, expected, reg) in [
        ("llmaj0d`a", "ab\n  second\nlast", "c def"),
        ("llmaj0d'a", "last", "abc def\n  second\n"),
        ("llmaj0c`aQ\x1b", "abQ\n  second\nlast", "c def"),
        ("llma0d`a.", "def\n  second\nlast", "c "),
    ] {
        let mut e = Editor::with_text("abc def\n  second\nlast".into());
        keys(&mut e, input);
        assert_eq!(e.buffer().text(), expected, "{input:?}");
        assert_eq!(
            e.register(RegisterName::new('"').unwrap())
                .unwrap()
                .text
                .as_str(),
            reg
        );
    }
}
#[test]
fn marks_after_edits_are_clamped_only_when_the_cursor_jumps() {
    let mut e = Editor::with_text("abcdef\nnext".into());
    keys(&mut e, "$ma0xxxx`a");
    assert_eq!(e.cursor(), (0, 1));
    assert_eq!(e.buffer().mark('a'), Some(Pos { line: 0, byte: 5 }));
}
#[test]
fn an_unset_mark_stops_generated_keys_but_allows_later_typed_input() {
    let mut e = Editor::with_text("abc".into());
    keys(&mut e, "qaiX\x1b`zix\x1bq@a\x1b");
    assert_eq!(e.buffer().text(), "XxXabc");
}

#[test]
fn a_single_line_mark_delete_updates_both_delete_histories() {
    let mut e = Editor::with_text("abcdef".into());
    keys(&mut e, "llma0d`a");
    for name in ['1', '-'] {
        assert_eq!(
            e.register(RegisterName::new(name).unwrap())
                .unwrap()
                .text
                .as_str(),
            "ab"
        );
    }
}
