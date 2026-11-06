use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction, UndoSave};
#[test]
fn moved_lines_carry_marks_and_context_while_intervening_lines_shift() {
    let mut b = Buffer::new("A\nB\nC\nD\nE".into());
    for (name, line) in [('a', 1), ('b', 3), ('Z', 2)] {
        b.set_mark(name, Pos { line, byte: 0 });
    }
    let mut context = [Some(Pos { line: 4, byte: 0 }), None];
    let len = b.len_bytes();
    b.with_context_marks(&mut context, |b| {
        b.apply(Transaction {
            edits: vec![Edit {
                range: 0..len,
                text: "A\nD\nE\nB\nC".into(),
            }],
            mark_policy: MarkPolicy::Move {
                first: 1,
                end: 3,
                destination: 5,
            },
            undo_save: UndoSave::Save,
            cursor_before: Pos { line: 4, byte: 0 },
            cursor_after: Pos { line: 4, byte: 0 },
        })
    });
    assert_eq!(b.text(), "A\nD\nE\nB\nC");
    for (name, line) in [('a', 3), ('b', 1), ('Z', 4)] {
        assert_eq!(b.mark(name), Some(Pos { line, byte: 0 }));
    }
    assert_eq!(context[0], Some(Pos { line: 2, byte: 0 }));
    b.close_undo_group();
    b.undo().unwrap();
    assert_eq!(b.text(), "A\nB\nC\nD\nE");
    assert_eq!(b.mark('a'), Some(Pos { line: 1, byte: 0 }));
}
