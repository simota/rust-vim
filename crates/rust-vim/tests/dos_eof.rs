use rust_vim::fileio::{Encoding, FileFormat, decode_configured};
use rv_engine::FileIoOptions;
#[test]
fn dos_discards_only_a_standalone_partial_ctrl_z_line() {
    for (input, text, empty, eol) in [
        (b"A\r\n\x1a".as_slice(), b"A".as_slice(), false, true),
        (b"\x1a", b"", true, true),
        (b"A\x1a", b"A\x1a", false, false),
        (b"\r\n\x1a", b"", false, true),
        (b"A\r\n\x1a\n", b"A\n\x1a", false, true),
    ] {
        let decoded = decode_configured(
            input,
            FileIoOptions {
                format: Some(FileFormat::Dos),
                encoding: Some(Encoding::Utf8),
                ..Default::default()
            },
        );
        assert_eq!(decoded.text.to_bytes(), text, "{input:?}");
        assert_eq!(decoded.empty_buffer, empty, "{input:?}");
        assert_eq!(decoded.options.endofline, eol, "{input:?}");
    }
}
#[test]
fn binary_dos_and_unix_keep_the_ctrl_z_line() {
    for options in [
        FileIoOptions {
            format: Some(FileFormat::Dos),
            binary: Some(true),
            ..Default::default()
        },
        FileIoOptions {
            format: Some(FileFormat::Unix),
            ..Default::default()
        },
    ] {
        let decoded = decode_configured(b"A\n\x1a", options);
        assert_eq!(decoded.text.to_bytes(), b"A\n\x1a");
        assert!(!decoded.options.endofline);
    }
}
#[test]
fn dos_eof_preserves_raw_origin_and_bom_only_empty_state() {
    let raw = decode_configured(
        b"\x80\r\n\x1a",
        FileIoOptions {
            encoding: Some(Encoding::Utf8),
            format: Some(FileFormat::Dos),
            bad_char: Some(rv_engine::BadCharBehavior::Keep),
            ..Default::default()
        },
    );
    assert_eq!(raw.text.to_bytes(), b"\x80");
    assert!(raw.text.has_raw_bytes());
    assert!(raw.options.endofline);
    let bom = decode_configured(
        b"\xef\xbb\xbf\x1a",
        FileIoOptions {
            encoding: Some(Encoding::Utf8),
            format: Some(FileFormat::Dos),
            ..Default::default()
        },
    );
    assert!(bom.text.is_empty() && bom.empty_buffer && bom.options.bom && bom.options.endofline);
}
