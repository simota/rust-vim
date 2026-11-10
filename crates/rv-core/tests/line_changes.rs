use rv_core::{Buffer, Edit, LineChanges, MarkPolicy, Pos, Transaction, UndoSave};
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
}
#[test]
fn inserted_lines_and_later_character_edits_accumulate_in_current_coordinates() {
    let mut buffer = Buffer::new("abcdef\nnext\nlast".into());
    assert_eq!(buffer.take_line_changes(), None);
    edit(
        &mut buffer,
        6..6,
        "\nadded",
        MarkPolicy::Linewise {
            at: 1,
            deleted: 0,
            inserted: 1,
        },
    );
    edit(&mut buffer, 1..2, "", MarkPolicy::Text);
    assert_eq!(
        buffer.take_line_changes(),
        Some(LineChanges {
            first: 0,
            end: 2,
            line_delta: 1
        })
    );
    let snapshot = buffer.snapshot();
    assert_eq!(buffer.take_line_changes(), None);
    assert_eq!(buffer.snapshot(), snapshot);
    assert_eq!(buffer.text(), "acdef\nadded\nnext\nlast");
}
#[test]
fn no_op_replacement_still_invalidates_the_replaced_line() {
    let mut buffer = Buffer::new("aaa\nnext".into());
    edit(&mut buffer, 0..1, "a", MarkPolicy::Text);
    assert_eq!(
        buffer.take_line_changes(),
        Some(LineChanges {
            first: 0,
            end: 1,
            line_delta: 0
        })
    );
    assert_eq!(buffer.text(), "aaa\nnext");
}
#[test]
fn deleting_before_a_pending_region_moves_its_end_and_undo_notifies_again() {
    let mut buffer = Buffer::new("a\nb\nc\nd".into());
    edit(&mut buffer, 6..7, "D", MarkPolicy::Text);
    buffer.close_undo_group();
    edit(
        &mut buffer,
        0..2,
        "",
        MarkPolicy::Linewise {
            at: 0,
            deleted: 1,
            inserted: 0,
        },
    );
    assert_eq!(
        buffer.take_line_changes(),
        Some(LineChanges {
            first: 0,
            end: 3,
            line_delta: -1
        })
    );
    assert_eq!(buffer.text(), "b\nc\nD");
    buffer.close_undo_group();
    buffer.undo().unwrap();
    assert_eq!(
        buffer.take_line_changes(),
        Some(LineChanges {
            first: 0,
            end: 2,
            line_delta: 1
        })
    );
    assert_eq!(buffer.text(), "a\nb\nc\nD");
}
