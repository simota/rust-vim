use rv_core::{Buffer, ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};

#[test]
fn snapshot_buffer_shares_text_and_raw_bytes_with_an_independent_history() {
    let mut source = Buffer::new("old".into());
    source.apply(Transaction {
        edits: vec![Edit {
            range: 0..3,
            text: ByteText::from_bytes(b"\x80foo"),
        }],
        mark_policy: MarkPolicy::Text,
        undo_save: UndoSave::Save,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    let snapshot = source.snapshot();
    let mut independent = Buffer::from_snapshot(snapshot.clone());
    assert!(independent.snapshot().shares_text(&snapshot));
    assert_eq!(independent.snapshot().byte_text(), snapshot.byte_text());
    assert_eq!(independent.version(), 0);
    assert_eq!(independent.state_version(), 0);
    independent.apply(Transaction {
        edits: vec![Edit {
            range: 2..5,
            text: "bar".into(),
        }],
        mark_policy: MarkPolicy::Text,
        undo_save: UndoSave::Save,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    assert_eq!(source.snapshot().byte_text(), snapshot.byte_text());
    assert_eq!(
        independent.snapshot().byte_text(),
        ByteText::from_bytes(b"\x80bar")
    );
    assert!(independent.undo().is_some());
    assert_eq!(independent.snapshot().byte_text(), snapshot.byte_text());
}
