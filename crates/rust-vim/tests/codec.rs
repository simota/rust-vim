use rust_vim::fileio::{Encoding, FileFormat, decode, encode};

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
        assert_eq!(loaded.text, text);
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
    assert_eq!(loaded.text, "hello");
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
        assert_eq!(loaded.text, expected);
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
    assert_eq!(loaded.text, "a\r\nb");
    assert_eq!(encode(&loaded.text, loaded.options).unwrap(), bytes);
}

#[test]
fn euc_jp_is_used_only_after_cp932_rejects_input() {
    let bytes = b"\xa4\xf3";
    let loaded = decode(bytes);
    assert_eq!(loaded.options.encoding, Encoding::EucJp);
    assert_eq!(loaded.text, "ん");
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
    assert_eq!(loaded.text, "ÿ\u{80}");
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
