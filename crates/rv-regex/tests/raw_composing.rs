use rv_core::{Buffer, ByteText};
use rv_regex::{CompileOptions, Regex};

#[test]
fn an_invalid_raw_byte_does_not_become_a_composing_base() {
    for byte in [0x80, 0xe0, 0xff] {
        let bytes = [b'A', byte, 0xcc, 0x81, b'B'];
        let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(&bytes), false).snapshot();
        let found = Regex::compile(".", CompileOptions::default())
            .unwrap()
            .find(&snapshot, 1, None)
            .unwrap()
            .unwrap();
        assert_eq!(found.range, 3..5, "{byte:x}");
        assert_eq!(found.capture(&snapshot, 0).unwrap().to_bytes(), b"\xcc\x81");
    }
}
