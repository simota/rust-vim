use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction, UndoSave};

fn delete(buffer: &mut Buffer) {
    buffer.apply(Transaction {
        undo_save: UndoSave::Save,
        edits: vec![Edit {
            range: 0..1,
            text: "".into(),
        }],
        mark_policy: MarkPolicy::Text,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
}

#[test]
fn saves_keep_the_open_group_and_follow_undo_and_redo() {
    let mut buffer = Buffer::new("abcdef".into());
    delete(&mut buffer);
    assert!(buffer.record_undo_save(1));
    delete(&mut buffer);
    assert_eq!(buffer.undo_sequence(), 1);
    assert_eq!(buffer.undo_save_number(), 1);
    assert_eq!(buffer.latest_undo_save_number(), 1);
    buffer.undo();
    assert_eq!(buffer.text(), "abcdef");
    assert_eq!(buffer.undo_save_number(), 0);
    buffer.redo();
    assert_eq!(buffer.text(), "cdef");
    assert_eq!(buffer.undo_save_number(), 1);
}

#[test]
fn repeated_saves_replace_the_header_save_number() {
    let mut buffer = Buffer::new("abcdef".into());
    delete(&mut buffer);
    assert!(buffer.record_undo_save(1));
    assert!(buffer.record_undo_save(1));
    assert_eq!(buffer.latest_undo_save_number(), 2);
    buffer.undo();
    assert_eq!(buffer.undo_save_number(), 1);
    buffer.redo();
    assert_eq!(buffer.undo_save_number(), 2);
}

#[test]
fn a_delayed_save_marks_the_captured_sequence_without_marking_a_new_branch() {
    let mut buffer = Buffer::new("abcdef".into());
    delete(&mut buffer);
    buffer.close_undo_group();
    delete(&mut buffer);
    let captured = buffer.undo_sequence();
    buffer.undo();
    delete(&mut buffer);
    assert_eq!(buffer.undo_sequence(), 3);
    assert!(buffer.record_undo_save(captured));
    assert_eq!(buffer.undo_save_number(), 0);
    assert_eq!(buffer.latest_undo_save_number(), 1);
    buffer.move_to_undo_sequence(captured).unwrap();
    assert_eq!(buffer.undo_save_number(), 1);
    buffer.move_to_undo_sequence(3).unwrap();
    assert_eq!(buffer.undo_save_number(), 0);
}

#[test]
fn saving_the_root_counts_a_write_without_creating_an_undo_header() {
    let mut buffer = Buffer::new("abcdef".into());
    assert!(buffer.record_undo_save(0));
    assert_eq!(buffer.undo_save_number(), 1);
    assert_eq!(buffer.latest_undo_save_number(), 1);
    assert!(buffer.undo().is_none());
    assert!(!buffer.record_undo_save(99));
    assert_eq!(buffer.latest_undo_save_number(), 1);
}

#[test]
fn file_history_targets_use_saved_changes_and_count_unsaved_changes_once() {
    let mut buffer = Buffer::new("abcdef".into());
    delete(&mut buffer);
    buffer.record_undo_save(1);
    buffer.close_undo_group();
    delete(&mut buffer);
    buffer.record_undo_save(2);
    buffer.close_undo_group();
    delete(&mut buffer);
    assert_eq!(buffer.undo_file_target(false, 1), 2);
    assert_eq!(buffer.undo_file_target(false, 2), 1);
    assert_eq!(buffer.undo_file_target(false, 3), 0);
    assert_eq!(buffer.undo_file_target(false, 0), 2);
    assert_eq!(buffer.undo_file_target(true, 0), 2);
    buffer.move_to_undo_sequence(0).unwrap();
    assert_eq!(buffer.undo_file_target(true, 1), 1);
    assert_eq!(buffer.undo_file_target(true, 2), 2);
    assert_eq!(buffer.undo_file_target(true, 3), 3);
}

#[test]
fn file_history_targets_skip_replaced_save_numbers_and_handle_no_saves() {
    let mut buffer = Buffer::new("abcdef".into());
    delete(&mut buffer);
    buffer.close_undo_group();
    delete(&mut buffer);
    assert_eq!(buffer.undo_file_target(false, 0), 0);
    assert_eq!(buffer.undo_file_target(false, 1), 0);
    assert_eq!(buffer.undo_file_target(true, 1), 2);
    buffer.move_to_undo_sequence(1).unwrap();
    buffer.record_undo_save(1);
    buffer.record_undo_save(1);
    buffer.move_to_undo_sequence(2).unwrap();
    assert_eq!(buffer.undo_file_target(false, 1), 1);
    assert_eq!(buffer.undo_file_target(false, 2), 0);
}

#[test]
fn file_history_targets_reach_saved_states_on_other_branches() {
    let mut buffer = Buffer::new("abcdef".into());
    delete(&mut buffer);
    buffer.record_undo_save(1);
    buffer.close_undo_group();
    delete(&mut buffer);
    buffer.record_undo_save(2);
    buffer.undo();
    delete(&mut buffer);
    buffer.record_undo_save(3);
    assert_eq!(buffer.undo_file_target(false, 1), 2);
    buffer.move_to_undo_sequence(2).unwrap();
    assert_eq!(buffer.undo_file_target(true, 1), 3);
}

#[test]
fn equidistant_file_targets_follow_the_walk_back_to_the_oldest_header() {
    let mut buffer = Buffer::new("abcdef".into());
    delete(&mut buffer);
    buffer.record_undo_save(1);
    buffer.close_undo_group();
    delete(&mut buffer);
    buffer.record_undo_save(2);
    buffer.record_undo_save(2);
    buffer.close_undo_group();
    delete(&mut buffer);
    buffer.record_undo_save(3);
    buffer.move_to_undo_sequence(0).unwrap();
    assert_eq!(buffer.undo_file_target(true, 2), 1);
}

#[test]
fn maximum_forward_counts_select_native_wrapped_targets() {
    let mut buffer = Buffer::new("abcdef".into());
    delete(&mut buffer);
    buffer.close_undo_group();
    delete(&mut buffer);
    buffer.close_undo_group();
    delete(&mut buffer);
    buffer.move_to_undo_sequence(1).unwrap();
    assert_eq!(buffer.undo_sequence_target(true, isize::MAX as usize), 2);

    let mut buffer = Buffer::new("abcdef".into());
    buffer.record_undo_save(0);
    delete(&mut buffer);
    buffer.close_undo_group();
    delete(&mut buffer);
    buffer.move_to_undo_sequence(0).unwrap();
    assert_eq!(buffer.undo_file_target(true, isize::MAX as usize), 0);
}
