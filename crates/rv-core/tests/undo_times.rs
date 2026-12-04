use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction, UndoSave};

fn delete_at(buffer: &mut Buffer, time: isize) {
    buffer.set_undo_time(time);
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

fn timed_buffer(times: &[isize]) -> Buffer {
    let mut buffer = Buffer::new("abcdef".into());
    for &time in times {
        buffer.close_undo_group();
        delete_at(&mut buffer, time);
    }
    buffer
}

#[test]
fn timed_headers_keep_creation_times_and_replay_updates_the_time_cursor() {
    let mut buffer = timed_buffer(&[1000, 1010, 1020]);
    assert_eq!(buffer.undo_time(), 1021);
    buffer.undo();
    assert_eq!(buffer.undo_time(), 1020);
    buffer.undo();
    assert_eq!(buffer.undo_time(), 1010);
    buffer.undo();
    assert_eq!(buffer.undo_time(), 1000);
    buffer.redo();
    assert_eq!(buffer.undo_time(), 1000);
}

#[test]
fn second_targets_match_the_independent_native_clock_contract() {
    let mut buffer = timed_buffer(&[1000, 1010, 1020]);
    for (step, target) in [
        (-1, 2),
        (-10, 1),
        (-11, 1),
        (-20, 0),
        (-21, 0),
        (0, 3),
        (1, 3),
        (-60, 0),
        (-3600, 0),
        (-86400, 0),
    ] {
        assert_eq!(buffer.undo_time_target(step), target, "{step}");
    }
    buffer.move_to_undo_sequence(0).unwrap();
    assert_eq!(buffer.undo_time_target(10), 2);
}

#[test]
fn equal_timestamps_choose_the_outer_sequence_in_each_direction() {
    let mut buffer = timed_buffer(&[1000, 1000, 1000]);
    assert_eq!(buffer.undo_time_target(-1), 0);
    assert_eq!(buffer.undo_time_target(0), 3);
    buffer.move_to_undo_sequence(0).unwrap();
    assert_eq!(buffer.undo_time_target(1), 3);
}

#[test]
fn later_edits_in_a_group_keep_its_initial_timestamp() {
    let mut buffer = timed_buffer(&[1000]);
    delete_at(&mut buffer, 1010);
    assert_eq!(buffer.undo_sequence(), 1);
    assert_eq!(buffer.undo_time(), 1001);
    buffer.undo();
    assert_eq!(buffer.text(), "abcdef");
    assert_eq!(buffer.undo_time(), 1000);
}

#[test]
fn empty_undo_headers_have_timestamps_without_changing_the_text() {
    let mut buffer = Buffer::new("abcdef".into());
    buffer.set_undo_time(1000);
    buffer.save_undo_header(Pos::default());
    assert_eq!(buffer.undo_time(), 1001);
    buffer.undo();
    assert_eq!(buffer.text(), "abcdef");
    assert_eq!(buffer.undo_time(), 1000);
}

#[test]
fn maximum_second_steps_keep_native_signed_long_wrap() {
    let mut buffer = timed_buffer(&[1000, 1010, 1020]);
    assert_eq!(buffer.undo_time_target(-isize::MAX), 0);
    assert_eq!(buffer.undo_time_target(isize::MAX), 3);
    buffer.move_to_undo_sequence(0).unwrap();
    assert_eq!(buffer.undo_time_target(isize::MAX), 1);
}

#[test]
fn moving_the_clock_back_preserves_native_closest_sentinels() {
    let mut buffer = timed_buffer(&[1000, 1010, 1020]);
    buffer.move_to_undo_sequence(0).unwrap();
    buffer.set_undo_time(1009);
    assert_eq!(buffer.undo_time_target(10), 1);

    let mut buffer = timed_buffer(&[1010]);
    buffer.move_to_undo_sequence(0).unwrap();
    buffer.set_undo_time(1009);
    assert_eq!(buffer.undo_time_target(1), 0);
}

#[test]
fn stopping_before_an_alternate_branch_keeps_its_redo_head_and_reported_sequence() {
    let mut buffer = timed_buffer(&[1000, 1010]);
    for (time, text) in [(1020, "Z"), (1030, "Y")] {
        buffer.undo();
        buffer.set_undo_time(time);
        buffer.apply(Transaction {
            undo_save: UndoSave::Save,
            edits: vec![Edit {
                range: 0..0,
                text: text.into(),
            }],
            mark_policy: MarkPolicy::Text,
            cursor_before: Pos::default(),
            cursor_after: Pos::default(),
        });
    }
    let target = buffer.undo_time_destination(-10);
    assert_eq!(target.sequence, 1);
    buffer.move_to_undo_sequence(target.sequence).unwrap();
    assert!(buffer.finish_undo_target(target));
    assert_eq!(buffer.text(), "bcdef");
    assert_eq!(buffer.applied_undo_sequence(), 1);
    assert_eq!(buffer.undo_sequence(), 2);
    buffer.redo().unwrap();
    assert_eq!(buffer.text(), "Zbcdef");
    assert_eq!(buffer.undo_sequence(), 3);
}
