use rv_core::{Buffer, ByteText};
use rv_regex::{CompileOptions, Regex};

#[test]
fn dot_uses_the_original_overlong_ascii_span_and_stops_at_native_nul() {
    for value in 0u8..=127 {
        let raw = [b'A', 0xc0 | (value >> 6), 0x80 | (value & 63), b'B'];
        let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(&raw), false).snapshot();
        let dot = Regex::compile(".", CompileOptions::default()).unwrap();
        assert_eq!(
            dot.find(&snapshot, 1, None).unwrap().map(|m| m.range),
            (value != 0).then_some(1..5),
            "value={value}"
        );
        let literal = Regex::compile("B", CompileOptions::default()).unwrap();
        assert_eq!(
            literal.find(&snapshot, 1, None).unwrap().unwrap().range,
            5..6
        );
    }
}

#[test]
fn canonical_literals_keep_native_ascii_start_byte_filtering() {
    let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(b"A\xc1\x80B"), false).snapshot();
    let regex = Regex::compile("@", CompileOptions::default()).unwrap();
    assert_eq!(regex.find(&snapshot, 0, None).unwrap(), None);
    let regex = Regex::compile("A@B", CompileOptions::default()).unwrap();
    assert_eq!(regex.find(&snapshot, 0, None).unwrap().unwrap().range, 0..6);
}

#[test]
fn nonlinear_assertions_and_backreferences_keep_the_overlong_source_span() {
    let snapshot =
        Buffer::with_empty_buffer(ByteText::from_bytes(b"\xc1\x80\xc1\x80"), false).snapshot();
    for (pattern, range) in [(r".\@=.", 0..4), (r"\(.\)\1", 0..8)] {
        assert_eq!(
            Regex::compile(pattern, CompileOptions::default())
                .unwrap()
                .find(&snapshot, 0, None)
                .unwrap()
                .unwrap()
                .range,
            range
        );
    }
}

#[test]
fn overlong_nul_ends_one_line_but_start_hints_can_scan_its_remaining_bytes() {
    let snapshot =
        Buffer::with_empty_buffer(ByteText::from_bytes(b"A\xc0\x80X\nB"), false).snapshot();
    for (pattern, expected) in [
        (".", 7..8),
        ("X", 5..6),
        ("$", 1..1),
        ("^", 7..7),
        (r"\n", 1..7),
    ] {
        assert_eq!(
            Regex::compile(pattern, CompileOptions::default())
                .unwrap()
                .find(&snapshot, 1, None)
                .unwrap()
                .map(|m| m.range),
            Some(expected),
            "{pattern}"
        );
    }
}

#[test]
fn a_search_starting_after_an_overlong_letter_observes_its_word_class() {
    let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(b"\xc1\x81B"), false).snapshot();
    assert_eq!(
        Regex::compile(r"\<B", CompileOptions::default())
            .unwrap()
            .find(&snapshot, 4, None)
            .unwrap(),
        None
    );
}

#[test]
fn overlong_scalars_and_composing_tails_cross_rope_chunk_edges() {
    let dot = Regex::compile(".", CompileOptions::default()).unwrap();
    let look = Regex::compile(r".\@=.", CompileOptions::default()).unwrap();
    for width in 970..1040 {
        let mut bytes = vec![b'A'; width];
        bytes.extend_from_slice(b"\xc1\x80\xcc\x81");
        bytes.extend_from_slice(&[b'B'; 2000]);
        let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(&bytes), false).snapshot();
        for regex in [&dot, &look] {
            assert_eq!(
                regex.find(&snapshot, width, None).unwrap().unwrap().range,
                width..width + 6
            );
        }
    }
}

#[test]
fn case_insensitive_literal_tails_decode_overlong_scalars_after_the_start_byte() {
    for (bytes, pattern) in [
        (b"A\xc1\x80B".as_slice(), r"A@B\c"),
        (b"A\xc1\x81B", r"AAB\c"),
    ] {
        let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(bytes), false).snapshot();
        assert_eq!(
            Regex::compile(pattern, CompileOptions::default())
                .unwrap()
                .find(&snapshot, 0, None)
                .unwrap()
                .map(|m| m.range),
            Some(0..6)
        );
    }
}
