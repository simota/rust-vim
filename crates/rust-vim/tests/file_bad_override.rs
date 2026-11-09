use rust_vim::fileio::{Encoding, decode_configured, encode};
use rv_engine::{BadCharBehavior, FileIoOptions};

#[test]
fn utf8_bad_policy_preserves_drops_or_replaces_each_invalid_byte() {
    for (policy, expected, warning) in [
        (BadCharBehavior::Keep, b"A\x80B\xe6\x97".as_slice(), false),
        (BadCharBehavior::Drop, b"AB", true),
        (BadCharBehavior::Replace(b'X'), b"AXBXX", true),
    ] {
        let decoded = decode_configured(
            b"A\x80B\xe6\x97",
            FileIoOptions {
                encoding: Some(Encoding::Utf8),
                bad_char: Some(policy),
                ..Default::default()
            },
        );
        assert_eq!(decoded.text.to_bytes(), expected);
        assert_eq!(decoded.roundtrip_warning, warning);
        assert_eq!(encode(&decoded.text, decoded.options).unwrap(), expected);
    }
}

#[test]
fn bad_policy_does_not_change_automatic_encoding_selection() {
    for policy in [
        BadCharBehavior::Keep,
        BadCharBehavior::Drop,
        BadCharBehavior::Replace(b'X'),
    ] {
        let options = FileIoOptions {
            bad_char: Some(policy),
            ..Default::default()
        };
        let decoded = decode_configured(b"A\x80B", options.clone());
        assert_eq!(decoded.options.encoding, Encoding::EucJp);
        assert_eq!(decoded.text, "A\u{80}B".into());
        assert!(!decoded.roundtrip_warning);
        let decoded = decode_configured(b"A\xe6\x97", options);
        assert_eq!(decoded.options.encoding, Encoding::Utf8);
        let (expected, warning): (&[u8], _) = match policy {
            BadCharBehavior::Keep => (b"A\xe6\x97", false),
            BadCharBehavior::Drop => (b"A", true),
            BadCharBehavior::Replace(_) => (b"AXX", true),
        };
        assert_eq!(decoded.text.to_bytes(), expected);
        assert_eq!(decoded.roundtrip_warning, warning);
    }
}

#[test]
fn iconv_pending_suffix_is_retained_only_by_keep_and_still_warns() {
    for (encoding, bytes) in [
        (Encoding::Cp932, b"A\x82".as_slice()),
        (Encoding::EucJp, b"A\x8f\xa2"),
    ] {
        for policy in [
            BadCharBehavior::Keep,
            BadCharBehavior::Drop,
            BadCharBehavior::Replace(b'X'),
        ] {
            let decoded = decode_configured(
                bytes,
                FileIoOptions {
                    encoding: Some(encoding.clone()),
                    bad_char: Some(policy),
                    ..Default::default()
                },
            );
            assert!(decoded.roundtrip_warning);
            if policy == BadCharBehavior::Keep {
                assert_eq!(decoded.text.to_bytes(), bytes);
                assert!(encode(&decoded.text, decoded.options).is_err());
            } else {
                assert_eq!(decoded.text.to_bytes(), b"A");
            }
        }
    }
}

#[test]
fn automatic_utf8_accepts_complete_native_units_before_trying_other_codecs() {
    for bytes in [b"A\xe0\x81\x81B".as_slice(), b"A\xfc\x80\x80\x80\x81\x81B"] {
        let decoded = rust_vim::fileio::decode(bytes);
        assert_eq!(decoded.options.encoding, Encoding::Utf8);
        assert_eq!(decoded.text.to_bytes(), bytes);
        assert_eq!(decoded.text.buffer_text(), "AAB");
        assert!(!decoded.roundtrip_warning);
    }
}

#[test]
fn forcing_a_codec_on_an_empty_file_does_not_report_a_conversion_warning() {
    for encoding in [Encoding::Cp932, Encoding::EucJp, Encoding::Latin1] {
        let decoded = decode_configured(
            b"",
            FileIoOptions {
                encoding: Some(encoding.clone()),
                ..Default::default()
            },
        );
        assert!(decoded.empty_buffer);
        assert!(decoded.options.endofline);
        assert!(!decoded.roundtrip_warning);
    }
}

#[test]
fn cp932_private_use_characters_roundtrip_without_changing_the_source() {
    for bytes in [b"\xf0\x40".as_slice(), b"A\xf4\x80B", b"\xf9\xfc"] {
        let decoded = decode_configured(
            bytes,
            FileIoOptions {
                encoding: Some(Encoding::Cp932),
                ..Default::default()
            },
        );
        assert!(!decoded.roundtrip_warning);
        assert_eq!(encode(&decoded.text, decoded.options).unwrap(), bytes);
    }
}
