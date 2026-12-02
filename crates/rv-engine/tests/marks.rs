use rv_core::Pos;
use rv_engine::{Editor, Event, Key};

#[test]
fn open_line_distinguishes_before_and_after_an_empty_line() {
    for (entry, expected_line) in [('o', 0), ('O', 1)] {
        let mut editor = Editor::with_text(String::new());
        editor.set_mark('a', Pos::default());
        editor.handle(Event::Key(Key::Char(entry)));
        assert_eq!(
            editor.buffer().mark('a'),
            Some(Pos {
                line: expected_line,
                byte: 0
            })
        );
    }
}

fn marked_editor() -> Editor {
    let mut editor = Editor::with_text("あいう\n  next\nlast".into());
    for (name, line, byte) in [
        ('z', 0, 3),
        ('b', 1, 4),
        ('a', 1, 4),
        ('c', 1, 5),
        ('A', 2, 1),
    ] {
        editor.set_mark(name, Pos { line, byte });
    }
    editor
}

fn keys(editor: &mut Editor, sequence: &str) {
    for key in sequence.chars() {
        editor.handle(Event::Key(Key::Char(key)));
    }
}

#[test]
fn visit_distinct_mark_positions_in_document_order() {
    let mut ed = marked_editor();
    for (seq, expected) in [
        ("2]`", (1, 4)),
        ("99]`", (1, 5)),
        ("[`", (1, 4)),
        ("['", (0, 0)),
        ("]'", (1, 2)),
        ("]'", (1, 2)),
    ] {
        keys(&mut ed, seq);
        assert_eq!(ed.cursor(), expected, "{seq}");
    }
}

#[test]
fn edit_and_select_through_marks() {
    for (seq, expected) in [
        ("d]`", "いう\n  next\nlast"),
        ("d]'", "last"),
        ("v]`d", "う\n  next\nlast"),
    ] {
        let mut ed = marked_editor();
        keys(&mut ed, seq);
        assert_eq!(ed.buffer().text(), expected, "{seq}");
        keys(&mut ed, "u");
        assert_eq!(ed.buffer().text(), "あいう\n  next\nlast");
    }
}

#[test]
fn missing_line_mark_targets_current_line_and_exact_motion_stays_put() {
    let mut ed = Editor::with_text("start\n  text\nend".into());
    keys(&mut ed, "j$d]`");
    assert_eq!(ed.buffer().text(), "start\n  text\nend");
    keys(&mut ed, "]'");
    assert_eq!(ed.cursor(), (1, 2));
    keys(&mut ed, "d]'");
    assert_eq!(ed.buffer().text(), "start\nend");
}
