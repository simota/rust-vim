use rv_core::{Buffer, Edit, EditCoordinates, MarkPolicy, Pos, Transaction, UndoSave};

#[test]
fn sequential_coordinates_include_utf8_and_multiline_replacements() {
    let mut buffer = Buffer::new("αXYZ\nold\ntail".into());
    let baseline = buffer.snapshot();
    let edits = vec![
        Edit {
            range: 2..5,
            text: "日\nβ".into(),
        },
        Edit {
            range: 9..12,
            text: "NEW\n".into(),
        },
        Edit {
            range: 15..18,
            text: "".into(),
        },
    ];
    assert_eq!(
        baseline.edit_coordinates(&edits).unwrap(),
        [
            EditCoordinates {
                old: 2..5,
                new_end_byte: 8,
                start: Pos { line: 0, byte: 2 },
                old_end: Pos { line: 0, byte: 5 },
                new_end: Pos { line: 1, byte: 2 },
            },
            EditCoordinates {
                old: 9..12,
                new_end_byte: 13,
                start: Pos { line: 2, byte: 0 },
                old_end: Pos { line: 2, byte: 3 },
                new_end: Pos { line: 3, byte: 0 },
            },
            EditCoordinates {
                old: 15..18,
                new_end_byte: 15,
                start: Pos { line: 4, byte: 1 },
                old_end: Pos { line: 4, byte: 4 },
                new_end: Pos { line: 4, byte: 1 },
            },
        ],
    );
    buffer.apply(Transaction {
        edits,
        mark_policy: MarkPolicy::Text,
        undo_save: UndoSave::Save,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    assert_eq!(buffer.text(), "α日\nβ\nNEW\n\nt");
    assert_eq!(baseline.text(), "αXYZ\nold\ntail");
}

#[test]
fn malformed_coordinates_are_rejected_without_mutating_the_snapshot() {
    let baseline = Buffer::new("α\nline".into()).snapshot();
    for (start, end) in [(1, 2), (2, 1), (0, 9)] {
        let range = start..end;
        assert!(
            baseline
                .edit_coordinates(&[Edit {
                    range,
                    text: "".into()
                }])
                .is_none()
        );
    }
    assert_eq!(baseline.text(), "α\nline");
}
