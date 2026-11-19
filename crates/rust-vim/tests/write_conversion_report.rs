use rust_vim::fileio::{load_file, save_file};
use rv_core::{
    Buffer, ByteText, Encoding, FileFormat, FileOptions, WriteConversion, WriteOptions, WriteReport,
};
use std::fs;
#[test]
fn conversion_reports_keep_internal_counts_separate_from_physical_metadata() {
    let cases = [
        (
            "alpha\né".into(),
            Encoding::Utf8,
            false,
            true,
            FileFormat::Unix,
            false,
            b"alpha\n\xc3\xa9\n".to_vec(),
            9,
            WriteConversion::Unchanged,
        ),
        (
            "alpha\né".into(),
            Encoding::Latin1,
            false,
            true,
            FileFormat::Unix,
            false,
            b"alpha\n\xe9\n".to_vec(),
            9,
            WriteConversion::Converted,
        ),
        (
            "alpha\n日本".into(),
            Encoding::Cp932,
            false,
            true,
            FileFormat::Unix,
            false,
            b"alpha\n\x93\xfa\x96\x7b\n".to_vec(),
            13,
            WriteConversion::Converted,
        ),
        (
            "alpha\né".into(),
            Encoding::Named("not-a-codec".into()),
            true,
            true,
            FileFormat::Unix,
            true,
            b"alpha\n\xc3\xa9\n".to_vec(),
            9,
            WriteConversion::NotConverted,
        ),
        (
            "A".into(),
            Encoding::Named("utf-16le".into()),
            true,
            true,
            FileFormat::Unix,
            false,
            vec![0xff, 0xfe, 65, 0, 10, 0],
            4,
            WriteConversion::Converted,
        ),
        (
            "A\nB".into(),
            Encoding::Utf8,
            false,
            true,
            FileFormat::Dos,
            false,
            b"A\r\nB\r\n".to_vec(),
            6,
            WriteConversion::Unchanged,
        ),
        (
            "A\nB".into(),
            Encoding::Utf8,
            false,
            true,
            FileFormat::Mac,
            false,
            b"A\rB\r".to_vec(),
            4,
            WriteConversion::Unchanged,
        ),
        (
            ByteText::from_bytes(b"A\xff"),
            Encoding::Utf8,
            false,
            false,
            FileFormat::Unix,
            false,
            vec![65, 255],
            2,
            WriteConversion::Unchanged,
        ),
    ];
    for (text, encoding, bom, endofline, format, force, expected, count, conversion) in cases {
        for direct in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("output");
            let expected_meta = if direct {
                fs::write(&path, b"old\n").unwrap();
                fs::hard_link(&path, root.path().join("link")).unwrap();
                load_file(&path).unwrap().meta
            } else {
                None
            };
            let snapshot = Buffer::with_empty_buffer(text.clone(), false).snapshot();
            let saved = save_file(
                &path,
                &snapshot,
                &WriteOptions {
                    append: false,
                    binary: false,
                    format: FileOptions {
                        encoding: encoding.clone(),
                        bom,
                        endofline,
                        format,
                    },
                    expected: expected_meta,
                    force,
                    roundtrip_warning: false,
                },
            )
            .unwrap();
            assert_eq!(fs::read(&path).unwrap(), expected);
            assert_eq!(saved.meta.len, expected.len() as u64);
            assert_eq!(
                saved.report,
                Some(WriteReport {
                    conversion,
                    bytes: count
                })
            );
            if direct {
                assert_eq!(fs::read(root.path().join("link")).unwrap(), expected);
            }
        }
    }
}
