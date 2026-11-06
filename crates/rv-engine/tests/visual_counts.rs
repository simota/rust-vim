use rv_engine::{Editor, Event, Key, RegisterKind, RegisterName};
const INITIAL: &str = "abc def\n  ghij klm\nlast end\nfour five\nsix seven\neight";
fn keys(e: &mut Editor, text: &str) {
    for c in text.chars() {
        e.handle(Event::Key(if c == '\x1b' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
}
#[test]
fn counted_reselection_uses_the_last_operator_shape_and_mode() {
    for (input, expected, kind) in [
        (
            "vly02vd",
            "def\n  ghij klm\nlast end\nfour five\nsix seven\neight",
            RegisterKind::Charwise,
        ),
        (
            "vly02Vd",
            "def\n  ghij klm\nlast end\nfour five\nsix seven\neight",
            RegisterKind::Charwise,
        ),
        ("Vjy02vd", "six seven\neight", RegisterKind::Linewise),
        (
            "v$y02vd",
            "  ghij klm\nlast end\nfour five\nsix seven\neight",
            RegisterKind::Charwise,
        ),
    ] {
        let mut e = Editor::with_text(INITIAL.into());
        keys(&mut e, input);
        assert_eq!(e.buffer().text(), expected, "{input}");
        assert_eq!(
            e.register(RegisterName::new('"').unwrap()).unwrap().kind,
            kind
        );
    }
}
#[test]
fn escape_alone_does_not_replace_the_counted_reselection_shape() {
    let mut e = Editor::with_text(INITIAL.into());
    keys(&mut e, "vl\x1b02vd");
    assert_eq!(
        e.register(RegisterName::new('"').unwrap())
            .unwrap()
            .text
            .as_str(),
        "ab"
    );
}

#[test]
fn deleting_selected_tail_lines_keeps_operation_marks_at_the_deleted_row() {
    for entry in ["1v", "999999999v", "2V"] {
        let mut e = Editor::with_text(INITIAL.into());
        keys(&mut e, &format!("VjyG0{entry}d"));
        for name in ['[', ']'] {
            assert_eq!(
                e.buffer().mark(name),
                Some(rv_core::Pos { line: 5, byte: 0 })
            );
        }
        assert_eq!(e.cursor(), (4, 0));
    }
}

#[test]
fn linewise_visual_undo_restores_the_normalized_start_column() {
    for (input, cursor) in [("lVdu", (0, 0)), ("j$Vdu", (1, 0)), ("G$Vdu", (5, 0))] {
        let mut e = Editor::with_text(INITIAL.into());
        keys(&mut e, input);
        assert_eq!(e.cursor(), cursor, "{input}");
    }
}
