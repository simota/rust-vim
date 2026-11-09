use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction, UndoSave};
#[test]
fn an_unreported_move_copy_keeps_saved_state_marks_and_undo_redo() {
    let mut b = Buffer::new("a\nb\nc".into());
    for (name, line) in [('a', 0), ('b', 1), ('c', 2)] {
        b.set_mark(name, Pos { line, byte: 0 });
    }
    let before = Pos::default();
    b.save_undo_lines(3, 0, before);
    b.apply_unreported(Transaction {
        edits: vec![Edit {
            range: 5..5,
            text: "\na".into(),
        }],
        mark_policy: MarkPolicy::MoveInsert {
            first: 0,
            end: 1,
            destination: 3,
        },
        undo_save: UndoSave::Continue,
        cursor_before: before,
        cursor_after: before,
    });
    assert_eq!(b.text(), "a\nb\nc\na");
    assert!(b.matches_saved_state(0));
    for (name, line) in [('a', 2), ('b', 0), ('c', 1)] {
        assert_eq!(b.mark(name), Some(Pos { line, byte: 0 }));
    }
    b.close_undo_group();
    b.undo().unwrap();
    assert_eq!(b.text(), "a\nb\nc");
    assert!(b.matches_saved_state(0));
    b.redo().unwrap();
    assert_eq!(b.text(), "a\nb\nc\na");
    assert!(b.matches_saved_state(0));
    b.close_undo_group();
    b.save_undo_header(before);
    assert!(b.matches_saved_state(0));
}
