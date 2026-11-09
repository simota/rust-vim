use rust_vim::fileio::{Encoding, FileFormat, decode_configured};
use rv_engine::FileIoOptions;

#[test]
fn binary_auto_decode_keeps_bom_invalid_bytes_and_crlf() {
    let input = b"\xef\xbb\xbfA\x80\r\n";
    let value = decode_configured(
        input,
        FileIoOptions {
            binary: Some(true),
            ..Default::default()
        },
    );
    assert_eq!(value.options.encoding, Encoding::Internal);
    assert_eq!(value.options.format, FileFormat::Unix);
    assert!(!value.options.bom);
    assert!(!value.roundtrip_warning);
    assert_eq!(value.text.to_bytes(), &input[..input.len() - 1]);
}

#[test]
fn binary_honors_forced_legacy_encoding_and_explicit_format() {
    let value = decode_configured(
        b"\x93\xfa\r\n",
        FileIoOptions {
            binary: Some(true),
            encoding: Some(Encoding::Cp932),
            format: Some(FileFormat::Dos),
            ..Default::default()
        },
    );
    assert_eq!(value.text, "日".into());
    assert_eq!(value.options.encoding, Encoding::Cp932);
    assert_eq!(value.options.format, FileFormat::Dos);
    let value = decode_configured(
        b"A\xffB",
        FileIoOptions {
            binary: Some(true),
            encoding: Some(Encoding::Utf8),
            ..Default::default()
        },
    );
    assert_eq!(value.text.to_bytes(), b"A\xffB");
    assert!(!value.roundtrip_warning);
}

#[test]
fn binary_suppresses_bom_while_explicit_dos_format_still_applies() {
    let text: rv_core::ByteText = "A\nB".into();
    let options = rv_core::FileOptions {
        encoding: Encoding::Utf8,
        format: FileFormat::Dos,
        endofline: true,
        bom: true,
    };
    assert_eq!(
        rust_vim::fileio::encode_output(&text, options.clone(), true).unwrap(),
        b"A\r\nB\r\n"
    );
    assert_eq!(
        rust_vim::fileio::encode_output(&text, options.clone(), false).unwrap(),
        b"\xef\xbb\xbfA\r\nB\r\n"
    );
    for encoding in [Encoding::Cp932, Encoding::Latin1] {
        assert_eq!(
            rust_vim::fileio::encode_output(
                &text,
                rv_core::FileOptions {
                    encoding,
                    ..options
                },
                false
            )
            .unwrap(),
            b"A\r\nB\r\n"
        );
    }
}

#[test]
fn new_missing_file_has_empty_fenc_until_encoding_is_forced() {
    let dir = tempfile::tempdir().unwrap();
    for binary in [false, true] {
        let (value, empty) = rust_vim::fileio::load_file_configured_state(
            &dir.path().join("missing"),
            FileIoOptions {
                binary: Some(binary),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(empty);
        assert_eq!(value.options.encoding, Encoding::Internal);
        let (value, _) = rust_vim::fileio::load_file_configured_state(
            &dir.path().join("missing"),
            FileIoOptions {
                binary: Some(binary),
                encoding: Some(Encoding::Cp932),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(value.options.encoding, Encoding::Cp932);
    }
}
