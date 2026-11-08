use rv_core::{Buffer, ByteText};

#[test]
fn raw_invalid_bytes_have_separate_display_units_from_following_marks() {
    for value in 128..=255 {
        let buffer = Buffer::with_empty_buffer(
            ByteText::from_bytes(&[b'A', value, 0xcc, 0x81, b'B']),
            false,
        );
        let text = buffer.line_content(0).unwrap();
        assert_eq!(text.next_boundary(1), Some(3), "{value:02x}");
        assert_eq!(text.next_boundary(3), Some(5), "{value:02x}");
        assert_eq!(text.previous_boundary(5), Some(3), "{value:02x}");
    }
}

#[test]
fn a_native_partial_cursor_is_displayed_after_the_incomplete_unit() {
    for value in [0x80, 0xbf, 0xc0, 0xdf, 0xf5, 0xfd] {
        let buffer = Buffer::with_empty_buffer(
            ByteText::from_bytes(&[b'A', value, 0xcc, 0x81, b'B']),
            false,
        );
        let text = buffer.line_content(0).unwrap();
        assert_eq!(text.editing_floor_boundary(4), 4);
        assert_eq!(text.display_boundary(4), 5);
        assert_eq!(text.display_boundary(3), 3);
    }
    let buffer = Buffer::new("🍕\u{301}B".into());
    let text = buffer.line_content(0).unwrap();
    assert_eq!(text.display_boundary(1), 0);
}

#[test]
fn an_inner_mark_cursor_uses_the_native_head_before_display_mapping() {
    for (value, head, display) in [
        (0x80, 5, 7),
        (0xbf, 5, 7),
        (0xc0, 5, 7),
        (0xdf, 5, 7),
        (0xe0, 5, 7),
        (0xf5, 1, 1),
        (0xfd, 5, 7),
        (0xff, 1, 1),
    ] {
        let buffer = Buffer::with_empty_buffer(
            ByteText::from_bytes(&[b'A', value, 0xcc, 0x81, 0xcc, 0x81, b'B']),
            false,
        );
        let text = buffer.line_content(0).unwrap();
        assert_eq!(text.floor_boundary(5), 3);
        assert_eq!(text.editing_floor_boundary(5), head, "{value:02x}");
        assert_eq!(text.display_boundary(head), display, "{value:02x}");
    }
}
