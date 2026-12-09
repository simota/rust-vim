use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction};

fn edit(buffer: &mut Buffer, range: std::ops::Range<usize>, text: &str) {
    buffer.apply(Transaction {
        undo_save: rv_core::UndoSave::Save,
        edits: vec![Edit {
            range,
            text: text.into(),
        }],
        mark_policy: MarkPolicy::Text,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
}

#[test]
fn grouped_changes_return_notices_and_keep_versions_monotonic() {
    let mut buffer = Buffer::new("日abc".into());
    assert!(buffer.undo().is_none());
    edit(&mut buffer, 3..4, "本");
    edit(&mut buffer, 6..6, "!\n");
    assert_eq!(buffer.undo_sequence(), 1);
    assert_eq!(buffer.state_version(), 2);
    let final_text = buffer.text();
    let before = buffer.snapshot();
    let undo = buffer.undo().unwrap().notice();
    assert_eq!(buffer.text(), "日abc");
    assert_eq!((undo.version_before, undo.version_after), (2, 3));
    assert!(buffer.changed_from(&before).is_some());
    assert_eq!(buffer.state_version(), 0);
    assert!(buffer.undo().is_none());
    assert!(buffer.redo().is_some());
    assert_eq!(buffer.text(), final_text);
    assert_eq!(buffer.state_version(), 2);
    assert_eq!(buffer.version(), 4);
    assert!(buffer.redo().is_none());
}

#[test]
fn branches_remain_reachable_and_redo_follows_the_selected_path() {
    let mut buffer = Buffer::new("abc".into());
    edit(&mut buffer, 0..1, "");
    buffer.close_undo_group();
    edit(&mut buffer, 0..1, "");
    buffer.undo();
    edit(&mut buffer, 0..0, "X");
    assert_eq!(buffer.undo_sequence(), 3);
    assert_eq!(buffer.text(), "Xbc");
    let changes = buffer.move_to_undo_sequence(2).unwrap();
    assert_eq!(
        changes
            .iter()
            .map(|change| change.backwards)
            .collect::<Vec<_>>(),
        [true, false]
    );
    assert_eq!(buffer.text(), "c");
    buffer.undo();
    buffer.redo();
    assert_eq!(buffer.text(), "c");
    buffer.move_to_undo_sequence(3).unwrap();
    assert_eq!(buffer.text(), "Xbc");
    buffer.move_to_undo_sequence(0).unwrap();
    buffer.redo();
    buffer.redo();
    assert_eq!(buffer.text(), "Xbc");
    let before = buffer.snapshot();
    assert!(buffer.move_to_undo_sequence(4).is_none());
    assert!(before.shares_text(&buffer.snapshot()));
}

#[test]
fn failed_transaction_preserves_history_and_open_group() {
    let mut buffer = Buffer::new("日abc".into());
    edit(&mut buffer, 3..4, "X");
    buffer.close_undo_group();
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        edit(&mut buffer, 1..2, "bad");
    }));
    assert!(failed.is_err());
    assert_eq!(buffer.undo_sequence(), 1);
    assert_eq!(buffer.state_version(), 1);
    edit(&mut buffer, 3..4, "Y");
    assert_eq!(buffer.undo_sequence(), 2);
    buffer.undo();
    assert_eq!(buffer.text(), "日Xbc");
    buffer.undo();
    assert_eq!(buffer.text(), "日abc");
}

#[test]
fn line_deletion_restores_marks_and_redo_invalidates_them_again() {
    let mut buffer = Buffer::new("abc\ndef".into());
    buffer.set_mark('a', Pos { line: 0, byte: 1 });
    buffer.set_mark('b', Pos { line: 1, byte: 2 });
    buffer.apply(Transaction {
        undo_save: rv_core::UndoSave::Save,
        edits: vec![Edit {
            range: 0..4,
            text: "".into(),
        }],
        mark_policy: MarkPolicy::Linewise {
            at: 0,
            deleted: 1,
            inserted: 0,
        },
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    assert!(buffer.mark('a').is_none());
    buffer.undo();
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 1 }));
    assert_eq!(buffer.mark('b'), Some(Pos { line: 1, byte: 2 }));
    buffer.redo();
    assert!(buffer.mark('a').is_none());
    assert_eq!(buffer.mark('b'), Some(Pos { line: 0, byte: 2 }));
}

#[test]
fn empty_transactions_and_unchanged_replacements_are_undoable() {
    let mut buffer = Buffer::new("abc".into());
    edit(&mut buffer, 0..1, "a");
    buffer.close_undo_group();
    buffer.apply(Transaction {
        undo_save: rv_core::UndoSave::Save,
        edits: vec![],
        mark_policy: MarkPolicy::Text,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    assert_eq!(buffer.undo_sequence(), 2);
    buffer.undo();
    buffer.undo();
    assert_eq!(buffer.undo_sequence(), 0);
    assert_eq!(buffer.text(), "abc");
}

proptest::proptest! {
    #[test]
    fn undo_redo_matches_independent_string_states(steps in proptest::collection::vec((0usize..100,0usize..100,".{0,8}",proptest::bool::ANY),0..80)) {
        let initial="日本語\nabc";
        let mut model=initial.to_owned();
        let mut buffer=Buffer::new(model.clone());
        let mut states=vec![model.clone()];
        let mut grouped=false;
        for (a,b,text,close) in steps {
            let boundaries:Vec<_>=model.char_indices().map(|(i,_)|i).chain(std::iter::once(model.len())).collect();
            let a=boundaries[a%boundaries.len()];
            let b=boundaries[b%boundaries.len()];
            let range=a.min(b)..a.max(b);
            edit(&mut buffer,range.clone(),&text);
            model.replace_range(range,&text);
            if grouped { *states.last_mut().unwrap()=model.clone(); } else { states.push(model.clone()); }
            grouped=true;
            if close {buffer.close_undo_group();grouped=false;}
        }
        for expected in states[..states.len()-1].iter().rev() {
            proptest::prop_assert!(buffer.undo().is_some());
            proptest::prop_assert_eq!(buffer.text(),expected.as_str());
        }
        proptest::prop_assert!(buffer.undo().is_none());
        proptest::prop_assert_eq!(buffer.text(),initial);
        for expected in &states[1..] {
            proptest::prop_assert!(buffer.redo().is_some());
            proptest::prop_assert_eq!(buffer.text(),expected.as_str());
        }
        proptest::prop_assert!(buffer.redo().is_none());
        proptest::prop_assert_eq!(buffer.text(),model);
    }
}

#[test]
fn mark_positions_are_exchanged_and_equal_line_counts_keep_new_marks() {
    let mut buffer = Buffer::new("abc\ndef".into());
    buffer.set_mark('a', Pos { line: 0, byte: 1 });
    edit(&mut buffer, 0..1, "");
    buffer.set_mark('a', Pos { line: 0, byte: 0 });
    buffer.set_mark('b', Pos { line: 0, byte: 1 });
    buffer.set_mark('c', Pos { line: 1, byte: 2 });
    buffer.undo();
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 1 }));
    assert_eq!(buffer.mark('b'), Some(Pos { line: 0, byte: 1 }));
    assert_eq!(buffer.mark('c'), Some(Pos { line: 1, byte: 2 }));
    buffer.redo();
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 0 }));
    assert_eq!(buffer.mark('b'), Some(Pos { line: 0, byte: 1 }));
}

#[test]
fn an_invalid_sequence_does_not_split_an_open_group_and_notices_are_reversible() {
    let mut buffer = Buffer::new("abc".into());
    edit(&mut buffer, 0..1, "X");
    assert!(buffer.move_to_undo_sequence(99).is_none());
    edit(&mut buffer, 1..2, "YZ");
    assert_eq!(buffer.undo_sequence(), 1);
    let original = buffer.text();
    let notice = buffer.undo().unwrap().notice();
    let mut model = original;
    for edit in &notice.edits {
        model.replace_range(edit.range.clone(), edit.text.as_str());
    }
    assert_eq!(model, buffer.text());
    for edit in &notice.inverse {
        model.replace_range(edit.range.clone(), edit.text.as_str());
    }
    assert_eq!(model, "XYZc");
}

proptest::proptest! {
    #[test]
    fn every_generated_branch_remains_reachable(steps in proptest::collection::vec((0usize..100,".{0,8}"),1..60)) {
        let mut buffer=Buffer::new("日\nabc".into());
        let mut states=vec![buffer.text()];
        for (target,text) in steps {
            let target=target%states.len();
            buffer.move_to_undo_sequence(target).unwrap();
            proptest::prop_assert_eq!(buffer.text(),states[target].as_str());
            edit(&mut buffer,0..0,&text);
            buffer.close_undo_group();
            states.push(format!("{text}{}",states[target]));
            proptest::prop_assert_eq!(buffer.undo_sequence(),states.len()-1);
        }
        for (target,expected) in states.iter().enumerate().rev().chain(states.iter().enumerate()) {
            buffer.move_to_undo_sequence(target).unwrap();
            proptest::prop_assert_eq!(buffer.text(),expected.as_str());
        }
    }
}

#[test]
fn redo_deleting_the_entire_buffer_keeps_marks_restored_by_undo() {
    let mut buffer = Buffer::new("abc".into());
    buffer.set_mark('a', Pos { line: 0, byte: 2 });
    buffer.apply(Transaction {
        undo_save: rv_core::UndoSave::Save,
        edits: vec![Edit {
            range: 0..3,
            text: "".into(),
        }],
        mark_policy: MarkPolicy::Linewise {
            at: 0,
            deleted: 1,
            inserted: 0,
        },
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    assert_eq!(buffer.mark('a'), None);
    buffer.undo();
    buffer.redo();
    assert_eq!(buffer.text(), "");
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 2 }));
}

#[test]
fn stepping_toward_a_sequence_visits_each_parent_before_the_other_branch() {
    let mut b = Buffer::new("a".into());
    edit(&mut b, 1..1, "b");
    b.close_undo_group();
    edit(&mut b, 2..2, "c");
    b.undo();
    edit(&mut b, 2..2, "X");
    assert_eq!(b.text(), "abX");
    assert!(b.step_to_undo_sequence(2).unwrap().backwards);
    assert_eq!(b.text(), "ab");
    assert!(!b.step_to_undo_sequence(2).unwrap().backwards);
    assert_eq!(b.text(), "abc");
    let version = b.version();
    assert!(b.step_to_undo_sequence(2).is_none());
    assert!(b.step_to_undo_sequence(99).is_none());
    assert_eq!(b.version(), version);
}
