use rv_core::{Buffer, ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};

fn transaction(range: std::ops::Range<usize>, text: impl Into<ByteText>) -> Transaction {
    Transaction {
        edits: vec![Edit {
            range,
            text: text.into(),
        }],
        mark_policy: MarkPolicy::Text,
        undo_save: UndoSave::Continue,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    }
}

#[test]
fn an_append_saved_at_the_end_restores_the_loaded_first_line() {
    let mut buffer = Buffer::default();
    buffer.set_undo_time(1000);
    let saved = buffer.prepare_line_undo(1..1, None, Pos::default());
    assert_eq!(buffer.undo_sequence(), 1);
    assert_eq!(buffer.version(), 0);
    assert_eq!(buffer.state_version(), 0);
    let notices = buffer.apply_with_line_undo(
        saved,
        vec![
            transaction(0..0, "abc\nnext\nlast\nend"),
            Transaction {
                mark_policy: MarkPolicy::Linewise {
                    at: 1,
                    deleted: 0,
                    inserted: 2,
                },
                cursor_after: Pos { line: 1, byte: 0 },
                ..transaction(4..4, "other\nsecond\n")
            },
        ],
    );
    assert_eq!(notices.len(), 2);
    assert_eq!(
        (notices[0].version_before, notices[1].version_after),
        (0, 2)
    );
    assert_eq!(buffer.text(), "abc\nother\nsecond\nnext\nlast\nend");
    assert_eq!(buffer.undo_sequence(), 1);
    assert_eq!(buffer.undo_header(true).unwrap().timestamp, 1000);
    let change = buffer.undo().unwrap();
    assert_eq!(buffer.text(), "abc");
    assert_eq!((change.lines_before, change.lines_after), (5, 0));
    assert!(!buffer.is_empty_buffer());
    assert_eq!(buffer.state_version(), 0);
    buffer.redo().unwrap();
    assert_eq!(buffer.text(), "abc\nother\nsecond\nnext\nlast\nend");
    assert_eq!(buffer.state_version(), 2);
    assert_eq!(buffer.undo_sequence(), 1);
}

#[test]
fn an_append_before_the_first_line_keeps_the_dynamic_bottom() {
    let mut buffer = Buffer::default();
    let saved = buffer.prepare_line_undo(0..0, None, Pos::default());
    buffer.apply_with_line_undo(
        saved,
        vec![
            transaction(0..0, "abc\nnext\nlast\nend"),
            transaction(0..0, "other\nsecond\n"),
        ],
    );
    let change = buffer.undo().unwrap();
    assert_eq!(buffer.text(), "end");
    assert_eq!((change.lines_before, change.lines_after), (5, 0));
    assert!(!buffer.is_empty_buffer());
    assert_eq!(buffer.state_version(), 0);
    buffer.redo().unwrap();
    assert_eq!(buffer.text(), "other\nsecond\nabc\nnext\nlast\nend");
}

#[test]
fn a_fixed_saved_line_leaves_the_loaded_tail_outside_undo() {
    let mut buffer = Buffer::default();
    let saved = buffer.prepare_line_undo(0..1, Some(1), Pos::default());
    buffer.apply_with_line_undo(
        saved,
        vec![
            transaction(0..0, "abc\nnext\nlast\nend"),
            transaction(0..3, "Z"),
        ],
    );
    buffer.undo().unwrap();
    assert_eq!(buffer.text(), "\nnext\nlast\nend");
    assert!(!buffer.is_empty_buffer());
    assert_eq!(buffer.state_version(), 0);
    buffer.redo().unwrap();
    assert_eq!(buffer.text(), "Z\nnext\nlast\nend");
}

#[test]
fn saved_line_undo_preserves_undecodable_bytes_in_the_unrecorded_tail() {
    let mut buffer = Buffer::default();
    let saved = buffer.prepare_line_undo(0..1, Some(1), Pos::default());
    buffer.apply_with_line_undo(
        saved,
        vec![
            transaction(
                0..0,
                ByteText::from_bytes(&["界\n".as_bytes(), b"\xffnext\nlast"].concat()),
            ),
            transaction(0..3, "Z"),
        ],
    );
    buffer.undo().unwrap();
    assert_eq!(
        buffer.byte_text(0..buffer.len_bytes()).to_bytes(),
        b"\n\xffnext\nlast"
    );
    buffer.redo().unwrap();
    assert_eq!(
        buffer.byte_text(0..buffer.len_bytes()).to_bytes(),
        b"Z\n\xffnext\nlast"
    );
}

#[test]
fn an_invalid_later_physical_edit_preserves_the_whole_batch() {
    let mut buffer = Buffer::default();
    let saved = buffer.prepare_line_undo(0..1, Some(1), Pos::default());
    let before = buffer.snapshot();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        buffer.apply_with_line_undo(saved, vec![transaction(0..0, "界"), transaction(1..2, "Z")]);
    }));
    assert!(result.is_err());
    assert!(before.shares_text(&buffer.snapshot()));
    assert_eq!(buffer.version(), 0);
    assert_eq!(buffer.state_version(), 0);
    assert!(buffer.is_empty_buffer());
}

#[test]
fn a_saved_entry_cannot_be_applied_after_an_unrelated_change() {
    let mut buffer = Buffer::default();
    let saved = buffer.prepare_line_undo(0..1, Some(1), Pos::default());
    buffer.apply(transaction(0..0, "X"));
    let before = buffer.snapshot();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        buffer.apply_with_line_undo(saved, vec![transaction(0..0, "abc")]);
    }));
    assert!(result.is_err());
    assert!(before.shares_text(&buffer.snapshot()));
    assert_eq!(buffer.text(), "X");
}

#[test]
fn multiple_saved_lines_keep_their_marks_and_redo_text() {
    let original = "head\nold1\nold2\ntail";
    let changed = "head\nnew1\nnew2\nnew3\ntail";
    let mut buffer = Buffer::new(original.into());
    buffer.set_mark('a', Pos { line: 3, byte: 2 });
    let saved = buffer.prepare_line_undo(1..3, Some(4), Pos { line: 1, byte: 0 });
    buffer.apply_with_line_undo(saved, vec![transaction(5..14, "new1\nnew2\nnew3")]);
    assert_eq!(buffer.text(), changed);
    assert_eq!(buffer.mark('a'), Some(Pos { line: 4, byte: 2 }));
    buffer.undo().unwrap();
    assert_eq!(buffer.text(), original);
    assert_eq!(buffer.mark('a'), Some(Pos { line: 3, byte: 2 }));
    buffer.redo().unwrap();
    assert_eq!(buffer.text(), changed);
    assert_eq!(buffer.mark('a'), Some(Pos { line: 4, byte: 2 }));
}

#[test]
fn saved_undecodable_line_contents_are_restored_without_reencoding() {
    let original = ByteText::from_bytes(b"\xffold\nnext\nlast");
    let mut buffer = Buffer::with_empty_buffer(original.clone(), false);
    let end = buffer.line_content(0).unwrap().len_bytes();
    let saved = buffer.prepare_line_undo(0..1, Some(1), Pos::default());
    buffer.apply_with_line_undo(saved, vec![transaction(0..end, "Z")]);
    buffer.undo().unwrap();
    assert_eq!(buffer.byte_text(0..buffer.len_bytes()), original);
    buffer.redo().unwrap();
    assert_eq!(buffer.text(), "Z\nnext\nlast");
}

#[test]
fn invalid_saved_ranges_do_not_create_a_header() {
    let mut buffer = Buffer::default();
    let before = buffer.snapshot();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        buffer.prepare_line_undo(0..2, None, Pos::default());
    }));
    assert!(result.is_err());
    assert!(before.shares_text(&buffer.snapshot()));
    assert_eq!(buffer.undo_sequence(), 0);
    assert!(buffer.undo_branches().is_empty());
}

#[test]
fn invalid_fixed_ends_do_not_publish_physical_changes() {
    let mut buffer = Buffer::default();
    let saved = buffer.prepare_line_undo(0..1, Some(99), Pos::default());
    let before = buffer.snapshot();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        buffer.apply_with_line_undo(saved, vec![transaction(0..0, "loaded\ntail")]);
    }));
    assert!(result.is_err());
    assert!(before.shares_text(&buffer.snapshot()));
    assert_eq!(buffer.version(), 0);
    assert_eq!(buffer.state_version(), 0);
    assert_eq!(buffer.undo_sequence(), 1);
}

#[test]
fn dropping_the_saved_entry_keeps_an_empty_undo_header() {
    let mut buffer = Buffer::default();
    buffer.set_undo_time(1000);
    drop(buffer.prepare_line_undo(1..1, None, Pos::default()));
    assert_eq!(buffer.version(), 0);
    assert_eq!(buffer.undo_sequence(), 1);
    assert_eq!(buffer.state_version(), 0);
    buffer.undo().unwrap();
    assert_eq!(buffer.text(), "");
    assert!(buffer.is_empty_buffer());
    assert_eq!(buffer.undo_sequence(), 0);
    buffer.redo().unwrap();
    assert_eq!(buffer.text(), "");
    assert_eq!(buffer.undo_sequence(), 1);
    assert_eq!(buffer.state_version(), 0);
}

#[test]
fn later_changes_can_continue_the_saved_group() {
    let mut buffer = Buffer::default();
    let saved = buffer.prepare_line_undo(0..1, Some(1), Pos::default());
    buffer.apply_with_line_undo(
        saved,
        vec![transaction(0..0, "abc\nnext"), transaction(0..3, "Z")],
    );
    buffer.apply(transaction(0..1, "Y"));
    assert_eq!(buffer.undo_sequence(), 1);
    buffer.undo().unwrap();
    assert_eq!(buffer.text(), "\nnext");
    assert!(!buffer.is_empty_buffer());
    buffer.redo().unwrap();
    assert_eq!(buffer.text(), "Y\nnext");
}

#[test]
fn branches_keep_the_saved_entry_and_its_unrecorded_tail() {
    let mut buffer = Buffer::default();
    let saved = buffer.prepare_line_undo(0..1, Some(1), Pos::default());
    buffer.apply_with_line_undo(
        saved,
        vec![transaction(0..0, "abc\nnext"), transaction(0..3, "Z")],
    );
    buffer.undo().unwrap();
    buffer.apply(transaction(0..0, "Y"));
    assert_eq!(buffer.undo_sequence(), 2);
    assert_eq!(buffer.text(), "Y\nnext");
    buffer.move_to_undo_sequence(1).unwrap();
    assert_eq!(buffer.text(), "Z\nnext");
    buffer.move_to_undo_sequence(2).unwrap();
    assert_eq!(buffer.text(), "Y\nnext");
}

#[test]
fn a_split_substitution_saves_its_loaded_tail_after_the_prepared_prefix() {
    let mut buffer = Buffer::default();
    let saved = buffer.prepare_line_undo(0..0, Some(1), Pos::default());
    buffer.apply_with_line_undo(
        saved,
        vec![
            transaction(0..0, "abc\nnext\nlast\nend"),
            transaction(0..0, "Z\n"),
        ],
    );
    buffer.apply(Transaction {
        undo_save: UndoSave::Save,
        ..transaction(2..5, "Y")
    });
    assert_eq!(buffer.text(), "Z\nY\nnext\nlast\nend");
    buffer.undo().unwrap();
    assert_eq!(buffer.text(), "abc\nnext\nlast\nend");
    buffer.redo().unwrap();
    assert_eq!(buffer.text(), "Z\nY\nnext\nlast\nend");
}
