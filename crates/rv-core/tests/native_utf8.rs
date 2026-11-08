use rv_core::{Buffer, ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};

#[test]
fn complete_native_utf8_units_keep_one_boundary_and_original_bytes() {
    for bytes in [
        b"\xc0\x80".as_slice(),
        b"\xe0\x80\x80",
        b"\xe0\x81\x81",
        b"\xed\xa0\x80",
        b"\xf0\x80\x80\x80",
        b"\xf4\x90\x80\x80",
        b"\xf8\x88\x80\x80\x80",
        b"\xfc\x84\x80\x80\x80\x80",
    ] {
        let mut source = vec![b'A'];
        source.extend_from_slice(bytes);
        source.push(b'B');
        let buffer = Buffer::with_empty_buffer(ByteText::from_bytes(&source), false);
        let line = buffer.line_content(0).unwrap();
        let end = 1 + bytes.len() * 2;
        assert_eq!(line.next_boundary(1), Some(end), "{bytes:?}");
        assert_eq!(line.previous_boundary(end), Some(1));
        for interior in (3..end).step_by(2) {
            assert!(!line.is_grapheme_boundary(interior));
            assert_eq!(line.floor_boundary(interior), 1);
            assert_eq!(line.previous_boundary(interior), Some(1));
        }
        assert_eq!(
            line.graphemes().map(|(at, _)| at).collect::<Vec<_>>(),
            [0, 1, end]
        );
        assert_eq!(
            line.char_indices().map(|(at, _)| at).collect::<Vec<_>>(),
            [0, 1, end]
        );
        assert_eq!(
            buffer.native_byte_column(Pos { line: 0, byte: end }),
            Some(1 + bytes.len())
        );
        assert_eq!(buffer.snapshot().byte_text().to_bytes(), source);
    }
}

#[test]
fn mixed_unit_lengths_map_both_directions_and_attach_composing_marks() {
    let mut source = ByteText::from_bytes(b"A\xe0\x81\x81\xf8\x88\x80\x80\x80");
    source.push_text(&"\u{301}B".into());
    let buffer = Buffer::with_empty_buffer(source, false);
    let line = buffer.line_content(0).unwrap();
    assert_eq!(
        line.graphemes().map(|(at, _)| at).collect::<Vec<_>>(),
        [0, 1, 7, 19]
    );
    assert_eq!(line.next_boundary(7), Some(19));
    assert_eq!(line.previous_boundary(19), Some(7));
    assert_eq!(line.floor_boundary(17), 7);
}

#[test]
fn raw_encoded_composing_mark_attaches_to_the_previous_scalar() {
    let buffer = Buffer::with_empty_buffer(ByteText::from_bytes(b"A\xe0\x8c\x81B"), false);
    let line = buffer.line_content(0).unwrap();
    assert_eq!(line.next_boundary(0), Some(7));
    assert_eq!(
        line.graphemes().map(|(at, _)| at).collect::<Vec<_>>(),
        [0, 7]
    );
}

#[test]
fn deleting_a_native_unit_and_undo_preserve_its_full_payload() {
    let source = b"A\xed\xa0\x80B";
    let mut buffer = Buffer::with_empty_buffer(ByteText::from_bytes(source), false);
    let end = buffer.line_content(0).unwrap().next_boundary(1).unwrap();
    buffer.apply(Transaction {
        edits: vec![Edit {
            range: 1..end,
            text: "".into(),
        }],
        mark_policy: MarkPolicy::Text,
        undo_save: UndoSave::Save,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    assert_eq!(buffer.snapshot().byte_text().to_bytes(), b"AB");
    buffer.undo().unwrap();
    assert_eq!(buffer.snapshot().byte_text().to_bytes(), source);
    assert_eq!(buffer.line_content(0).unwrap().next_boundary(1), Some(7));
    buffer.redo().unwrap();
    assert_eq!(buffer.snapshot().byte_text().to_bytes(), b"AB");
}

#[test]
fn literal_c1_controls_also_attach_native_composing_marks() {
    for c in '\u{80}'..='\u{9f}' {
        let buffer = Buffer::new(format!("A{c}\u{301}B"));
        let line = buffer.line_content(0).unwrap();
        assert_eq!(line.next_boundary(1), Some(5), "{c:?}");
        assert_eq!(line.previous_boundary(5), Some(1));
    }
}

#[test]
fn literal_control_boundaries_survive_snapshot_selection_edits_and_history() {
    let mut buffer = Buffer::new("first\nA\u{80}\u{301}B\nlast".into());
    let snapshot = buffer.snapshot().select_lines(1..2).unwrap();
    let copied = Buffer::from_snapshot(snapshot);
    assert_eq!(copied.line_content(0).unwrap().next_boundary(1), Some(5));
    buffer.apply(Transaction {
        edits: vec![Edit {
            range: 0..0,
            text: "prefix".into(),
        }],
        mark_policy: MarkPolicy::Text,
        undo_save: UndoSave::Save,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    assert_eq!(buffer.line_content(1).unwrap().next_boundary(1), Some(5));
    buffer.apply(Transaction {
        edits: vec![Edit {
            range: 13..15,
            text: "X".into(),
        }],
        mark_policy: MarkPolicy::Text,
        undo_save: UndoSave::Save,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    assert_eq!(buffer.line_content(1).unwrap().next_boundary(1), Some(4));
    buffer.undo().unwrap();
    assert_eq!(buffer.line_content(1).unwrap().next_boundary(1), Some(5));
    buffer.redo().unwrap();
    assert_eq!(buffer.line_content(1).unwrap().next_boundary(1), Some(4));
}
