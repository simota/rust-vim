use rv_core::{Buffer, ByteText, Edit, MarkPolicy, NativePos, Pos, Transaction, UndoSave};

fn native(line: usize, column: usize) -> NativePos {
    NativePos { line, column }
}
fn buffer() -> Buffer {
    Buffer::with_empty_buffer(ByteText::from_bytes(b"A\x80\xcc\x81B"), false)
}
#[test]
fn reads_a_continuation_byte_without_losing_its_raw_origin() {
    let buffer = buffer();
    let selected = buffer.native_byte_text(native(0, 3)..native(0, 4)).unwrap();
    assert_eq!(selected.to_bytes(), [0x81]);
    assert_eq!(selected.raw_byte_at(0), Some(0x81));
    assert_eq!(buffer.snapshot().byte_text().to_bytes(), b"A\x80\xcc\x81B");
}
#[test]
fn deleting_a_partial_scalar_preserves_the_prefix_and_undo() {
    let mut buffer = buffer();
    let before = buffer.snapshot().byte_text();
    let prepared = buffer
        .prepare_native_edit(native(0, 3)..native(0, 4), "".into(), native(0, 3))
        .unwrap();
    assert_eq!(prepared.edit.range, 3..5);
    assert_eq!(prepared.edit.text.to_bytes(), [0xcc]);
    assert_eq!(prepared.cursor_after, Pos { line: 0, byte: 5 });
    let change = buffer.apply(Transaction {
        edits: vec![prepared.edit],
        mark_policy: prepared.mark_policy,
        undo_save: UndoSave::Save,
        cursor_before: Pos { line: 0, byte: 4 },
        cursor_after: prepared.cursor_after,
    });
    assert_eq!(buffer.snapshot().byte_text().to_bytes(), b"A\x80\xccB");
    assert_eq!(change.inverse[0].text.to_bytes(), b"\xcc\x81");
    buffer.undo().unwrap();
    assert_eq!(buffer.snapshot().byte_text(), before);
    buffer.redo().unwrap();
    assert_eq!(buffer.snapshot().byte_text().to_bytes(), b"A\x80\xccB");
}
#[test]
fn inserting_inside_a_scalar_preserves_both_fragments() {
    let mut buffer = buffer();
    let prepared = buffer
        .prepare_native_edit(native(0, 3)..native(0, 3), "Q".into(), native(0, 4))
        .unwrap();
    assert_eq!(prepared.edit.range, 3..5);
    assert_eq!(prepared.edit.text.to_bytes(), b"\xccQ\x81");
    assert_eq!(prepared.cursor_after, Pos { line: 0, byte: 6 });
    buffer.apply(Transaction {
        edits: vec![prepared.edit],
        mark_policy: prepared.mark_policy,
        undo_save: UndoSave::Save,
        cursor_before: Pos { line: 0, byte: 4 },
        cursor_after: prepared.cursor_after,
    });
    assert_eq!(buffer.snapshot().byte_text().to_bytes(), b"A\x80\xccQ\x81B");
    buffer.undo().unwrap();
    assert_eq!(buffer.snapshot().byte_text().to_bytes(), b"A\x80\xcc\x81B");
}
#[test]
fn an_aligned_slice_preserves_existing_provenance() {
    let original = ByteText::from_bytes(b"A\x80\xcc\x81B");
    let buffer = Buffer::with_empty_buffer(original.clone(), false);
    assert_eq!(
        buffer.native_byte_text(native(0, 0)..native(0, 5)).unwrap(),
        original
    );
}
#[test]
fn invalid_native_ranges_do_not_change_the_buffer() {
    let buffer = buffer();
    let before = buffer.snapshot();
    for range in [
        native(0, 5)..native(0, 6),
        native(1, 0)..native(1, 0),
        native(0, 3)..native(0, 2),
    ] {
        assert!(buffer.native_byte_text(range.clone()).is_none());
        assert!(
            buffer
                .prepare_native_edit(range, "".into(), native(0, 0))
                .is_none()
        );
    }
    assert_eq!(buffer.snapshot(), before);
}
#[test]
fn ordinary_transactions_still_reject_partial_utf8_ranges() {
    let mut buffer = buffer();
    let before = buffer.snapshot();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        buffer.apply(Transaction {
            edits: vec![Edit {
                range: 4..5,
                text: "".into(),
            }],
            mark_policy: MarkPolicy::Text,
            undo_save: UndoSave::Save,
            cursor_before: Pos::default(),
            cursor_after: Pos::default(),
        })
    }));
    assert!(result.is_err());
    assert_eq!(buffer.snapshot(), before);
}

#[test]
fn every_byte_slice_and_edit_matches_the_physical_byte_oracle() {
    let original = b"A\x80\xf0\x9f\x8d\x95\xcc\x81\xffB";
    for first in 0..=original.len() {
        for last in first..=original.len() {
            for replacement in [b"".as_slice(), b"Q", "日".as_bytes(), b"\x81"] {
                let mut buffer = Buffer::with_empty_buffer(ByteText::from_bytes(original), false);
                let selected = buffer
                    .native_byte_text(native(0, first)..native(0, last))
                    .unwrap();
                assert_eq!(
                    selected.to_bytes(),
                    original[first..last],
                    "slice {first}..{last}"
                );
                let cursor = native(0, first + replacement.len());
                let prepared = buffer
                    .prepare_native_edit(
                        native(0, first)..native(0, last),
                        ByteText::from_bytes(replacement),
                        cursor,
                    )
                    .unwrap();
                let mut expected = original.to_vec();
                expected.splice(first..last, replacement.iter().copied());
                let after = prepared.cursor_after;
                let before = buffer.native_storage_position(native(0, first)).unwrap();
                buffer.apply(Transaction {
                    edits: vec![prepared.edit],
                    mark_policy: prepared.mark_policy,
                    undo_save: UndoSave::Save,
                    cursor_before: before,
                    cursor_after: after,
                });
                assert_eq!(
                    buffer.snapshot().byte_text().to_bytes(),
                    expected,
                    "edit {first}..{last} {replacement:?}"
                );
                assert_eq!(buffer.native_byte_column(after), Some(cursor.column));
                if expected != original {
                    buffer.undo().unwrap();
                    assert_eq!(
                        buffer.snapshot().byte_text(),
                        ByteText::from_bytes(original)
                    );
                    buffer.redo().unwrap();
                    assert_eq!(buffer.snapshot().byte_text().to_bytes(), expected);
                }
            }
        }
    }
}

#[test]
fn multiline_marks_use_the_semantic_start_column() {
    let source = b"A\x80\xcc\x81B\nXtgtY";
    let mut reference_text = ByteText::from("");
    for byte in source {
        reference_text.push_text(&ByteText::from_bytes(&[*byte]));
    }
    let mut reference = Buffer::with_empty_buffer(reference_text, false);
    let mut actual = Buffer::with_empty_buffer(ByteText::from_bytes(source), false);
    for buffer in [&mut reference, &mut actual] {
        buffer.set_mark('a', Pos { line: 1, byte: 4 });
    }
    let prepared = actual
        .prepare_native_edit(native(0, 3)..native(1, 1), "".into(), native(0, 3))
        .unwrap();
    assert_eq!(
        prepared.mark_policy,
        MarkPolicy::NativeText { start_column: 3 }
    );
    actual.apply(Transaction {
        edits: vec![prepared.edit],
        mark_policy: prepared.mark_policy,
        undo_save: UndoSave::Save,
        cursor_before: Pos { line: 0, byte: 4 },
        cursor_after: prepared.cursor_after,
    });
    reference.apply(Transaction {
        edits: vec![Edit {
            range: 5..10,
            text: "".into(),
        }],
        mark_policy: MarkPolicy::Text,
        undo_save: UndoSave::Save,
        cursor_before: Pos { line: 0, byte: 5 },
        cursor_after: Pos { line: 0, byte: 5 },
    });
    assert_eq!(
        actual.snapshot().byte_text(),
        reference.snapshot().byte_text()
    );
    assert_eq!(actual.mark('a'), reference.mark('a'));
    actual.undo().unwrap();
    assert_eq!(actual.snapshot().byte_text(), ByteText::from_bytes(source));
    assert_eq!(actual.mark('a'), Some(Pos { line: 1, byte: 4 }));
}
