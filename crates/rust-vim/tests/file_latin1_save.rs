use rust_vim::fileio::save_file;
use rv_core::{Buffer, Encoding, FileOptions, WriteOptions};

#[test]
fn latin1_file_save_protects_the_original_against_unrepresentable_unicode() {
    let dir = tempfile::tempdir().unwrap();
    let snapshot = Buffer::new("日本".into()).snapshot();
    for force in [false, true] {
        let path = dir.path().join(if force { "existing" } else { "new" });
        if force {
            std::fs::write(&path, b"sentinel").unwrap();
        }
        let options = WriteOptions {
            append: false,
            binary: false,
            format: FileOptions {
                encoding: Encoding::Latin1,
                bom: true,
                ..Default::default()
            },
            expected: None,
            force,
            roundtrip_warning: false,
        };
        assert!(save_file(&path, &snapshot, &options).is_err());
        if force {
            assert_eq!(std::fs::read(&path).unwrap(), b"sentinel");
        } else {
            assert!(!path.exists());
        }
    }
}

#[test]
fn strict_latin1_checks_the_value_of_complete_native_utf8_units() {
    use rust_vim::fileio::encode_output;
    use rv_core::ByteText;
    let options = FileOptions {
        encoding: Encoding::Latin1,
        endofline: false,
        ..Default::default()
    };
    assert!(
        encode_output(
            ByteText::from_bytes(b"\xed\xa0\x80"),
            options.clone(),
            false
        )
        .is_err()
    );
    assert_eq!(
        encode_output(ByteText::from_bytes(b"\xc1\xa1"), options, false).unwrap(),
        b"a"
    );
}

#[test]
fn latin1_file_save_writes_each_standalone_raw_byte_without_corrupting_its_prefix() {
    use rv_core::ByteText;
    for source in [b"A\xc0".as_slice(), b"A\xf0\x80\x80".as_slice()] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output");
        std::fs::write(&path, b"sentinel").unwrap();
        let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(source), false).snapshot();
        let options = WriteOptions {
            append: false,
            binary: false,
            format: FileOptions {
                encoding: Encoding::Latin1,
                endofline: false,
                ..Default::default()
            },
            expected: None,
            force: true,
            roundtrip_warning: false,
        };
        save_file(&path, &snapshot, &options).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), source);
    }
}
