use rust_vim::fileio::{Encoding, FileFormat, decode_configured};
use rv_engine::{FileFormats, FileIoOptions};
use std::ffi::OsStr;

#[test]
fn custom_format_lists_restrict_detection_and_choose_the_first_default() {
    for (formats, input, expected) in [
        ("mac,unix", b"A\rB\r".as_slice(), FileFormat::Mac),
        ("unix", b"A\r\n", FileFormat::Unix),
        ("dos", b"A\n", FileFormat::Dos),
        ("dos,unix", b"AB", FileFormat::Dos),
        ("mac,unix", b"AB", FileFormat::Mac),
        ("unix,mac", b"A\rB\rC\n", FileFormat::Mac),
        ("unix,mac", b"A\nB\rC\r", FileFormat::Unix),
        ("unix,dos,mac", b"A\r\nB\nC\rD\r", FileFormat::Unix),
        ("unix,mac", b"A\r\nB\nC\rD\r", FileFormat::Mac),
    ] {
        let decoded = decode_configured(
            input,
            FileIoOptions {
                formats: FileFormats::parse(OsStr::new(formats)).unwrap(),
                ..Default::default()
            },
        );
        assert_eq!(decoded.options.format, expected, "{formats} {input:?}");
    }
}

#[test]
fn the_first_conversion_read_controls_default_newline_detection() {
    for (encoding, unit, crlf, last_dos) in [
        (Encoding::Cp932, b"X".as_slice(), b"\r\n".as_slice(), 8190),
        (Encoding::Latin1, b"X", b"\r\n", 32766),
        (
            Encoding::Named("utf-16le".into()),
            b"X\0",
            b"\r\0\n\0",
            21843,
        ),
        (
            Encoding::Named("ucs-4le".into()),
            b"X\0\0\0",
            b"\r\0\0\0\n\0\0\0",
            10920,
        ),
    ] {
        for (count, expected) in [
            (last_dos, FileFormat::Dos),
            (last_dos + 1, FileFormat::Unix),
        ] {
            let mut input = unit.repeat(count);
            input.extend_from_slice(crlf);
            let decoded = decode_configured(
                &input,
                FileIoOptions {
                    encoding: Some(encoding.clone()),
                    ..Default::default()
                },
            );
            assert_eq!(decoded.options.format, expected, "{encoding:?} {count}");
        }
    }
}

#[test]
fn binary_keeps_default_format_metadata_and_uses_unix_for_content() {
    let mut options = FileIoOptions {
        formats: Some(FileFormats::Mac),
        binary: Some(true),
        ..Default::default()
    };
    let decoded = decode_configured(b"A\r\n", options.clone());
    assert_eq!(decoded.options.format, FileFormat::Mac);
    assert_eq!(decoded.text.as_str(), "A\r");
    options.format = Some(FileFormat::Mac);
    let decoded = decode_configured(b"A\r\n", options);
    assert_eq!(decoded.options.format, FileFormat::Mac);
    assert_eq!(decoded.text.as_str(), "A\n\r");
}

#[test]
fn a_bom_probe_limits_the_first_read_until_a_failed_conversion_retries() {
    let plain = [b"X".repeat(10000), b"\r\n".to_vec()].concat();
    assert_eq!(
        decode_configured(&plain, FileIoOptions::default())
            .options
            .format,
        FileFormat::Dos
    );
    let probe = FileIoOptions {
        encoding: Some(Encoding::Named("ucs-bom".into())),
        ..Default::default()
    };
    assert_eq!(
        decode_configured(&plain, probe).options.format,
        FileFormat::Unix
    );
    for last in [Encoding::Utf8, Encoding::Latin1] {
        let probe = FileIoOptions {
            encodings: Some(vec![Encoding::Named("ucs-bom".into()), last].into_boxed_slice()),
            ..Default::default()
        };
        assert_eq!(
            decode_configured(&plain, probe).options.format,
            FileFormat::Unix
        );
    }
    let invalid = [b"X".repeat(10000), b"\xff\r\n".to_vec()].concat();
    let retry = FileIoOptions {
        encodings: Some(
            vec![
                Encoding::Named("ucs-bom".into()),
                Encoding::Utf8,
                Encoding::Latin1,
            ]
            .into_boxed_slice(),
        ),
        ..Default::default()
    };
    let decoded = decode_configured(&invalid, retry);
    assert_eq!(decoded.options.encoding, Encoding::Latin1);
    assert_eq!(decoded.options.format, FileFormat::Dos);
}
