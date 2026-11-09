use rust_vim::fileio::{decode_configured, encode_output};
use rv_core::{Encoding, EncodingPrefix, FileOptions};
use rv_engine::{BadCharBehavior, FileIoOptions};

#[test]
fn standard_sjis_has_jis_roman_and_jis0208_mapping_and_roundtrips() {
    let source = b"\x5c\x7e\x81\x5f\x81\x60\x81\x61\x81\x7c\x81\x91\x81\x92\x81\xca\n";
    let decoded = decode_configured(
        source,
        FileIoOptions {
            encoding: Some(Encoding::Sjis),
            ..Default::default()
        },
    );
    assert_eq!(decoded.text.as_str(), "¥‾＼〜‖−¢£¬");
    assert_eq!(decoded.options.encoding, Encoding::Sjis);
    assert_eq!(
        encode_output(decoded.text, decoded.options, false).unwrap(),
        source
    );
    assert!(!decoded.roundtrip_warning);
}

#[test]
fn ms932_and_windows31j_keep_names_and_cp932_extensions() {
    let source = b"\x5c\x7e\x81\x60\xf0\x40\n";
    for encoding in [
        Encoding::Ms932(EncodingPrefix::None),
        Encoding::Ms932(EncodingPrefix::Bit8),
        Encoding::Ms932(EncodingPrefix::Byte2),
        Encoding::Windows31j(EncodingPrefix::None),
        Encoding::Windows31j(EncodingPrefix::Bit8),
        Encoding::Windows31j(EncodingPrefix::Byte2),
    ] {
        let decoded = decode_configured(
            source,
            FileIoOptions {
                encoding: Some(encoding.clone()),
                ..Default::default()
            },
        );
        assert_eq!(decoded.text.as_str(), "\\~～\u{e000}");
        assert_eq!(decoded.options.encoding, encoding);
        assert_eq!(
            encode_output(decoded.text, decoded.options, false).unwrap(),
            source
        );
        assert!(!decoded.roundtrip_warning);
    }
}

#[test]
fn sjis_rejects_vendor_extensions_and_keeps_pending_suffix_only_when_requested() {
    let decoded = decode_configured(
        b"\xed\x40\xf0\x40\xfa\x40\n",
        FileIoOptions {
            encoding: Some(Encoding::Sjis),
            ..Default::default()
        },
    );
    assert_eq!(decoded.text.as_str(), "?@?@?@");
    assert!(decoded.roundtrip_warning);
    for byte in 0xeb..=0xef {
        let decoded = decode_configured(
            &[byte],
            FileIoOptions {
                encoding: Some(Encoding::Sjis),
                ..Default::default()
            },
        );
        assert_eq!(decoded.text.as_str(), "?");
        assert!(!decoded.options.endofline);
    }
    for (bad_char, expected) in [
        (BadCharBehavior::Keep, b"A\x81".as_slice()),
        (BadCharBehavior::Drop, b"A"),
        (BadCharBehavior::Replace(b'?'), b"A"),
    ] {
        let decoded = decode_configured(
            b"A\x81",
            FileIoOptions {
                encoding: Some(Encoding::Sjis),
                bad_char: Some(bad_char),
                ..Default::default()
            },
        );
        assert_eq!(decoded.text.to_bytes(), expected);
        assert!(decoded.roundtrip_warning);
    }
    assert!(
        encode_output(
            "\u{e000}",
            FileOptions {
                encoding: Encoding::Sjis,
                ..Default::default()
            },
            false
        )
        .is_err()
    );
}

#[test]
fn japanese_encoders_accept_native_one_way_unicode_aliases() {
    for encoding in [
        Encoding::Cp932,
        Encoding::Ms932(EncodingPrefix::None),
        Encoding::Windows31j(EncodingPrefix::None),
    ] {
        let bytes = encode_output(
            "¢£¬‖〜",
            FileOptions {
                encoding,
                endofline: false,
                ..Default::default()
            },
            false,
        )
        .unwrap();
        assert_eq!(bytes, b"\x81\x91\x81\x92\x81\xca\x81\x61\x81\x60");
    }
    let bytes = encode_output(
        "￠￡￢",
        FileOptions {
            encoding: Encoding::Sjis,
            endofline: false,
            ..Default::default()
        },
        false,
    )
    .unwrap();
    assert_eq!(bytes, b"\x81\x91\x81\x92\x81\xca");
}
