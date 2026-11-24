use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction, UndoSave};
fn buffer() -> Buffer {
    let mut buffer = Buffer::new("aaa\nbbb\nccc\nddd".into());
    for (line, name) in "abcd".chars().enumerate() {
        buffer.set_mark(name, Pos { line, byte: 0 });
    }
    buffer
}
fn replace(buffer: &mut Buffer, at: usize, deleted: usize, text: &str, inserted: usize) {
    let mut start = buffer.pos_to_byte(Pos { line: at, byte: 0 }).unwrap();
    let finish = if at + deleted == buffer.line_count() {
        buffer.len_bytes()
    } else {
        buffer
            .pos_to_byte(Pos {
                line: at + deleted,
                byte: 0,
            })
            .unwrap()
    };
    let mut value = text.to_owned();
    if at + deleted < buffer.line_count() && inserted > 0 {
        value.push('\n');
    } else if inserted == 0 && at + deleted == buffer.line_count() && at > 0 {
        start -= 1;
    }
    buffer.apply(Transaction {
        edits: vec![Edit {
            range: start..finish,
            text: value.into(),
        }],
        mark_policy: MarkPolicy::Filter {
            at,
            deleted,
            inserted,
            keep_marks: true,
        },
        undo_save: UndoSave::Save,
        cursor_before: Pos::default(),
        cursor_after: Pos { line: at, byte: 0 },
    });
}
#[test]
fn filter_keeps_corresponding_marks_and_invalidates_only_removed_rows() {
    let mut b = buffer();
    replace(&mut b, 1, 2, "new", 1);
    assert_eq!(b.text(), "aaa\nnew\nddd");
    assert_eq!(b.mark('a'), Some(Pos { line: 0, byte: 0 }));
    assert_eq!(b.mark('b'), Some(Pos { line: 1, byte: 0 }));
    assert_eq!(b.mark('c'), None);
    assert_eq!(b.mark('d'), Some(Pos { line: 2, byte: 0 }));
    b.undo().unwrap();
    assert_eq!(b.text(), "aaa\nbbb\nccc\nddd");
    assert_eq!(b.mark('c'), Some(Pos { line: 2, byte: 0 }));
    b.redo().unwrap();
    assert_eq!(b.text(), "aaa\nnew\nddd");
    assert_eq!(b.mark('c'), None);
}
#[test]
fn identity_filter_records_an_undo_node_and_keeps_all_marks() {
    let mut b = buffer();
    replace(&mut b, 1, 2, "bbb\nccc", 2);
    assert_eq!(b.undo_sequence(), 1);
    for (line, name) in "abcd".chars().enumerate() {
        assert_eq!(b.mark(name), Some(Pos { line, byte: 0 }));
    }
    b.undo().unwrap();
    assert_eq!(b.undo_sequence(), 0);
    b.redo().unwrap();
    assert_eq!(b.undo_sequence(), 1);
}
#[test]
fn growing_filter_retains_source_marks_and_moves_following_rows() {
    let mut b = buffer();
    replace(&mut b, 0, 1, "X\nY\nZ", 3);
    assert_eq!(b.mark('a'), Some(Pos { line: 0, byte: 0 }));
    assert_eq!(b.mark('b'), Some(Pos { line: 3, byte: 0 }));
    assert_eq!(b.mark('d'), Some(Pos { line: 5, byte: 0 }));
}
#[test]
fn empty_filter_result_preserves_the_empty_buffer_state_through_undo() {
    let mut b = buffer();
    replace(&mut b, 0, 4, "", 0);
    assert!(b.is_empty_buffer());
    assert_eq!(b.mark('a'), None);
    assert_eq!(b.mark('d'), None);
    b.undo().unwrap();
    assert!(!b.is_empty_buffer());
    assert_eq!(b.text(), "aaa\nbbb\nccc\nddd");
    b.redo().unwrap();
    assert!(b.is_empty_buffer());
}
#[test]
fn filtered_original_lines_leave_the_global_worklist() {
    let mut b = buffer();
    b.mark_global_lines(0..4);
    replace(&mut b, 1, 2, "X\nY\nZ", 3);
    assert_eq!(b.take_global_line(), Some(0));
    assert_eq!(b.take_global_line(), Some(4));
    assert_eq!(b.take_global_line(), None);
}
