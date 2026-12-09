use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction, UndoSave};

fn insert(b: &mut Buffer, at: usize, text: &str, save: UndoSave) {
    let cursor = b.byte_to_pos(at).unwrap();
    b.apply(Transaction {
        edits: vec![Edit {
            range: at..at,
            text: text.into(),
        }],
        mark_policy: MarkPolicy::Text,
        undo_save: save,
        cursor_before: cursor,
        cursor_after: cursor,
    });
}

#[test]
fn continued_input_extends_one_saved_region_without_merging_edits() {
    let mut b = Buffer::new("abc\nnext".into());
    insert(&mut b, 0, "A", UndoSave::Save);
    insert(&mut b, 1, "\n", UndoSave::Continue);
    insert(&mut b, 2, "B", UndoSave::Continue);
    let notice = b.undo().unwrap().notice();
    assert_eq!(notice.edits.len(), 3);
    assert_eq!(b.text(), "abc\nnext");
    assert_eq!(b.mark('['), Some(Pos::default()));
    assert_eq!(b.mark(']'), Some(Pos::default()));
    b.redo().unwrap();
    assert_eq!(b.text(), "A\nBabc\nnext");
    assert_eq!(b.mark(']'), Some(Pos { line: 1, byte: 0 }));
}

#[test]
fn a_new_save_keeps_an_independent_region_inside_one_undo_group() {
    let mut b = Buffer::new("abc\nnext".into());
    insert(&mut b, 0, "A\n", UndoSave::Save);
    insert(&mut b, 2, "B", UndoSave::Save);
    b.undo().unwrap();
    assert_eq!(b.text(), "abc\nnext");
    assert_eq!(b.mark(']'), Some(Pos { line: 1, byte: 0 }));
}

#[test]
fn continuation_outside_the_saved_region_creates_another_region() {
    let mut b = Buffer::new("abc\nnext".into());
    insert(&mut b, 0, "A", UndoSave::Save);
    insert(&mut b, 5, "B", UndoSave::Continue);
    b.undo().unwrap();
    assert_eq!(b.text(), "abc\nnext");
    assert_eq!(b.mark(']'), Some(Pos { line: 1, byte: 0 }));
}
