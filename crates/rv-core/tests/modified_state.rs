use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction, UndoSave};

fn append(buffer: &mut Buffer, value: &str) {
    let at = buffer.text().len();
    buffer.apply(Transaction {
        undo_save: UndoSave::Save,
        edits: vec![Edit {
            range: at..at,
            text: value.into(),
        }],
        mark_policy: MarkPolicy::Text,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
}

#[test]
fn manual_flags_preserve_text_versions_history_and_save_counters() {
    let mut buffer = Buffer::new("AB".into());
    let text = buffer.snapshot();
    let version = buffer.version();
    let state = buffer.state_version();
    let sequence = buffer.undo_sequence();
    buffer.set_modified(true, 0);
    assert!(!buffer.matches_saved_state(0));
    buffer.set_modified(false, 0);
    assert!(buffer.matches_saved_state(0));
    assert!(text.shares_text(&buffer.snapshot()));
    assert_eq!(buffer.version(), version);
    assert_eq!(buffer.state_version(), state);
    assert_eq!(buffer.undo_sequence(), sequence);
    assert_eq!(buffer.undo_save_number(), 0);
    assert_eq!(buffer.latest_undo_save_number(), 0);
    assert!(buffer.undo().is_none());
}

#[test]
fn a_manual_clear_keeps_the_original_and_current_undo_states_clean() {
    let mut buffer = Buffer::new("AB".into());
    append(&mut buffer, "1");
    assert!(!buffer.matches_saved_state(0));
    buffer.set_modified(false, 0);
    assert!(buffer.matches_saved_state(0));
    buffer.undo().unwrap();
    assert_eq!(buffer.text(), "AB");
    assert!(buffer.matches_saved_state(0));
    buffer.redo().unwrap();
    assert_eq!(buffer.text(), "AB1");
    assert!(buffer.matches_saved_state(0));
    buffer.close_undo_group();
    append(&mut buffer, "2");
    assert!(!buffer.matches_saved_state(0));
    buffer.undo().unwrap();
    assert_eq!(buffer.text(), "AB1");
    assert!(buffer.matches_saved_state(0));
    buffer.redo().unwrap();
    assert_eq!(buffer.text(), "AB12");
    assert!(!buffer.matches_saved_state(0));
    assert_eq!(buffer.latest_undo_save_number(), 0);
}

#[test]
fn undo_restores_a_forced_flag_before_a_manually_cleared_change() {
    let mut buffer = Buffer::new("AB".into());
    buffer.set_modified(true, 0);
    append(&mut buffer, "1");
    buffer.set_modified(false, 0);
    assert!(buffer.matches_saved_state(0));
    buffer.undo().unwrap();
    assert!(!buffer.matches_saved_state(0));
    buffer.redo().unwrap();
    assert!(buffer.matches_saved_state(0));
    buffer.set_modified(true, 0);
    buffer.undo().unwrap();
    assert!(!buffer.matches_saved_state(0));
    buffer.redo().unwrap();
    assert!(!buffer.matches_saved_state(0));
}

#[test]
fn clearing_a_flag_does_not_split_the_open_undo_group() {
    let mut buffer = Buffer::new("AB".into());
    append(&mut buffer, "1");
    let sequence = buffer.undo_sequence();
    buffer.set_modified(false, 0);
    append(&mut buffer, "2");
    assert_eq!(buffer.undo_sequence(), sequence);
    assert!(!buffer.matches_saved_state(0));
    buffer.undo().unwrap();
    assert_eq!(buffer.text(), "AB");
    assert!(buffer.matches_saved_state(0));
    buffer.redo().unwrap();
    assert_eq!(buffer.text(), "AB12");
    assert!(!buffer.matches_saved_state(0));
}

#[test]
fn a_delayed_save_keeps_a_later_manual_clear_on_its_own_header() {
    let mut buffer = Buffer::new("AB".into());
    let epoch = buffer.manual_modified_epoch();
    append(&mut buffer, "1");
    buffer.set_modified(false, 0);
    buffer.close_undo_group();
    append(&mut buffer, "2");
    assert!(buffer.record_undo_save_after(0, 0, epoch));
    assert!(!buffer.matches_saved_state(0));
    buffer.undo().unwrap();
    assert_eq!(buffer.text(), "AB1");
    assert!(buffer.matches_saved_state(0));
    buffer.undo().unwrap();
    assert!(buffer.matches_saved_state(0));
    buffer.redo().unwrap();
    buffer.redo().unwrap();
    assert!(!buffer.matches_saved_state(0));
    assert_eq!(buffer.latest_undo_save_number(), 1);
}

#[test]
fn a_delayed_save_preserves_a_repeated_force_after_its_request() {
    let mut buffer = Buffer::new("AB".into());
    buffer.set_modified(true, 0);
    let epoch = buffer.manual_modified_epoch();
    buffer.set_modified(true, 0);
    assert!(buffer.record_undo_save_after(0, 0, epoch));
    assert!(!buffer.matches_saved_state(0));
    assert_eq!(buffer.latest_undo_save_number(), 1);
}

#[test]
fn a_delayed_save_uses_the_snapshot_state_when_the_same_group_has_grown() {
    let mut buffer = Buffer::new("AB".into());
    append(&mut buffer, "1");
    let sequence = buffer.undo_sequence();
    let saved = buffer.state_version();
    let epoch = buffer.manual_modified_epoch();
    append(&mut buffer, "2");
    buffer.set_modified(false, 0);
    assert!(buffer.record_undo_save_after(sequence, saved, epoch));
    assert!(buffer.matches_saved_state(saved));
    assert_ne!(buffer.state_version(), saved);
    append(&mut buffer, "3");
    assert!(!buffer.matches_saved_state(saved));
}

#[test]
fn a_synchronous_save_replaces_a_manual_clear_that_preceded_the_request() {
    let mut buffer = Buffer::new("AB".into());
    append(&mut buffer, "1");
    buffer.set_modified(false, 0);
    let saved = buffer.state_version();
    let epoch = buffer.manual_modified_epoch();
    assert!(buffer.record_undo_save_after(buffer.undo_sequence(), saved, epoch));
    assert!(buffer.matches_saved_state(saved));
    buffer.undo().unwrap();
    assert!(!buffer.matches_saved_state(saved));
}

#[test]
fn recovery_flags_can_be_confirmed_without_recording_a_write_in_undo_history() {
    let mut buffer = Buffer::new("AB".into());
    buffer.set_modified(true, 0);
    let epoch = buffer.manual_modified_epoch();
    append(&mut buffer, "1");
    assert!(buffer.mark_saved_state_after(0, 0, epoch));
    assert!(!buffer.matches_saved_state(0));
    buffer.undo().unwrap();
    assert!(buffer.matches_saved_state(0));
    assert_eq!(buffer.undo_save_number(), 0);
    assert_eq!(buffer.latest_undo_save_number(), 0);
}

#[test]
fn an_invalid_save_header_does_not_change_manual_flags_or_save_counters() {
    let mut buffer = Buffer::new("AB".into());
    buffer.set_modified(true, 0);
    let epoch = buffer.manual_modified_epoch();
    assert!(!buffer.record_undo_save_after(99, 0, epoch));
    assert!(!buffer.matches_saved_state(0));
    assert_eq!(buffer.manual_modified_epoch(), epoch);
    assert_eq!(buffer.latest_undo_save_number(), 0);
}
