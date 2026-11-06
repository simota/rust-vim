use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction};
fn erase(buffer: &mut Buffer, policy: MarkPolicy) {
    buffer.apply(Transaction {
        undo_save: rv_core::UndoSave::Save,
        edits: vec![Edit {
            range: 0..buffer.len_bytes(),
            text: "".into(),
        }],
        mark_policy: policy,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
}
#[test]
fn empty_buffers_and_existing_empty_lines_have_distinct_snapshot_kinds() {
    let mut buffer = Buffer::default();
    assert!(buffer.is_empty_buffer());
    let snapshot = buffer.snapshot();
    let line = Buffer::with_empty_buffer(String::new(), false);
    assert_eq!(line.text(), buffer.text());
    assert!(!line.is_empty_buffer());
    assert!(!line.snapshot().is_empty_buffer());
    erase(&mut buffer, MarkPolicy::Text);
    assert!(!buffer.is_empty_buffer());
    assert!(snapshot.is_empty_buffer());
}
#[test]
fn text_deletion_keeps_an_empty_line_and_deleting_all_lines_makes_an_empty_buffer() {
    let mut text = Buffer::new("X".into());
    erase(&mut text, MarkPolicy::Text);
    assert!(!text.is_empty_buffer());
    let mut lines = Buffer::new("X".into());
    erase(
        &mut lines,
        MarkPolicy::Linewise {
            at: 0,
            deleted: 1,
            inserted: 0,
        },
    );
    assert!(lines.is_empty_buffer());
    assert_eq!(text.text(), lines.text());
}
#[test]
fn undo_redo_and_branches_restore_the_empty_buffer_kind() {
    let mut buffer = Buffer::new("X".into());
    erase(
        &mut buffer,
        MarkPolicy::Linewise {
            at: 0,
            deleted: 1,
            inserted: 0,
        },
    );
    assert!(buffer.is_empty_buffer());
    buffer.undo();
    assert!(!buffer.is_empty_buffer());
    buffer.redo();
    assert!(buffer.is_empty_buffer());
    buffer.undo();
    erase(&mut buffer, MarkPolicy::Text);
    assert!(!buffer.is_empty_buffer());
    buffer.move_to_undo_sequence(1).unwrap();
    assert!(buffer.is_empty_buffer());
    buffer.move_to_undo_sequence(2).unwrap();
    assert!(!buffer.is_empty_buffer());
}
