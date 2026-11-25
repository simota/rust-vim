use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction, UndoSave};

fn edit(buffer: &mut Buffer, range: std::ops::Range<usize>, text: &str, policy: MarkPolicy) {
    buffer.apply(Transaction {
        edits: vec![Edit {
            range,
            text: text.into(),
        }],
        mark_policy: policy,
        undo_save: UndoSave::Save,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    buffer.close_undo_group();
}

#[test]
fn an_opted_in_buffer_records_edits_undo_and_redo_in_order() {
    let mut buffer = Buffer::new("one\ntwo".into());
    buffer.set_journal_recording(true);
    edit(&mut buffer, 0..3, "first", MarkPolicy::Text);
    buffer.undo().unwrap();
    buffer.redo().unwrap();
    let recorded = buffer.take_journal_notices();
    assert_eq!(recorded.len(), 3);
    for (i, (entry, (before, after, inserted))) in recorded
        .iter()
        .zip([(0, 3, "first"), (0, 5, "one"), (0, 3, "first")])
        .enumerate()
    {
        assert_eq!(entry.notice.version_before, i as u64);
        assert_eq!(entry.notice.version_after, i as u64 + 1);
        assert_eq!(entry.notice.edits.len(), 1);
        assert_eq!(entry.notice.edits[0].range, before..after);
        assert_eq!(entry.notice.edits[0].text.as_str(), inserted);
        assert!(!entry.empty);
    }
    assert!(buffer.take_journal_notices().is_empty());
}

#[test]
fn reload_is_a_new_document_baseline_and_disabled_buffers_emit_no_journal() {
    let mut buffer = Buffer::new("first".into());
    edit(&mut buffer, 0..5, "second", MarkPolicy::Text);
    assert!(buffer.take_journal_notices().is_empty());
    buffer.set_journal_recording(true);
    edit(
        &mut buffer,
        0..6,
        "disk",
        MarkPolicy::Reload { empty: false },
    );
    assert!(buffer.take_journal_notices().is_empty());
    edit(
        &mut buffer,
        0..4,
        "",
        MarkPolicy::Linewise {
            at: 0,
            deleted: 1,
            inserted: 0,
        },
    );
    let entries = buffer.take_journal_notices();
    assert_eq!(entries.len(), 1);
    assert!(entries[0].empty);
    assert_eq!(entries[0].notice.version_before, 2);
}

#[test]
fn undo_and_redo_record_the_logical_empty_buffer_state() {
    let mut buffer = Buffer::new("one".into());
    buffer.set_journal_recording(true);
    edit(
        &mut buffer,
        0..3,
        "",
        MarkPolicy::Linewise {
            at: 0,
            deleted: 1,
            inserted: 0,
        },
    );
    buffer.undo().unwrap();
    buffer.redo().unwrap();
    let states: Vec<_> = buffer
        .take_journal_notices()
        .iter()
        .map(|record| record.empty)
        .collect();
    assert_eq!(states, [true, false, true]);
}
