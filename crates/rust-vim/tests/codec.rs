use rust_vim::fileio::{Encoding, FileFormat, decode, encode};

#[test]
fn jis_x0212_encoding_uses_standard_euc_jp_bytes() {
    let options = decode(b"\xa4\xf3").options;
    assert_eq!(encode("№", options).unwrap(), [0x8f, 0xa2, 0xf1]);
    let loaded = decode(&[0x80, 0x8f, 0xa2, 0xf1]);
    assert_eq!(loaded.text, "\u{80}№".into());
    assert!(!loaded.roundtrip_warning);
}

#[test]
fn euc_jp_standard_symbols_roundtrip_without_windows_substitution() {
    for (pair, text) in [
        ([0xa1, 0xc1], "〜"),
        ([0xa1, 0xc2], "‖"),
        ([0xa1, 0xdd], "−"),
        ([0xa1, 0xf1], "¢"),
        ([0xa1, 0xf2], "£"),
        ([0xa2, 0xcc], "¬"),
    ] {
        let input = [0x80, pair[0], pair[1]];
        let loaded = decode(&input);
        assert_eq!(loaded.text, format!("\u{80}{text}").into());
        assert!(!loaded.roundtrip_warning);
        assert_eq!(encode(&loaded.text, loaded.options).unwrap(), input);
    }
}

#[test]
fn euc_jp_c1_bytes_follow_native_detection_and_roundtrip() {
    for byte in 0x80..=0x9f {
        let loaded = decode(&[byte]);
        let expected = if matches!(byte, 0x8e | 0x8f) {
            Encoding::Latin1
        } else {
            Encoding::EucJp
        };
        assert_eq!(loaded.options.encoding, expected, "byte={byte:x}");
        assert_eq!(loaded.text, char::from(byte).to_string().into());
        assert!(!loaded.roundtrip_warning);
        assert_eq!(encode(&loaded.text, loaded.options).unwrap(), [byte]);
    }
    let loaded = decode(b"a\x80b\n");
    assert_eq!(loaded.options.encoding, Encoding::EucJp);
    assert_eq!(encode("A\u{80}B", loaded.options).unwrap(), b"A\x80B\n");
}

#[test]
fn c1_decoding_does_not_repair_incomplete_euc_jp_characters() {
    let loaded = decode(b"\xa4\x80");
    assert_eq!(loaded.options.encoding, Encoding::Latin1);
    assert_eq!(loaded.text, "¤\u{80}".into());
    assert_eq!(encode(&loaded.text, loaded.options).unwrap(), b"\xa4\x80");
}

#[test]
fn incomplete_utf8_tail_after_a_valid_prefix_uses_native_replacement() {
    for bytes in [b"a\xc0".as_slice(), b"a\xe0\x80", b"a\xf0\x9f\x92"] {
        let loaded = decode(bytes);
        assert_eq!(loaded.options.encoding, Encoding::Utf8);
        assert_eq!(
            loaded.text,
            format!("a{}", "?".repeat(bytes.len() - 1)).into()
        );
        assert!(loaded.roundtrip_warning);
    }
    assert_eq!(decode(b"\xc0").options.encoding, Encoding::Cp932);
}

#[test]
fn euc_jp_uses_standard_currency_and_rejects_vendor_rows() {
    for (bytes, expected) in [(b"\xa1\xf1".as_slice(), "¢"), (b"\xa1\xf2", "£")] {
        let loaded = decode(bytes);
        assert_eq!(loaded.options.encoding, Encoding::EucJp);
        assert_eq!(loaded.text, expected.into());
        assert!(!loaded.roundtrip_warning);
        assert_eq!(encode(&loaded.text, loaded.options).unwrap(), bytes);
    }
    for bytes in [b"\xad\xe0".as_slice(), b"\xfc\xfc"] {
        assert_eq!(decode(bytes).options.encoding, Encoding::Latin1);
    }
    let options = decode(b"\xa1\xf1").options;
    for text in ["￠", "￡", "￢"] {
        assert!(encode(text, options.clone()).is_err());
    }
}

#[test]
fn utf8_line_formats_and_final_newline_roundtrip() {
    for (bytes, text, format, eol) in [
        (b"a\nb\n".as_slice(), "a\nb", FileFormat::Unix, true),
        (b"a\r\nb\r\n".as_slice(), "a\nb", FileFormat::Dos, true),
        (b"a\nb".as_slice(), "a\nb", FileFormat::Unix, false),
        (b"".as_slice(), "", FileFormat::Unix, false),
        (b"\n".as_slice(), "", FileFormat::Unix, true),
        (b"a\n\n".as_slice(), "a\n", FileFormat::Unix, true),
    ] {
        let loaded = decode(bytes);
        assert_eq!(loaded.text, text.into());
        assert_eq!(loaded.options.format, format);
        assert_eq!(loaded.options.endofline, eol);
        assert_eq!(loaded.options.encoding, Encoding::Utf8);
        assert_eq!(encode(&loaded.text, loaded.options).unwrap(), bytes);
    }
}

#[test]
fn utf8_bom_is_metadata_and_is_restored() {
    let bytes = b"\xef\xbb\xbfhello\n";
    let loaded = decode(bytes);
    assert_eq!(loaded.text, "hello".into());
    assert!(loaded.options.bom);
    assert_eq!(encode(&loaded.text, loaded.options).unwrap(), bytes);
}

#[test]
fn cp932_and_latin1_decode_and_restore_exact_bytes() {
    for (bytes, expected, encoding) in [
        (b"\x93\xfa\x96\x7b".as_slice(), "日本", Encoding::Cp932),
        (b"\xff\x80".as_slice(), "ÿ\u{80}", Encoding::Latin1),
    ] {
        let loaded = decode(bytes);
        assert_eq!(loaded.text, expected.into());
        assert_eq!(loaded.options.encoding, encoding);
        assert!(!loaded.roundtrip_warning);
        assert_eq!(encode(&loaded.text, loaded.options).unwrap(), bytes);
    }
}

#[test]
fn encoding_failure_never_silently_replaces_text() {
    let loaded = decode(b"\x93\xfa");
    assert!(encode("😀", loaded.options).is_err());
}

#[test]
fn mixed_newlines_keep_carriage_returns_when_format_is_unix() {
    let bytes = b"a\r\nb\n";
    let loaded = decode(bytes);
    assert_eq!(loaded.options.format, FileFormat::Unix);
    assert_eq!(loaded.text, "a\r\nb".into());
    assert_eq!(encode(&loaded.text, loaded.options).unwrap(), bytes);
}

#[test]
fn euc_jp_is_used_only_after_cp932_rejects_input() {
    let bytes = b"\xa4\xf3";
    let loaded = decode(bytes);
    assert_eq!(loaded.options.encoding, Encoding::EucJp);
    assert_eq!(loaded.text, "ん".into());
    assert_eq!(encode(&loaded.text, loaded.options).unwrap(), bytes);
}

#[test]
fn duplicate_cp932_mapping_requires_roundtrip_warning() {
    let bytes = b"\x87\x90";
    let loaded = decode(bytes);
    assert_eq!(loaded.options.encoding, Encoding::Cp932);
    assert!(loaded.roundtrip_warning);
    assert_ne!(encode(&loaded.text, loaded.options).unwrap(), bytes);
}

#[test]
fn latin1_is_not_windows_1252_and_rejects_unrepresentable_edits() {
    let loaded = decode(b"\xff\x80");
    assert_eq!(loaded.text, "ÿ\u{80}".into());
    assert!(encode("€", loaded.options).is_err());
}

#[test]
fn every_one_and_two_byte_input_is_lossless_or_explicitly_warned() {
    fn check(bytes: &[u8]) {
        let loaded = decode(bytes);
        let result = encode(&loaded.text, loaded.options);
        let changed = match result {
            Ok(encoded) => encoded != bytes,
            Err(_) => true,
        };
        assert_eq!(loaded.roundtrip_warning, changed, "input={bytes:?}");
    }
    for first in 0..=255u8 {
        check(&[first]);
        for second in 0..=255u8 {
            check(&[first, second]);
        }
    }
}

#[test]
fn every_overlong_ascii_is_utf8_and_preserves_its_two_original_bytes() {
    // Fixed Vim 8.2.3995: original full 65,792 one/two-byte observations.
    for first in [0xc0, 0xc1] {
        for second in 0x80..=0xbf {
            let bytes = [first, second];
            let loaded = decode(&bytes);
            assert_eq!(loaded.options.encoding, Encoding::Utf8, "{bytes:?}");
            assert!(!loaded.options.endofline);
            assert!(!loaded.roundtrip_warning);
            assert_eq!(encode(&loaded.text, loaded.options).unwrap(), bytes);
        }
    }
}

#[test]
fn bom_is_removed_only_when_the_utf8_candidate_is_accepted() {
    // Fixed Vim 8.2.3995: /tmp/rust-vim-overlong-decode-native.json.
    for (bytes, encoding, text) in [
        (b"\xef\xbb\xbf\xff".as_slice(), Encoding::Latin1, "ï»¿ÿ"),
        (b"\xef\xbb\xbf\xc0x", Encoding::EucJp, "鏤神x"),
    ] {
        let decoded = decode(bytes);
        assert_eq!(decoded.options.encoding, encoding);
        assert!(!decoded.options.bom);
        assert_eq!(decoded.text, text.into());
        assert!(!decoded.roundtrip_warning);
        assert_eq!(encode(&decoded.text, decoded.options).unwrap(), bytes);
    }
    let decoded = decode(b"\xef\xbb\xbf\xc0");
    assert_eq!(decoded.options.encoding, Encoding::Utf8);
    assert!(decoded.options.bom);
    assert!(decoded.roundtrip_warning);
    assert_eq!(decoded.text, "?".into());
    assert_eq!(
        encode(&decoded.text, decoded.options).unwrap(),
        b"\xef\xbb\xbf?"
    );
}

#[test]
fn mixed_overlong_bytes_keep_structural_crlf_and_repaired_tail_origins() {
    let bytes = b"X\r\n\xc1\x80\r\nY\r";
    let decoded = decode(bytes);
    assert_eq!(decoded.options.format, FileFormat::Dos);
    assert_eq!(decoded.text.buffer_text(), "X\n@\nY\r");
    assert_eq!(decoded.text.to_bytes(), b"X\n\xc1\x80\nY\r");
    assert!(!decoded.options.endofline);
    assert!(!decoded.roundtrip_warning);
    assert_eq!(encode(&decoded.text, decoded.options).unwrap(), bytes);
    let decoded = decode(b"\xc0\x80\xe0\x80");
    assert_eq!(decoded.options.encoding, Encoding::Utf8);
    assert!(decoded.roundtrip_warning);
    assert_eq!(decoded.text.buffer_text(), "\0??");
    assert_eq!(
        encode(&decoded.text, decoded.options).unwrap(),
        b"\xc0\x80??"
    );
}
