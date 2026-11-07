use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction, UndoBranch, UndoSave};

fn edit(buffer: &mut Buffer, text: &str) {
    buffer.apply(Transaction {
        undo_save: UndoSave::Save,
        edits: vec![Edit {
            range: 0..1,
            text: text.into(),
        }],
        mark_policy: MarkPolicy::Text,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
}

#[test]
fn no_headers_produce_no_branches() {
    let buffer = Buffer::new("abcdef".into());
    assert!(buffer.undo_branches().is_empty());
}

#[test]
fn linear_history_reports_the_leaf_depth_and_its_own_saved_number() {
    let mut buffer = Buffer::new("abcdef".into());
    buffer.set_undo_time(1000);
    edit(&mut buffer, "");
    buffer.record_undo_save(1);
    buffer.close_undo_group();
    edit(&mut buffer, "");
    buffer.record_undo_save(2);
    assert_eq!(
        buffer.undo_branches(),
        vec![UndoBranch {
            sequence: 2,
            changes: 2,
            timestamp: 1000,
            save_number: 2
        }]
    );
    buffer.close_undo_group();
    buffer.set_undo_time(1010);
    edit(&mut buffer, "");
    assert_eq!(
        buffer.undo_branches(),
        vec![UndoBranch {
            sequence: 3,
            changes: 3,
            timestamp: 1010,
            save_number: 0
        }]
    );
}

#[test]
fn alternate_branches_keep_their_depth_and_creation_time_after_switching() {
    let mut buffer = Buffer::new("abcdef".into());
    buffer.set_undo_time(1000);
    edit(&mut buffer, "");
    buffer.close_undo_group();
    buffer.set_undo_time(1010);
    edit(&mut buffer, "");
    buffer.undo();
    buffer.set_undo_time(1020);
    edit(&mut buffer, "Z");
    let expected = vec![
        UndoBranch {
            sequence: 2,
            changes: 2,
            timestamp: 1010,
            save_number: 0,
        },
        UndoBranch {
            sequence: 3,
            changes: 2,
            timestamp: 1020,
            save_number: 0,
        },
    ];
    assert_eq!(buffer.undo_branches(), expected);
    buffer.move_to_undo_sequence(2).unwrap();
    assert_eq!(buffer.undo_branches(), expected);
}

#[test]
fn an_allocated_empty_header_remains_a_leaf_in_the_list() {
    let mut buffer = Buffer::new("abcdef".into());
    buffer.set_undo_time(1000);
    buffer.save_undo_header(Pos::default());
    assert_eq!(
        buffer.undo_branches(),
        vec![UndoBranch {
            sequence: 1,
            changes: 1,
            timestamp: 1000,
            save_number: 0
        }]
    );
}
