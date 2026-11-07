use rv_core::{Buffer, ByteText, Edit, MarkPolicy, Pos, Transaction};
fn edit(buffer: &mut Buffer, range: std::ops::Range<usize>, bytes: &[u8]) {
    buffer.apply(Transaction {
        undo_save: rv_core::UndoSave::Save,
        edits: vec![Edit {
            range,
            text: ByteText::from_bytes(bytes),
        }],
        mark_policy: MarkPolicy::Text,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
}
#[test]
fn raw_bytes_and_literal_unicode_have_distinct_payloads() {
    let raw = ByteText::from_bytes(b"\x80kb");
    let unicode = ByteText::from_bytes("\u{80}kb".as_bytes());
    assert_eq!(raw.as_str(), unicode.as_str());
    assert_ne!(raw, unicode);
    assert_eq!(raw.to_bytes(), b"\x80kb");
    assert_eq!(unicode.to_bytes(), "\u{80}kb".as_bytes());
}
#[test]
fn an_edit_and_its_inverse_preserve_raw_byte_origins() {
    let mut b = Buffer::new("abc".into());
    edit(&mut b, 0..0, b"Yix\x80kbY\x1b");
    assert_eq!(b.snapshot().byte_text().to_bytes(), b"Yix\x80kbY\x1babc");
    assert_eq!(b.native_byte_column(Pos { line: 0, byte: 8 }), Some(7));
    b.close_undo_group();
    b.undo().unwrap();
    assert_eq!(b.snapshot().byte_text().to_bytes(), b"abc");
    b.redo().unwrap();
    assert_eq!(b.snapshot().byte_text().to_bytes(), b"Yix\x80kbY\x1babc");
}
#[test]
fn extracting_and_reinserting_text_preserves_its_origins() {
    let mut b = Buffer::new("x".into());
    edit(&mut b, 1..1, b"\x80kb");
    let copied = b.byte_text(1..5);
    b.apply(Transaction {
        undo_save: rv_core::UndoSave::Save,
        edits: vec![Edit {
            range: 5..5,
            text: copied,
        }],
        mark_policy: MarkPolicy::Text,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    assert_eq!(b.snapshot().byte_text().to_bytes(), b"x\x80kb\x80kb");
}
#[test]
fn text_identical_replacement_restores_raw_metadata_on_undo() {
    let mut b = Buffer::new("x".into());
    edit(&mut b, 1..1, b"\x80");
    b.close_undo_group();
    edit(&mut b, 1..3, "\u{80}".as_bytes());
    assert_eq!(b.snapshot().byte_text().to_bytes(), "x\u{80}".as_bytes());
    b.undo().unwrap();
    assert_eq!(b.snapshot().byte_text().to_bytes(), b"x\x80");
}
#[test]
fn invalid_transactions_leave_text_and_raw_origins_untouched() {
    let mut b = Buffer::new("x".into());
    edit(&mut b, 1..1, b"\x80");
    let before = b.snapshot();
    let failed =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| edit(&mut b, 1..2, b"bad")));
    assert!(failed.is_err());
    assert_eq!(b.snapshot(), before);
}

#[test]
fn deleting_a_line_preserves_snapshots_and_restores_both_raw_bytes() {
    let mut b = Buffer::new(String::new());
    edit(&mut b, 0..0, b"ab\x80cd\nef\xffgh");
    b.close_undo_group();
    let saved = b.snapshot();
    let second = b.pos_to_byte(Pos { line: 1, byte: 0 }).unwrap();
    edit(&mut b, 0..second, b"");
    assert_eq!(b.snapshot().byte_text().to_bytes(), b"ef\xffgh");
    assert_eq!(saved.byte_text().to_bytes(), b"ab\x80cd\nef\xffgh");
    b.undo().unwrap();
    assert_eq!(b.snapshot().byte_text().to_bytes(), b"ab\x80cd\nef\xffgh");
    b.redo().unwrap();
    assert_eq!(b.snapshot().byte_text().to_bytes(), b"ef\xffgh");
}

#[test]
fn mark_observation_allows_a_column_inside_an_edited_utf8_character() {
    let mut b = Buffer::new("abcdef".into());
    b.set_mark('m', Pos { line: 0, byte: 2 });
    edit(&mut b, 1..1, "日".as_bytes());
    let mark = b.mark('m').unwrap();
    assert!(b.pos_to_byte(mark).is_none());
    assert_eq!(b.native_byte_column(mark), Some(2));
}
#[test]
fn raw_edits_keep_the_numeric_vim_mark_column_through_history() {
    let mut b = Buffer::new("abcdef".into());
    b.set_mark('m', Pos { line: 0, byte: 4 });
    edit(&mut b, 1..1, b"\x80");
    assert_eq!(b.native_byte_column(b.mark('m').unwrap()), Some(4));
    b.close_undo_group();
    b.undo().unwrap();
    assert_eq!(b.native_byte_column(b.mark('m').unwrap()), Some(4));
    b.redo().unwrap();
    assert_eq!(b.native_byte_column(b.mark('m').unwrap()), Some(4));
}
#[test]
fn a_mark_created_after_a_raw_edit_keeps_its_native_column_on_undo() {
    let mut b = Buffer::new("abcdef".into());
    edit(&mut b, 1..1, b"\x80");
    b.set_mark('m', Pos { line: 0, byte: 5 });
    assert_eq!(b.native_byte_column(b.mark('m').unwrap()), Some(4));
    b.close_undo_group();
    b.undo().unwrap();
    assert_eq!(b.native_byte_column(b.mark('m').unwrap()), Some(4));
    b.redo().unwrap();
    assert_eq!(b.native_byte_column(b.mark('m').unwrap()), Some(4));
}

#[test]
fn initial_buffer_keeps_raw_bytes_without_creating_an_undo_entry() {
    let text = ByteText::from_bytes(b"A\xc1\x80\n\x80Z");
    let mut buffer = Buffer::with_empty_buffer(text.clone(), false);
    assert_eq!(buffer.snapshot().byte_text(), text);
    assert_eq!(buffer.line_content(0).unwrap().raw_byte_at(1), Some(0xc1));
    assert_eq!(buffer.native_byte_column(Pos { line: 0, byte: 5 }), Some(3));
    assert_eq!(buffer.state_version(), 0);
    assert!(buffer.undo().is_none());
    edit(&mut buffer, 0..1, b"B");
    assert_eq!(
        buffer.snapshot().byte_text().to_bytes(),
        b"B\xc1\x80\n\x80Z"
    );
    buffer.undo().unwrap();
    assert_eq!(buffer.snapshot().byte_text(), text);
}
