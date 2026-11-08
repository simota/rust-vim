use rv_core::{Buffer, ByteText};
use rv_regex::{CompileOptions, Regex};

#[test]
fn native_units_are_consumed_whole_and_captured_as_original_bytes() {
    for bytes in [
        b"\xe0\x81\x81".as_slice(),
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xf8\x88\x80\x80\x80",
        b"\xfc\x84\x80\x80\x80\x80",
    ] {
        let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(bytes), false).snapshot();
        for pattern in [".", "[^x]", r".\@=."] {
            let found = Regex::compile(pattern, CompileOptions::default())
                .unwrap()
                .find(&snapshot, 0, None)
                .unwrap()
                .unwrap();
            assert_eq!(found.range, 0..bytes.len() * 2, "{bytes:?} {pattern}");
            assert_eq!(found.capture(&snapshot, 0).unwrap().to_bytes(), bytes);
        }
    }
}

#[test]
fn native_nul_ends_the_line_for_all_encoded_lengths() {
    for bytes in [
        b"\xe0\x80\x80".as_slice(),
        b"\xf0\x80\x80\x80",
        b"\xf8\x80\x80\x80\x80",
        b"\xfc\x80\x80\x80\x80\x80",
    ] {
        let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(bytes), false).snapshot();
        assert_eq!(
            Regex::compile(".", CompileOptions::default())
                .unwrap()
                .find(&snapshot, 0, None)
                .unwrap(),
            None
        );
        assert_eq!(
            Regex::compile(".*", CompileOptions::default())
                .unwrap()
                .find(&snapshot, 0, None)
                .unwrap()
                .unwrap()
                .range,
            0..0
        );
    }
}

#[test]
fn scalar_literals_decode_units_but_non_scalars_never_alias_replacement_character() {
    let snapshot =
        Buffer::with_empty_buffer(ByteText::from_bytes(b"A\xe0\x8e\xb1B"), false).snapshot();
    assert_eq!(
        Regex::compile("AαB", CompileOptions::default())
            .unwrap()
            .find(&snapshot, 0, None)
            .unwrap()
            .unwrap()
            .range,
        0..8
    );
    for bytes in [b"\xed\xa0\x80".as_slice(), b"\xf4\x90\x80\x80"] {
        let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(bytes), false).snapshot();
        assert_eq!(
            Regex::compile("�", CompileOptions::default())
                .unwrap()
                .find(&snapshot, 0, None)
                .unwrap(),
            None
        );
    }
}

#[test]
fn literal_fast_path_uses_native_first_byte_width_and_full_tail_units() {
    for (raw, pattern, expected) in [
        (b"\xe0\x8e\xb1".as_slice(), "α", 0..4),
        (b"\xf8\x80\x80\x8e\xb1", "α\\c", 0..4),
        (b"A\xe0\x8e\xb1B", "AαB\\c", 0..8),
    ] {
        let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(raw), false).snapshot();
        let found = Regex::compile(pattern, CompileOptions::default())
            .unwrap()
            .find(&snapshot, 0, None)
            .unwrap()
            .unwrap();
        assert_eq!(found.range, expected);
    }
    let snapshot =
        Buffer::with_empty_buffer(ByteText::from_bytes(b"A\xed\xa0\x80B"), false).snapshot();
    assert_eq!(
        Regex::compile("A�B\\c", CompileOptions::default())
            .unwrap()
            .find(&snapshot, 0, None)
            .unwrap(),
        None
    );
}

#[test]
fn non_scalar_print_class_distinguishes_surrogates_from_values_above_unicode() {
    for (bytes, printable) in [
        (b"\xed\xa0\x80".as_slice(), false),
        (b"\xf4\x90\x80\x80", true),
    ] {
        let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(bytes), false).snapshot();
        for (pattern, expected) in [("[[:print:]]", printable), ("[^[:print:]]", !printable)] {
            assert_eq!(
                Regex::compile(pattern, CompileOptions::default())
                    .unwrap()
                    .find(&snapshot, 0, None)
                    .unwrap()
                    .is_some(),
                expected
            );
        }
    }
}

#[test]
fn units_and_composing_tails_keep_ranges_across_rope_chunks() {
    for prefix in 970..1040 {
        let mut bytes = vec![b'A'; prefix];
        bytes.extend_from_slice(b"\xfc\x80\x80\x80\x81\x81\xcc\x81B");
        bytes.extend_from_slice(&[b'B'; 2000]);
        let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(&bytes), false).snapshot();
        for pattern in [".", r".\@=."] {
            assert_eq!(
                Regex::compile(pattern, CompileOptions::default())
                    .unwrap()
                    .find(&snapshot, prefix, None)
                    .unwrap()
                    .unwrap()
                    .range,
                prefix..prefix + 14
            );
        }
        assert_eq!(
            Regex::compile(r"\<B", CompileOptions::default())
                .unwrap()
                .find(&snapshot, prefix + 14, None)
                .unwrap(),
            None
        );
    }
}

#[test]
fn folded_backreferences_compare_native_values_with_original_byte_budgets() {
    for (bytes, expected) in [
        (b"\xe0\x81\x81\xe0\x81\xa1".as_slice(), true),
        (b"\xe0\x81\x81a", false),
        (b"\xf8\x80\x80\x8e\x91\xf8\x80\x80\x8e\xb1", true),
    ] {
        let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(bytes), false).snapshot();
        assert_eq!(
            Regex::compile(r"^\(.\)\1$\c", CompileOptions::default())
                .unwrap()
                .find(&snapshot, 0, None)
                .unwrap()
                .is_some(),
            expected
        );
    }
}
