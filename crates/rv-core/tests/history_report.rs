use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction, UndoSave};
fn delete(buffer: &mut Buffer, row: usize) {
    let start = buffer.pos_to_byte(Pos { line: row, byte: 0 }).unwrap();
    buffer.apply(Transaction {
        undo_save: UndoSave::Save,
        edits: vec![Edit {
            range: start..start + 1,
            text: "".into(),
        }],
        mark_policy: MarkPolicy::Text,
        cursor_before: Pos { line: row, byte: 0 },
        cursor_after: Pos { line: row, byte: 0 },
    });
}
#[test]
fn repeated_saves_reuse_single_lines_in_the_last_ten_entries() {
    for (rows, expected) in [(2, 2), (10, 10), (11, 12)] {
        let mut buffer = Buffer::new(vec!["abcdef"; rows].join("\n"));
        buffer.set_undo_time(1000);
        for row in 0..rows {
            delete(&mut buffer, row);
        }
        delete(&mut buffer, 0);
        let change = buffer.undo().unwrap();
        assert_eq!(
            (change.lines_before, change.lines_after),
            (expected, expected)
        );
        assert_eq!(buffer.text(), vec!["abcdef"; rows].join("\n"));
        let version = buffer.version();
        let header = buffer.undo_header(true).unwrap();
        assert_eq!((header.sequence, header.timestamp), (1, 1000));
        assert_eq!(buffer.version(), version);
        assert!(buffer.undo_header(false).is_none());
        let change = buffer.redo().unwrap();
        assert_eq!(
            (change.lines_before, change.lines_after),
            (expected, expected)
        );
        assert_eq!(buffer.undo_header(false), Some(header));
    }
}
#[test]
fn deleted_all_lines_keeps_the_dummy_row_in_raw_entry_counts() {
    let mut buffer = Buffer::new("first\nlast".into());
    buffer.apply(Transaction {
        undo_save: UndoSave::Save,
        edits: vec![Edit {
            range: 0..buffer.len_bytes(),
            text: "".into(),
        }],
        mark_policy: MarkPolicy::Linewise {
            at: 0,
            deleted: 2,
            inserted: 0,
        },
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    assert!(buffer.is_empty_buffer());
    let change = buffer.undo().unwrap();
    assert_eq!((change.lines_before, change.lines_after), (1, 2));
    assert!(!buffer.is_empty_buffer());
}
