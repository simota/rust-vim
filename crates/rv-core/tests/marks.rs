use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction};

fn apply(buffer: &mut Buffer, range: std::ops::Range<usize>, text: &str, policy: MarkPolicy) {
    buffer.apply(Transaction {
        undo_save: rv_core::UndoSave::Save,
        edits: vec![Edit {
            range,
            text: text.into(),
        }],
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
        mark_policy: policy,
    });
}

#[test]
fn text_edits_preserve_named_mark_columns() {
    let mut buffer = Buffer::new("abc".into());
    buffer.set_mark('a', Pos { line: 0, byte: 1 });
    apply(&mut buffer, 1..1, "X", MarkPolicy::Text);
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 1 }));
    apply(&mut buffer, 0..2, "", MarkPolicy::Text);
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 1 }));
}

#[test]
fn line_insertions_and_deletions_move_or_remove_marks() {
    let mut buffer = Buffer::new("abc\ndef".into());
    buffer.set_mark('a', Pos { line: 0, byte: 0 });
    buffer.set_mark('b', Pos { line: 1, byte: 0 });
    apply(
        &mut buffer,
        4..4,
        "new\n",
        MarkPolicy::Linewise {
            at: 1,
            deleted: 0,
            inserted: 1,
        },
    );
    assert_eq!(buffer.mark('b'), Some(Pos { line: 2, byte: 0 }));
    apply(
        &mut buffer,
        0..4,
        "",
        MarkPolicy::Linewise {
            at: 0,
            deleted: 1,
            inserted: 0,
        },
    );
    assert_eq!(buffer.mark('a'), None);
    assert_eq!(buffer.mark('b'), Some(Pos { line: 1, byte: 0 }));
}

#[test]
fn splitting_text_moves_only_marks_on_later_lines() {
    let mut buffer = Buffer::new("abc\ndef".into());
    buffer.set_mark('a', Pos { line: 0, byte: 2 });
    buffer.set_mark('b', Pos { line: 1, byte: 1 });
    apply(&mut buffer, 0..0, "\n", MarkPolicy::Text);
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 2 }));
    assert_eq!(buffer.mark('b'), Some(Pos { line: 2, byte: 1 }));
}

#[test]
fn invalid_transaction_keeps_marks_and_version() {
    let mut buffer = Buffer::new("日".into());
    buffer.set_mark('a', Pos::default());
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        apply(
            &mut buffer,
            1..2,
            "",
            MarkPolicy::Linewise {
                at: 0,
                deleted: 1,
                inserted: 0,
            },
        )
    }));
    assert!(result.is_err());
    assert_eq!(buffer.mark('a'), Some(Pos::default()));
    assert_eq!(buffer.version(), 0);
}

#[test]
fn later_invalid_edit_rolls_back_mark_adjustments() {
    let mut buffer = Buffer::new("日\n本".into());
    buffer.set_mark('a', Pos { line: 1, byte: 0 });
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        buffer.apply(Transaction {
            undo_save: rv_core::UndoSave::Save,
            edits: vec![
                Edit {
                    range: 0..0,
                    text: "new\n".into(),
                },
                Edit {
                    range: 5..6,
                    text: "".into(),
                },
            ],
            cursor_before: Pos::default(),
            cursor_after: Pos::default(),
            mark_policy: MarkPolicy::Linewise {
                at: 0,
                deleted: 0,
                inserted: 1,
            },
        });
    }));
    assert!(result.is_err());
    assert_eq!(buffer.mark('a'), Some(Pos { line: 1, byte: 0 }));
    assert_eq!(buffer.text(), "日\n本");
    assert_eq!(buffer.version(), 0);
}

#[test]
fn deleting_the_last_line_invalidates_its_marks() {
    let mut buffer = Buffer::new("abc\ndef".into());
    buffer.set_mark('a', Pos { line: 0, byte: 1 });
    buffer.set_mark('b', Pos { line: 1, byte: 1 });
    apply(
        &mut buffer,
        3..7,
        "",
        MarkPolicy::Linewise {
            at: 1,
            deleted: 1,
            inserted: 0,
        },
    );
    assert_eq!(buffer.text(), "abc");
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 1 }));
    assert_eq!(buffer.mark('b'), None);
}

#[test]
fn characterwise_deletion_removes_interior_marks_and_offsets_last_line() {
    let mut buffer = Buffer::new("abc\n  def\nxyz".into());
    buffer.set_mark('a', Pos { line: 0, byte: 2 });
    buffer.set_mark('b', Pos { line: 1, byte: 1 });
    buffer.set_mark('c', Pos { line: 2, byte: 2 });
    apply(&mut buffer, 1..12, "", MarkPolicy::Text);
    assert_eq!(buffer.text(), "az");
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 2 }));
    assert_eq!(buffer.mark('b'), None);
    assert_eq!(buffer.mark('c'), Some(Pos { line: 0, byte: 3 }));
}

#[test]
fn joining_lines_adjusts_columns_and_clamps_removed_indent() {
    let mut buffer = Buffer::new("abc\n  def\nxyz".into());
    for (name, byte) in [('a', 0), ('b', 1), ('c', 2), ('d', 5)] {
        buffer.set_mark(name, Pos { line: 1, byte });
    }
    buffer.set_mark('e', Pos { line: 2, byte: 2 });
    apply(&mut buffer, 3..6, " ", MarkPolicy::Join);
    assert_eq!(buffer.text(), "abc def\nxyz");
    for (name, byte) in [('a', 3), ('b', 3), ('c', 4), ('d', 7)] {
        assert_eq!(buffer.mark(name), Some(Pos { line: 0, byte }));
    }
    assert_eq!(buffer.mark('e'), Some(Pos { line: 1, byte: 2 }));
}

#[test]
fn deleting_an_empty_last_line_or_all_lines_invalidates_marks() {
    let mut buffer = Buffer::new("abc\n".into());
    buffer.set_mark('a', Pos { line: 0, byte: 2 });
    buffer.set_mark('b', Pos { line: 1, byte: 0 });
    apply(
        &mut buffer,
        3..4,
        "",
        MarkPolicy::Linewise {
            at: 1,
            deleted: 1,
            inserted: 0,
        },
    );
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 2 }));
    assert_eq!(buffer.mark('b'), None);
    apply(
        &mut buffer,
        0..3,
        "",
        MarkPolicy::Linewise {
            at: 0,
            deleted: 1,
            inserted: 0,
        },
    );
    assert_eq!(buffer.text(), "");
    assert_eq!(buffer.mark('a'), None);
}

#[test]
fn inconsistent_line_metadata_does_not_commit_text_marks_or_version() {
    let mut buffer = Buffer::new("abc".into());
    buffer.set_mark('a', Pos::default());
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        apply(
            &mut buffer,
            0..0,
            "\n",
            MarkPolicy::Linewise {
                at: 0,
                deleted: 0,
                inserted: 2,
            },
        );
    }));
    assert!(result.is_err());
    assert_eq!(buffer.text(), "abc");
    assert_eq!(buffer.mark('a'), Some(Pos::default()));
    assert_eq!(buffer.version(), 0);
}

#[test]
fn linewise_metadata_adjusts_marks_once_for_the_whole_transaction() {
    let mut buffer = Buffer::new("abc\ndef\nghi\njkl".into());
    for (name, line) in [('a', 0), ('b', 1), ('c', 2), ('d', 3)] {
        buffer.set_mark(name, Pos { line, byte: 1 });
    }
    buffer.apply(Transaction {
        undo_save: rv_core::UndoSave::Save,
        edits: vec![
            Edit {
                range: 4..8,
                text: "".into(),
            },
            Edit {
                range: 4..8,
                text: "".into(),
            },
        ],
        mark_policy: MarkPolicy::Linewise {
            at: 1,
            deleted: 2,
            inserted: 0,
        },
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    assert_eq!(buffer.text(), "abc\njkl");
    assert_eq!(buffer.version(), 1);
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 1 }));
    assert_eq!(buffer.mark('b'), None);
    assert_eq!(buffer.mark('c'), None);
    assert_eq!(buffer.mark('d'), Some(Pos { line: 1, byte: 1 }));
}
