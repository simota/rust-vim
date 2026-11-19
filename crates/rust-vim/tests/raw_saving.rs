use rust_vim::fileio::save_file;
use rv_core::{
    Buffer, ByteText, Edit, Encoding, FileFormat, FileOptions, MarkPolicy, Pos, Transaction,
    WriteOptions,
};
fn buffer(bytes: &[u8]) -> Buffer {
    let mut buffer = Buffer::new(String::new());
    buffer.apply(Transaction {
        undo_save: rv_core::UndoSave::Save,
        edits: vec![Edit {
            range: 0..0,
            text: ByteText::from_bytes(bytes),
        }],
        mark_policy: MarkPolicy::Text,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    buffer
}
fn options(encoding: Encoding, format: FileFormat) -> WriteOptions {
    WriteOptions {
        append: false,
        binary: false,
        format: FileOptions {
            encoding,
            format,
            endofline: true,
            bom: false,
        },
        expected: None,
        force: true,
        roundtrip_warning: false,
    }
}
#[test]
fn raw_utf8_bytes_survive_save_and_line_ending_conversion() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    let b = buffer(b"Yix\x80kbY\x1babc");
    save_file(
        &path,
        &b.snapshot(),
        &options(Encoding::Utf8, FileFormat::Dos),
    )
    .unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"Yix\x80kbY\x1babc\r\n");
}
#[test]
fn an_unconvertible_raw_byte_does_not_overwrite_an_existing_file() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    for encoding in [Encoding::Cp932, Encoding::EucJp] {
        std::fs::write(&path, b"SAFE\n").unwrap();
        assert!(
            save_file(
                &path,
                &buffer(b"x\x80").snapshot(),
                &options(encoding, FileFormat::Unix)
            )
            .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"SAFE\n");
    }
}
#[test]
fn euc_jp_encodes_unicode_c1_as_observed_in_vim() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    save_file(
        &path,
        &buffer("x\u{80}".as_bytes()).snapshot(),
        &options(Encoding::EucJp, FileFormat::Unix),
    )
    .unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"x\x80\n");
}

#[test]
fn cp932_rejects_unicode_c1_without_modifying_the_target() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    std::fs::write(&path, b"SAFE\n").unwrap();
    assert!(
        save_file(
            &path,
            &buffer("x\u{80}".as_bytes()).snapshot(),
            &options(Encoding::Cp932, FileFormat::Unix)
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), b"SAFE\n");
}

#[test]
fn euc_jp_c1_controls_match_all_thirty_two_native_observations() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    for value in 0x80..=0x9f {
        std::fs::write(&path, b"SAFE\n").unwrap();
        let text = format!("a{}bc", char::from(value));
        let result = save_file(
            &path,
            &buffer(text.as_bytes()).snapshot(),
            &options(Encoding::EucJp, FileFormat::Unix),
        );
        if matches!(value, 0x8e | 0x8f) {
            assert!(result.is_err(), "{value:02x}");
            assert_eq!(std::fs::read(&path).unwrap(), b"SAFE\n");
        } else {
            result.unwrap();
            assert_eq!(
                std::fs::read(&path).unwrap(),
                vec![b'a', value, b'b', b'c', b'\n']
            );
        }
    }
}
