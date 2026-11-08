use rv_core::{Buffer, ByteText};

#[test]
fn invalid_bytes_advance_without_absorbing_following_marks() {
    for value in 0x80..=0xff {
        let buffer = Buffer::with_empty_buffer(
            ByteText::from_bytes(&[b'A', value, 0xcc, 0x81, b'B']),
            false,
        );
        let line = buffer.line_content(0).unwrap();
        assert_eq!(line.native_next_byte(1), Some(3), "{value:02x}");
        assert_eq!(line.native_next_byte(3), Some(5), "{value:02x}");
        let leading = if matches!(value, 0xc0..=0xdf | 0xfe..=0xff) {
            1
        } else {
            3
        };
        let trailing = if matches!(value, 0xe0..=0xef | 0xfe..=0xff) {
            1
        } else {
            4
        };
        assert_eq!(line.native_head(3), Some(leading), "{value:02x}");
        assert_eq!(line.native_head(4), Some(trailing), "{value:02x}");
        assert_eq!(line.native_previous_byte(5), Some(trailing), "{value:02x}");
    }
}

#[test]
fn complete_characters_keep_marks_and_arabic_pairs() {
    for bytes in [
        b"A\xcc\x81B".as_slice(),
        b"\xc1\x81\xcc\x81B".as_slice(),
        "لأB".as_bytes(),
        "🍕\u{301}B".as_bytes(),
    ] {
        let buffer = Buffer::with_empty_buffer(ByteText::from_bytes(bytes), false);
        let line = buffer.line_content(0).unwrap();
        let end = line.len_bytes() - 1;
        assert_eq!(line.native_next_byte(0), Some(end));
        assert_eq!(line.native_previous_byte(end), Some(0));
        assert_eq!(line.native_head(end), Some(end));
        assert_eq!(line.native_next_byte(line.len_bytes()), None);
        assert_eq!(line.native_head(line.len_bytes() + 1), None);
    }
}
