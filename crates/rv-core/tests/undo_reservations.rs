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
