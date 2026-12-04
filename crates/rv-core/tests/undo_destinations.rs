use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction, UndoSave};

fn edit(buffer: &mut Buffer, range: std::ops::Range<usize>, text: &str, policy: UndoSave) {
    buffer.apply(Transaction {
        undo_save: policy,
        edits: vec![Edit {
            range,
            text: text.into(),
        }],
        mark_policy: MarkPolicy::Text,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    buffer.close_undo_group();
}
fn three_changes() -> Buffer {
    let mut buffer = Buffer::new("abcdef".into());
    for _ in 0..3 {
        edit(&mut buffer, 0..1, "", UndoSave::Save);
    }
    buffer
}
#[test]
fn sequence_resolution_distinguishes_a_missing_target_from_the_origin() {
    let mut buffer = three_changes();
    let text = buffer.text();
    edit(&mut buffer, 0..text.len(), &text, UndoSave::Reset);
    let version = buffer.version();
    assert_eq!(buffer.undo_sequence(), 3);
    assert!(buffer.undo_sequence_destination(false, 1).is_none());
    assert!(buffer.undo_sequence_destination(true, 1).is_none());
    assert_eq!(
        buffer.undo_sequence_destination(false, 9).unwrap().sequence,
        3
    );
    assert_eq!(buffer.text(), "def");
    assert_eq!(buffer.version(), version);
    assert_eq!(buffer.undo_sequence(), 3);
}
#[test]
fn step_direction_queries_leave_both_branches_unchanged() {
    let mut buffer = three_changes();
    buffer.undo();
    buffer.undo();
    edit(&mut buffer, 0..1, "", UndoSave::Save);
    assert_eq!(buffer.undo_sequence(), 4);
    let version = buffer.version();
    assert_eq!(buffer.undo_step_is_backwards(3), Some(true));
    assert_eq!(buffer.undo_step_is_backwards(0), Some(true));
    assert_eq!(buffer.undo_step_is_backwards(4), None);
    assert_eq!(buffer.undo_step_is_backwards(usize::MAX), None);
    assert_eq!(buffer.text(), "cdef");
    assert_eq!(buffer.version(), version);
    assert_eq!(buffer.undo_sequence(), 4);
    buffer.undo();
    assert_eq!(buffer.undo_sequence(), 1);
    assert_eq!(buffer.undo_step_is_backwards(3), Some(false));
    assert_eq!(buffer.undo_step_is_backwards(4), Some(false));
}
#[test]
fn missing_sequence_reserves_the_other_branch_before_its_first_header() {
    let mut buffer = three_changes();
    let text = buffer.text();
    edit(&mut buffer, 0..text.len(), &text, UndoSave::Reset);
    edit(&mut buffer, 0..1, "", UndoSave::Save);
    buffer.undo();
    edit(&mut buffer, 0..1, "", UndoSave::Save);
    assert_eq!(buffer.undo_sequence(), 5);
    let target = buffer.undo_sequence_destination(false, 2).unwrap();
    assert_eq!(target.sequence, 0);
    buffer.move_to_undo_sequence(target.sequence).unwrap();
    assert!(buffer.finish_undo_target(target));
    assert_eq!(buffer.text(), "def");
    assert_eq!(buffer.applied_undo_sequence(), 0);
    assert_eq!(buffer.undo_sequence(), 3);
    assert!(buffer.undo_sequence_destination(false, 1).is_none());
    assert_eq!(
        buffer.undo_sequence_destination(true, 1).unwrap().sequence,
        4
    );
    buffer.redo();
    assert_eq!(buffer.undo_sequence(), 4);
    assert_eq!(buffer.text(), "ef");
}

#[test]
fn file_destination_distinguishes_a_saved_current_header_from_no_newer_save() {
    let mut buffer = three_changes();
    assert!(buffer.record_undo_save(3));
    let version = buffer.version();
    assert!(buffer.undo_file_destination(true, 1).is_none());
    assert!(buffer.undo_file_destination(true, 9).is_none());
    assert_eq!(buffer.undo_file_destination(false, 0).unwrap().sequence, 3);
    assert_eq!(buffer.undo_file_destination(true, 0).unwrap().sequence, 3);
    assert_eq!(buffer.undo_file_destination(false, 1).unwrap().sequence, 0);
    assert_eq!(buffer.version(), version);
    assert_eq!(buffer.undo_sequence(), 3);
    assert_eq!(buffer.text(), "def");
    buffer.move_to_undo_sequence(0).unwrap();
    assert_eq!(buffer.undo_file_destination(true, 1).unwrap().sequence, 3);
}

#[test]
fn unloaded_file_history_has_no_missing_save_destination() {
    let mut buffer = three_changes();
    assert!(buffer.record_undo_save(3));
    assert!(buffer.record_undo_save(3));
    let text = buffer.text();
    edit(&mut buffer, 0..text.len(), &text, UndoSave::Reset);
    let version = buffer.version();
    assert!(buffer.undo_file_destination(false, 1).is_none());
    assert!(buffer.undo_file_destination(true, 1).is_none());
    assert!(buffer.undo_file_destination(false, 0).is_none());
    assert!(buffer.undo_file_destination(true, 0).is_none());
    assert_eq!(buffer.undo_file_destination(false, 9).unwrap().sequence, 3);
    assert_eq!(buffer.version(), version);
    assert_eq!(buffer.undo_sequence(), 3);
}

#[test]
fn time_destination_resolves_equal_timestamps_without_mutating_the_history() {
    let mut buffer = Buffer::new("abcdef".into());
    buffer.set_undo_time(1000);
    for _ in 0..3 {
        edit(&mut buffer, 0..1, "", UndoSave::Save);
    }
    let version = buffer.version();
    assert!(buffer.find_undo_time_destination(0).is_none());
    assert!(buffer.find_undo_time_destination(1).is_none());
    assert_eq!(buffer.find_undo_time_destination(-1).unwrap().sequence, 0);
    assert_eq!(buffer.version(), version);
    assert_eq!(buffer.undo_sequence(), 3);
    assert_eq!(buffer.text(), "def");
    buffer.move_to_undo_sequence(0).unwrap();
    assert_eq!(buffer.find_undo_time_destination(0).unwrap().sequence, 3);
}

#[test]
fn unloaded_time_history_distinguishes_no_candidate_from_the_origin() {
    let mut buffer = Buffer::new("abcdef".into());
    buffer.set_undo_time(1000);
    for _ in 0..3 {
        edit(&mut buffer, 0..1, "", UndoSave::Save);
    }
    let text = buffer.text();
    edit(&mut buffer, 0..text.len(), &text, UndoSave::Reset);
    let version = buffer.version();
    assert!(buffer.find_undo_time_destination(-1).is_none());
    assert!(buffer.find_undo_time_destination(0).is_none());
    assert!(buffer.find_undo_time_destination(9).is_none());
    assert_eq!(
        buffer.find_undo_time_destination(-2000).unwrap().sequence,
        3
    );
    assert_eq!(buffer.version(), version);
    assert_eq!(buffer.undo_sequence(), 3);
    assert_eq!(buffer.undo_time(), 1001);
}
