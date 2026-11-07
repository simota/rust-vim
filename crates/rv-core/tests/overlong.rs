use rv_core::{Buffer, ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};

#[test]
fn overlong_ascii_has_one_grapheme_and_preserves_native_byte_columns() {
    // Vim 8.2.3995: /tmp/rust-vim-overlong-semantics.json (all 128 pairs).
    for first in [0xc0, 0xc1] {
        for second in 0x80..=0xbf {
            let bytes = [b'A', first, second, b'B'];
            let buffer = Buffer::with_empty_buffer(ByteText::from_bytes(&bytes), false);
            let line = buffer.line_content(0).unwrap();
            assert_eq!(line.next_boundary(1), Some(5), "{bytes:?}");
            assert_eq!(line.previous_boundary(5), Some(1), "{bytes:?}");
            assert!(!line.is_grapheme_boundary(3), "{bytes:?}");
            assert_eq!(line.floor_boundary(3), 1, "{bytes:?}");
            assert_eq!(
                line.graphemes().map(|(at, _)| at).collect::<Vec<_>>(),
                [0, 1, 5]
            );
            assert_eq!(
                line.char_indices().map(|(at, _)| at).collect::<Vec<_>>(),
                [0, 1, 5]
            );
            assert_eq!(buffer.native_byte_column(Pos { line: 0, byte: 3 }), Some(2));
            assert_eq!(buffer.snapshot().byte_text().to_bytes(), bytes);
        }
    }
}

#[test]
fn literal_proxy_characters_remain_separate_from_overlong_bytes() {
    let buffer = Buffer::new("AÁ\u{80}B".into());
    let line = buffer.line_content(0).unwrap();
    assert_eq!(line.next_boundary(1), Some(3));
    assert!(line.is_grapheme_boundary(3));
}

#[test]
fn editing_and_history_invalidate_derived_overlong_boundaries() {
    let mut buffer = Buffer::with_empty_buffer(ByteText::from_bytes(b"A\xc1\x80B"), false);
    assert_eq!(buffer.line_content(0).unwrap().next_boundary(1), Some(5));
    buffer.apply(Transaction {
        edits: vec![Edit {
            range: 1..5,
            text: "Á\u{80}".into(),
        }],
        mark_policy: MarkPolicy::Text,
        undo_save: UndoSave::Save,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    assert_eq!(buffer.line_content(0).unwrap().next_boundary(1), Some(3));
    buffer.undo().unwrap();
    assert_eq!(buffer.line_content(0).unwrap().next_boundary(1), Some(5));
    buffer.redo().unwrap();
    assert_eq!(buffer.line_content(0).unwrap().next_boundary(1), Some(3));
}

#[test]
fn combining_marks_follow_every_overlong_ascii_including_controls() {
    // Vim 8.2.3995: /tmp/rust-vim-overlong-combining.json (128 pairs).
    for first in [0xc0, 0xc1] {
        for second in 0x80..=0xbf {
            let mut text = ByteText::from_bytes(&[b'A', first, second]);
            text.push_text(&"\u{301}B".into());
            let buffer = Buffer::with_empty_buffer(text, false);
            let line = buffer.line_content(0).unwrap();
            assert_eq!(line.next_boundary(1), Some(7), "{first:x} {second:x}");
            assert_eq!(line.previous_boundary(7), Some(1));
            assert_eq!(
                line.graphemes().map(|(at, _)| at).collect::<Vec<_>>(),
                [0, 1, 7]
            );
        }
    }
}

#[test]
fn buffer_text_decodes_values_without_replacing_original_byte_payloads() {
    // Native getline JSON uses NL for buffer NUL; observation restores it to NUL.
    for value in 0u8..=127 {
        let bytes = [
            b'A',
            0xc0 | (value >> 6),
            0x80 | (value & 63),
            b'B',
            b'\n',
            b'C',
        ];
        let text = ByteText::from_bytes(&bytes);
        let decoded = if value == 10 { '\0' } else { char::from(value) };
        assert_eq!(text.buffer_text(), format!("A{decoded}B\nC"));
        assert_eq!(text.to_bytes(), bytes);
    }
    let literal = ByteText::from("AÁ\u{80}B");
    assert_eq!(literal.buffer_text(), "AÁ\u{80}B");
    assert_eq!(literal.to_bytes(), "AÁ\u{80}B".as_bytes());
}
