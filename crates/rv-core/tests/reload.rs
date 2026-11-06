use rv_core::{Buffer, ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};

fn replace(buffer: &mut Buffer, text: ByteText, policy: MarkPolicy) {
    buffer.apply(Transaction {
        edits: vec![Edit {
            range: 0..buffer.len_bytes(),
            text,
        }],
        mark_policy: policy,
        undo_save: UndoSave::Save,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
}

#[test]
fn reload_preserves_named_visual_change_and_window_mark_coordinates() {
    let mut buffer = Buffer::new("abc\nsecond\nlast".into());
    buffer.set_mark('a', Pos { line: 1, byte: 2 });
    buffer.set_change_mark(Pos { line: 2, byte: 3 });
    buffer.set_visual_marks(Pos::default(), Pos { line: 1, byte: 0 }, false);
    let mut context = [Some(Pos { line: 2, byte: 2 }), Some(Pos::default())];
    buffer.with_context_marks(&mut context, |buffer| {
        replace(buffer, "new\nx".into(), MarkPolicy::Reload { empty: false })
    });
    assert_eq!(buffer.text(), "new\nx");
    assert_eq!(buffer.mark('a'), Some(Pos { line: 1, byte: 2 }));
    assert_eq!(buffer.mark('.'), Some(Pos { line: 2, byte: 3 }));
    assert_eq!(buffer.mark('<'), Some(Pos::default()));
    assert_eq!(buffer.mark('>'), Some(Pos { line: 1, byte: 0 }));
    assert_eq!(
        context,
        [Some(Pos { line: 2, byte: 2 }), Some(Pos::default())]
    );
    buffer.undo().unwrap();
    assert_eq!(buffer.text(), "abc\nsecond\nlast");
    buffer.redo().unwrap();
    assert_eq!(buffer.text(), "new\nx");
}

#[test]
fn reload_converts_preserved_native_columns_and_undo_keeps_raw_byte_provenance() {
    let mut buffer = Buffer::new(String::new());
    replace(
        &mut buffer,
        ByteText::from_bytes(b"\x80kbabc\nlast"),
        MarkPolicy::Text,
    );
    buffer.set_mark('a', Pos { line: 0, byte: 4 });
    assert_eq!(
        buffer.native_byte_column(buffer.mark('a').unwrap()),
        Some(3)
    );
    buffer.close_undo_group();
    replace(
        &mut buffer,
        "日x\nlast".into(),
        MarkPolicy::Reload { empty: false },
    );
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 3 }));
    assert_eq!(
        buffer.native_byte_column(buffer.mark('a').unwrap()),
        Some(3)
    );
    buffer.undo().unwrap();
    assert_eq!(buffer.line_content(0).unwrap().raw_byte_at(0), Some(0x80));
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 4 }));
}

#[test]
fn reload_and_history_distinguish_an_empty_file_from_one_empty_line() {
    for before_empty in [false, true] {
        for after_empty in [false, true] {
            let mut buffer = Buffer::with_empty_buffer(String::new(), before_empty);
            replace(
                &mut buffer,
                "".into(),
                MarkPolicy::Reload { empty: after_empty },
            );
            assert_eq!(buffer.is_empty_buffer(), after_empty);
            buffer.undo().unwrap();
            assert_eq!(buffer.is_empty_buffer(), before_empty);
            buffer.redo().unwrap();
            assert_eq!(buffer.is_empty_buffer(), after_empty);
        }
    }
}

#[test]
fn even_an_unchanged_reload_is_an_independent_undo_entry() {
    let mut buffer = Buffer::new("abc".into());
    replace(&mut buffer, "Xabc".into(), MarkPolicy::Text);
    buffer.close_undo_group();
    replace(
        &mut buffer,
        "Xabc".into(),
        MarkPolicy::Reload { empty: false },
    );
    assert_eq!(buffer.undo_sequence(), 2);
    buffer.undo().unwrap();
    assert_eq!(buffer.text(), "Xabc");
    buffer.undo().unwrap();
    assert_eq!(buffer.text(), "abc");
}

#[test]
fn reload_requires_one_full_replacement_and_rejects_partial_edits_atomically() {
    let mut buffer = Buffer::new("abc".into());
    buffer.set_mark('a', Pos { line: 0, byte: 1 });
    let version = buffer.version();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        buffer.apply(Transaction {
            edits: vec![Edit {
                range: 0..1,
                text: "X".into(),
            }],
            mark_policy: MarkPolicy::Reload { empty: false },
            undo_save: UndoSave::Save,
            cursor_before: Pos::default(),
            cursor_after: Pos::default(),
        });
    }));
    assert!(result.is_err());
    assert_eq!(buffer.text(), "abc");
    assert_eq!(buffer.version(), version);
    assert_eq!(buffer.mark('a'), Some(Pos { line: 0, byte: 1 }));
    assert_eq!(buffer.undo_sequence(), 0);
}

#[test]
fn an_empty_file_flag_cannot_hide_nonempty_reloaded_text() {
    let mut buffer = Buffer::new("abc".into());
    let version = buffer.version();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        replace(&mut buffer, "X".into(), MarkPolicy::Reload { empty: true });
    }));
    assert!(result.is_err());
    assert_eq!(buffer.text(), "abc");
    assert_eq!(buffer.version(), version);
    assert_eq!(buffer.undo_sequence(), 0);
}

#[test]
fn reloading_an_unloaded_buffer_discards_history_but_keeps_change_numbers() {
    let mut buffer = Buffer::new("abc".into());
    replace(&mut buffer, "Xabc".into(), MarkPolicy::Text);
    buffer.close_undo_group();
    replace(&mut buffer, "YXabc".into(), MarkPolicy::Text);
    buffer.undo().unwrap();
    buffer.apply(Transaction {
        edits: vec![Edit {
            range: 0..buffer.len_bytes(),
            text: "abc".into(),
        }],
        mark_policy: MarkPolicy::Reload { empty: false },
        undo_save: UndoSave::Reset,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    assert_eq!(buffer.undo_sequence(), 1);
    assert_eq!(buffer.earliest_undo_sequence(), 1);
    assert_eq!(buffer.latest_undo_sequence(), 2);
    assert_eq!(buffer.state_version(), buffer.version());
    assert!(buffer.undo().is_none());
    assert!(buffer.redo().is_none());
    assert!(buffer.move_to_undo_sequence(2).is_none());
    assert!(buffer.step_to_undo_sequence(0).is_none());
    assert!(buffer.move_to_undo_sequence(1).unwrap().is_empty());
    let saved = buffer.state_version();
    replace(&mut buffer, "Zabc".into(), MarkPolicy::Text);
    assert_eq!(buffer.undo_sequence(), 3);
    assert_eq!(buffer.earliest_undo_sequence(), 0);
    assert_eq!(buffer.undo_sequence_target(false, 1), 0);
    buffer.move_to_undo_sequence(0).unwrap();
    assert_eq!(buffer.undo_sequence_target(true, 1), 3);
    assert_eq!(buffer.text(), "abc");
    assert_eq!(buffer.state_version(), saved);
    buffer.move_to_undo_sequence(3).unwrap();
    assert_eq!(buffer.text(), "Zabc");
}
