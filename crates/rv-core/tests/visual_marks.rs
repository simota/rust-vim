use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction};
#[test]
fn a_visual_endpoint_in_deleted_middle_lines_joins_the_first_line() {
    let mut b = Buffer::new("abxx\ncd\nlast".into());
    b.set_visual_marks(Pos { line: 0, byte: 2 }, Pos { line: 1, byte: 2 }, false);
    b.apply(Transaction {
        undo_save: rv_core::UndoSave::Save,
        edits: vec![Edit {
            range: 2..8,
            text: "".into(),
        }],
        mark_policy: MarkPolicy::Text,
        cursor_before: Pos { line: 0, byte: 2 },
        cursor_after: Pos { line: 0, byte: 2 },
    });
    assert_eq!(b.text(), "ablast");
    assert_eq!(b.mark('>'), Some(Pos { line: 0, byte: 4 }));
}
#[test]
fn linewise_visual_marks_can_remain_past_eof_when_the_line_is_removed() {
    let mut b = Buffer::new("a\nb".into());
    b.set_visual_marks(Pos::default(), Pos { line: 1, byte: 0 }, true);
    b.apply(Transaction {
        undo_save: rv_core::UndoSave::Save,
        edits: vec![Edit {
            range: 0..3,
            text: "".into(),
        }],
        mark_policy: MarkPolicy::Linewise {
            at: 1,
            deleted: 1,
            inserted: 0,
        },
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    let mark = b.mark('>').unwrap();
    assert_eq!(mark.line, 1);
    assert_eq!(b.native_byte_column(mark), Some(i32::MAX as usize - 1));
}

#[test]
fn a_single_explicit_visual_endpoint_is_returned_for_both_bounds() {
    for name in ['<', '>'] {
        let mut b = Buffer::new("abc\nnext".into());
        let pos = Pos { line: 1, byte: 2 };
        b.set_mark(name, pos);
        assert_eq!(b.mark('<'), Some(pos));
        assert_eq!(b.mark('>'), Some(pos));
    }
}

#[test]
fn explicit_visual_marks_replace_the_original_directional_endpoint() {
    let mut b = Buffer::new("a\nb".into());
    b.set_visual_marks(Pos { line: 1, byte: 0 }, Pos::default(), true);
    b.set_mark('>', Pos::default());
    assert_eq!(b.mark('<'), Some(Pos::default()));
    assert_eq!(b.mark('>').unwrap().line, 1);
}
