use rv_core::{Buffer, Edit, Pos, Transaction};

fn tx(edits: Vec<Edit>) -> Transaction {
    Transaction {
        undo_save: rv_core::UndoSave::Save,
        mark_policy: rv_core::MarkPolicy::Text,
        edits,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    }
}
fn edit(range: std::ops::Range<usize>, text: &str) -> Edit {
    Edit {
        range,
        text: text.into(),
    }
}

#[test]
fn sequential_byte_edits_and_inverse_restore_text() {
    let mut buffer = Buffer::new("日abc".into());
    let notice = buffer.apply(tx(vec![edit(3..4, "本語"), edit(9..11, "!")]));
    assert_eq!(buffer.text(), "日本語!");
    assert_eq!((notice.version_before, notice.version_after), (0, 1));
    buffer.apply(tx(notice.inverse));
    assert_eq!(buffer.text(), "日abc");
    assert_eq!(buffer.version(), 2);
}

#[test]
fn only_lf_separates_lines() {
    let buffer = Buffer::new("a\rb\u{85}c\u{2028}d\n終".into());
    assert_eq!(buffer.line_count(), 2);
    assert_eq!(buffer.line(0).as_deref(), Some("a\rb\u{85}c\u{2028}d\n"));
    assert_eq!(buffer.line(1).as_deref(), Some("終"));
    assert_eq!(buffer.line(2), None);
}

#[test]
fn snapshot_preserves_content_and_version_after_edit() {
    let mut buffer = Buffer::new("old".into());
    let snapshot = buffer.snapshot();
    buffer.apply(tx(vec![edit(0..3, "new")]));
    assert_eq!(snapshot.text(), "old");
    assert_eq!(snapshot.version(), 0);
    assert_eq!(buffer.snapshot().text(), "new");
}

#[test]
fn invalid_later_edit_does_not_commit_partial_changes() {
    let mut buffer = Buffer::new("日abc".into());
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        buffer.apply(tx(vec![edit(3..4, "本"), edit(1..2, "bad")]));
    }));
    assert!(result.is_err());
    assert_eq!(buffer.text(), "日abc");
    assert_eq!(buffer.version(), 0);
}

proptest::proptest! {
    #[test]
    fn edits_match_independent_string_model(steps in proptest::collection::vec((0usize..100, 0usize..100, ".{0,12}"), 0..100)) {
        let mut model = "日本語\nabc".to_owned();
        let mut buffer = Buffer::new(model.clone());
        for (a,b,insert) in steps {
            let boundaries: Vec<_> = model.char_indices().map(|(i,_)| i).chain(std::iter::once(model.len())).collect();
            let a = boundaries[a % boundaries.len()];
            let b = boundaries[b % boundaries.len()];
            let range = a.min(b)..a.max(b);
            buffer.apply(tx(vec![edit(range.clone(), &insert)]));
            model.replace_range(range, &insert);
            proptest::prop_assert_eq!(buffer.text(), model.as_str());
        }
    }
}

#[test]
fn snapshot_sharing_and_change_prefix_distinguish_replacement_and_edits() {
    let mut buffer = Buffer::new("abc\ndef".into());
    let before = buffer.snapshot();
    assert!(before.shares_text(&buffer.snapshot()));
    assert!(!before.shares_text(&Buffer::new("abc\ndef".into()).snapshot()));
    buffer.apply(tx(vec![edit(6..6, "X")]));
    assert!(!before.shares_text(&buffer.snapshot()));
    assert_eq!(buffer.changed_from(&before), Some(Pos { line: 1, byte: 1 }));
    let middle = buffer.snapshot();
    buffer.apply(tx(vec![edit(0..0, "new\n")]));
    assert_eq!(buffer.changed_from(&before), None);
    assert_eq!(buffer.changed_from(&middle), Some(Pos::default()));
    let after = buffer.snapshot();
    let error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        buffer.apply(tx(vec![edit(0..0, "日"), edit(1..2, "!")]));
    }));
    assert!(error.is_err());
    assert!(after.shares_text(&buffer.snapshot()));
    assert_eq!(buffer.changed_from(&middle), Some(Pos::default()));
}
