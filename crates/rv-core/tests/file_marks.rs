use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction};

#[test]
fn file_marks_survive_deleted_lines_and_follow_undo_without_restoration() {
    for name in ['A', 'Z', '0', '9'] {
        let mut b = Buffer::new("abc def\n  second\nlast".into());
        b.set_mark(name, Pos { line: 1, byte: 2 });
        b.apply(Transaction {
            undo_save: rv_core::UndoSave::Save,
            edits: vec![Edit {
                range: 8..17,
                text: "".into(),
            }],
            mark_policy: MarkPolicy::Linewise {
                at: 1,
                deleted: 1,
                inserted: 0,
            },
            cursor_before: Pos { line: 1, byte: 2 },
            cursor_after: Pos { line: 1, byte: 0 },
        });
        b.close_undo_group();
        assert_eq!(b.mark(name), Some(Pos { line: 1, byte: 2 }));
        b.undo().unwrap();
        assert_eq!(b.mark(name), Some(Pos { line: 2, byte: 2 }));
        b.redo().unwrap();
        assert_eq!(b.mark(name), Some(Pos { line: 1, byte: 2 }));
    }
}
