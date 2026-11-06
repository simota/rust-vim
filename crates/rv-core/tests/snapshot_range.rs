use rv_core::{Buffer, ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};
#[test]
fn line_snapshot_preserves_version_raw_bytes_and_original_buffer() {
    let mut buffer = Buffer::new("old".into());
    buffer.apply(Transaction {
        edits: vec![Edit {
            range: 0..3,
            text: ByteText::from_bytes(b"one\n\x80X\nlast"),
        }],
        mark_policy: MarkPolicy::Text,
        undo_save: UndoSave::Save,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    let before = buffer.snapshot();
    assert_eq!(
        before.text_range(4..7),
        Some(ByteText::from_bytes(b"\x80X"))
    );
    assert!(before.text_range(5..7).is_none());
    assert!(before.text_range(0..100).is_none());
    assert!(before.chunk_at_byte(before.len_bytes() + 1).is_none());
    let selected = before.select_lines(1..2).unwrap();
    assert_eq!(selected.byte_text(), ByteText::from_bytes(b"\x80X"));
    assert_eq!(selected.version(), before.version());
    assert_eq!(selected.line_count(), 1);
    assert_eq!(buffer.snapshot().byte_text(), before.byte_text());
    assert_eq!(
        before.select_lines(0..3).unwrap().byte_text(),
        before.byte_text()
    );
    assert!(before.select_lines(2..2).is_none());
    assert!(before.select_lines(0..4).is_none());
}
#[test]
fn last_empty_line_is_distinct_from_an_empty_file() {
    let buffer = Buffer::new("a\n".into());
    let line = buffer.snapshot().select_lines(1..2).unwrap();
    assert_eq!(line.text(), "");
    assert!(!line.is_empty_buffer());
    let empty = Buffer::default().snapshot().select_lines(0..1).unwrap();
    assert!(empty.is_empty_buffer());
}
#[test]
fn middle_line_range_keeps_internal_newlines_but_not_its_separator() {
    let buffer = Buffer::new("前\n日本\n語\n後".into());
    assert_eq!(
        buffer.snapshot().select_lines(1..3).unwrap().text(),
        "日本\n語"
    );
}
