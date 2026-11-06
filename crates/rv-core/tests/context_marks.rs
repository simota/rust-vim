use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction};
#[test]
fn window_context_marks_follow_edits_but_are_not_restored_from_undo() {
    let mut b = Buffer::new("a\nb\nc".into());
    let mut marks = [Some(Pos { line: 1, byte: 0 }), Some(Pos::default())];
    b.with_context_marks(&mut marks, |b| {
        b.apply(Transaction {
            undo_save: rv_core::UndoSave::Save,
            edits: vec![Edit {
                range: 2..4,
                text: "".into(),
            }],
            mark_policy: MarkPolicy::Linewise {
                at: 1,
                deleted: 1,
                inserted: 0,
            },
            cursor_before: Pos { line: 1, byte: 0 },
            cursor_after: Pos { line: 1, byte: 0 },
        })
    });
    assert_eq!(marks, [None, Some(Pos::default())]);
    b.close_undo_group();
    b.with_context_marks(&mut marks, |b| b.undo().unwrap());
    assert_eq!(marks, [None, Some(Pos::default())]);
    assert_eq!(b.mark('\''), None);
}
