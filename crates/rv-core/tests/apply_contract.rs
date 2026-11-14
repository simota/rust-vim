use rv_core::{Buffer, ByteText, ChangeNotice, Edit, MarkPolicy, Pos, Transaction, UndoSave};

fn transaction(range: std::ops::Range<usize>, text: impl Into<ByteText>) -> Transaction {
    Transaction {
        edits: vec![Edit {
            range,
            text: text.into(),
        }],
        mark_policy: MarkPolicy::Text,
        undo_save: UndoSave::Save,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    }
}

struct Request(Transaction);
impl From<Request> for Transaction {
    fn from(value: Request) -> Self {
        value.0
    }
}

#[test]
fn concrete_input_inference_and_function_pointer_preserve_notices() {
    let mut buffer = Buffer::new("abc".into());
    let apply: fn(&mut Buffer, Transaction) -> ChangeNotice = Buffer::apply;
    let first = buffer.apply(Request(transaction(0..1, "X")).into());
    buffer.close_undo_group();
    let second = apply(&mut buffer, transaction(1..2, "Y"));
    assert_eq!(buffer.text(), "XYc");
    assert_eq!((first.version_before, first.version_after), (0, 1));
    assert_eq!((second.version_before, second.version_after), (1, 2));
    assert_eq!(first.edits, transaction(0..1, "X").edits);
    assert_eq!(first.inverse, transaction(0..1, "a").edits);
    assert_eq!(second.edits, transaction(1..2, "Y").edits);
    assert_eq!(second.inverse, transaction(1..2, "b").edits);
    assert_eq!(
        (first.cursor_before, first.cursor_after),
        (Pos::default(), Pos::default())
    );
    assert_eq!(
        (second.cursor_before, second.cursor_after),
        (Pos::default(), Pos::default())
    );
    assert_eq!(buffer.undo_sequence(), 2);
    buffer.undo().unwrap();
    assert_eq!(buffer.text(), "Xbc");
    buffer.undo().unwrap();
    assert_eq!(buffer.text(), "abc");
    assert!(buffer.matches_saved_state(0));
}

#[test]
fn prepared_batch_keeps_physical_notices_raw_bytes_and_one_history_entry() {
    let mut buffer = Buffer::with_empty_buffer(ByteText::from_bytes(b"old\n\xfftail"), false);
    buffer.set_mark('a', Pos { line: 1, byte: 2 });
    let saved = buffer.prepare_line_undo(0..1, Some(1), Pos::default());
    let mut first = transaction(0..3, "new");
    first.undo_save = UndoSave::Continue;
    let mut second = transaction(0..1, "N");
    second.undo_save = UndoSave::Continue;
    let notices = buffer.apply_with_line_undo(saved, vec![first.clone(), second.clone()]);
    assert_eq!(notices.len(), 2);
    for (i, notice) in notices.iter().enumerate() {
        assert_eq!(
            (notice.version_before, notice.version_after),
            (i as u64, i as u64 + 1)
        );
        assert_eq!(
            (notice.cursor_before, notice.cursor_after),
            (Pos::default(), Pos::default())
        );
    }
    assert_eq!(notices[0].edits, first.edits);
    assert_eq!(notices[0].inverse, transaction(0..3, "old").edits);
    assert_eq!(notices[1].edits, second.edits);
    assert_eq!(notices[1].inverse, transaction(0..1, "n").edits);
    assert_eq!(buffer.snapshot().byte_text().to_bytes(), b"New\n\xfftail");
    assert_eq!(buffer.mark('a'), Some(Pos { line: 1, byte: 2 }));
    assert_eq!((buffer.undo_sequence(), buffer.state_version()), (1, 2));
    buffer.undo().unwrap();
    assert_eq!(buffer.snapshot().byte_text().to_bytes(), b"old\n\xfftail");
    assert_eq!(buffer.mark('a'), Some(Pos { line: 1, byte: 2 }));
    assert!(buffer.matches_saved_state(0));
    assert!(buffer.undo().is_none());
    buffer.redo().unwrap();
    assert_eq!(buffer.snapshot().byte_text().to_bytes(), b"New\n\xfftail");
    assert_eq!((buffer.undo_sequence(), buffer.state_version()), (1, 2));
    assert!(buffer.redo().is_none());
}

#[test]
fn invalid_prepared_batch_preserves_marks_bytes_version_and_reserved_history() {
    let mut buffer = Buffer::new("日abc".into());
    buffer.set_mark('a', Pos { line: 0, byte: 3 });
    let saved = buffer.prepare_line_undo(0..1, Some(1), Pos::default());
    let before = buffer.snapshot();
    let mut first = transaction(3..4, "X");
    first.undo_save = UndoSave::Continue;
    let mut second = transaction(1..2, "bad");
    second.undo_save = UndoSave::Continue;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        buffer.apply_with_line_undo(saved, vec![first, second]);
    }));
    assert!(result.is_err());
    assert!(before.shares_text(&buffer.snapshot()));
    assert_eq!(buffer.snapshot().byte_text().to_bytes(), "日abc".as_bytes());
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 3 }));
    assert_eq!(
        (
            buffer.version(),
            buffer.state_version(),
            buffer.undo_sequence()
        ),
        (0, 0, 1)
    );
    assert!(buffer.matches_saved_state(0));
}
