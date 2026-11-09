use rust_vim::fileio::{FileFormat, decode};
#[test]
fn utf8_auto_format_uses_the_first_read_including_the_bom_bytes() {
    for (count, bom, expected) in [
        (65530, true, FileFormat::Dos),
        (65531, true, FileFormat::Dos),
        (65532, true, FileFormat::Unix),
        (65534, false, FileFormat::Dos),
        (65535, false, FileFormat::Unix),
        (140000, false, FileFormat::Unix),
    ] {
        let mut bytes = if bom {
            vec![0xef, 0xbb, 0xbf]
        } else {
            Vec::new()
        };
        bytes.extend(vec![b'A'; count]);
        bytes.extend(b"\r\n");
        let decoded = decode(&bytes);
        assert_eq!(decoded.options.format, expected, "{count}/{bom}");
        assert_eq!(decoded.options.bom, bom);
        assert!(decoded.options.endofline);
        let mut expected_body = vec![b'A'; count];
        if expected == FileFormat::Unix {
            expected_body.push(b'\r');
        }
        assert_eq!(decoded.text.to_bytes(), expected_body);
    }
}
