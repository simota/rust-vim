use rv_core::{Buffer, Pos};
#[test]
fn reserving_an_undo_range_preserves_text_version_and_modified_state() {
    let mut b = Buffer::new("abc\nnext".into());
    b.save_undo_lines(1, 0, Pos::default());
    assert_eq!(b.text(), "abc\nnext");
    assert_eq!(b.version(), 0);
    assert_eq!(b.state_version(), 0);
    assert_eq!(b.undo_sequence(), 1);
    b.close_undo_group();
    b.undo().unwrap();
    assert_eq!(b.state_version(), 0);
    assert_eq!(b.mark('['), Some(Pos { line: 1, byte: 0 }));
    assert_eq!(b.mark(']'), Some(Pos { line: 1, byte: 0 }));
}

#[test]
fn empty_undo_header_has_no_changed_lines_and_restores_its_cursor() {
    let mut b = Buffer::new("xx\nxx".into());
    let cursor = Pos { line: 0, byte: 2 };
    b.save_undo_header(cursor);
    assert_eq!(b.version(), 0);
    assert_eq!(b.state_version(), 0);
    assert_eq!(b.undo_sequence(), 1);
    b.close_undo_group();
    let change = b.undo().unwrap();
    assert_eq!(change.saved_cursor, cursor);
    assert_eq!(b.text(), "xx\nxx");
    assert_eq!(b.mark('['), Some(Pos { line: 1, byte: 0 }));
    assert_eq!(b.mark(']'), None);
    assert_eq!(b.mark('.'), None);
    assert_eq!(b.redo().unwrap().saved_cursor, cursor);
    assert_eq!(b.text(), "xx\nxx");
}
