use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction};

fn apply(buffer: &mut Buffer, range: std::ops::Range<usize>, text: &str, policy: MarkPolicy) {
    buffer.apply(Transaction {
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
    apply(&mut buffer, 4..4, "new\n", MarkPolicy::Linewise);
    assert_eq!(buffer.mark('b'), Some(Pos { line: 2, byte: 0 }));
    apply(&mut buffer, 0..4, "", MarkPolicy::Linewise);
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
        apply(&mut buffer, 1..2, "", MarkPolicy::Linewise)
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
            mark_policy: MarkPolicy::Linewise,
        });
    }));
    assert!(result.is_err());
    assert_eq!(buffer.mark('a'), Some(Pos { line: 1, byte: 0 }));
    assert_eq!(buffer.text(), "日\n本");
    assert_eq!(buffer.version(), 0);
}
