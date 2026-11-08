use rust_vim::fileio::{decode_configured, encode};
use rv_core::FileFormat;
use rv_engine::FileIoOptions;
#[test]
fn explicit_formats_control_line_splitting_and_roundtrip() {
    for (format, input, text, eol) in [
        (FileFormat::Unix, b"A\r\nB\r\n".as_slice(), "A\r\nB\r", true),
        (FileFormat::Dos, b"A\r\nB\n", "A\nB", true),
        (FileFormat::Mac, b"A\nB\n", "A\rB\r", false),
        (FileFormat::Mac, b"A\r\nB\r", "A\n\rB", true),
    ] {
        let decoded = decode_configured(
            input,
            FileIoOptions {
                format: Some(format),
                ..Default::default()
            },
        );
        assert_eq!(decoded.text, text.into());
        assert_eq!(decoded.options.format, format);
        assert_eq!(decoded.options.endofline, eol);
        let saved = encode(&decoded.text, decoded.options).unwrap();
        assert_eq!(
            saved,
            if format == FileFormat::Dos {
                b"A\r\nB\r\n".as_slice()
            } else {
                input
            }
        );
    }
}
