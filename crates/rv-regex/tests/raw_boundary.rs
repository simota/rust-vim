use rv_core::{Buffer, ByteText};
use rv_regex::{CompileOptions, Regex};
#[test]
fn an_invalid_base_uses_the_native_backward_byte_class() {
    for byte in [0xb5, 0xc0, 0xc1, 0xf0, 0xfd] {
        let snapshot =
            Buffer::with_empty_buffer(ByteText::from_bytes(&[b'A', byte, 0xcc, 0x81, b'B']), false)
                .snapshot();
        let found = Regex::compile(r"\<", CompileOptions::default())
            .unwrap()
            .find(&snapshot, 1, None)
            .unwrap()
            .unwrap();
        assert_eq!(found.range, 5..5, "{byte:x}");
    }
}

#[test]
fn a_consuming_word_pattern_can_start_on_a_mark_after_an_invalid_byte() {
    let snapshot =
        Buffer::with_empty_buffer(ByteText::from_bytes(&[b'A', 0x80, 0xcc, 0x81, b'B']), false)
            .snapshot();
    let found = Regex::compile(r"\<.\+", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 1, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 3..6);
}

#[test]
fn overlong_lf_keeps_its_value_for_the_keyword_table() {
    let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(b"A\xc0\x8aB"), false).snapshot();
    let options = CompileOptions {
        keyword: "1-255".parse().unwrap(),
        ..Default::default()
    };
    assert!(
        Regex::compile(r"\<", options.clone())
            .unwrap()
            .find(&snapshot, 1, None)
            .unwrap()
            .is_none()
    );
    let found = Regex::compile(r"\>", options)
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 6..6);
}
