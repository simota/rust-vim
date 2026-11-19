use rust_vim::fileio::{decode_configured, encode_output};
use rv_core::Encoding;
use rv_engine::FileIoOptions;

fn request(name: &str) -> FileIoOptions {
    FileIoOptions {
        encoding: Some(Encoding::Named(name.into())),
        ..Default::default()
    }
}
#[test]
fn canonical_utf16_defaults_to_big_endian_without_adding_a_bom() {
    let decoded = decode_configured(b"\0A\0\n", request("utf-16"));
    assert_eq!(decoded.text.as_str(), "A");
    assert!(!decoded.options.bom);
    assert_eq!(
        encode_output(decoded.text, decoded.options, false).unwrap(),
        b"\0A\0\n"
    );
}
#[test]
fn utf16le_bom_is_metadata_and_roundtrips_in_its_declared_endian() {
    let source = b"\xff\xfeA\0\n\0";
    let decoded = decode_configured(source, request("utf-16le"));
    assert_eq!(decoded.text.as_str(), "A");
    assert!(decoded.options.bom);
    assert_eq!(
        encode_output(decoded.text, decoded.options, false).unwrap(),
        source
    );
}
#[test]
fn ucs2_preserves_surrogate_codepoints_as_native_utf8_units() {
    let source = b"\x3d\xd8\0\xde\n\0";
    let decoded = decode_configured(source, request("ucs-2le"));
    assert_eq!(decoded.text.to_bytes(), b"\xed\xa0\xbd\xed\xb8\x80");
    assert!(!decoded.roundtrip_warning);
    assert_eq!(
        encode_output(decoded.text, decoded.options, false).unwrap(),
        source
    );
}

#[test]
fn unrepresentable_ucs2_save_keeps_the_target_even_when_forced() {
    use rust_vim::fileio::save_file;
    use rv_core::{Buffer, FileOptions, WriteOptions};
    let dir = tempfile::tempdir().unwrap();
    let snapshot = Buffer::new("😀".into()).snapshot();
    for name in ["ucs-2", "ucs-2le"] {
        let path = dir.path().join(name);
        std::fs::write(&path, b"sentinel").unwrap();
        let options = WriteOptions {
            append: false,
            binary: false,
            format: FileOptions {
                encoding: Encoding::Named(name.into()),
                ..Default::default()
            },
            expected: None,
            force: true,
            roundtrip_warning: false,
        };
        assert!(save_file(&path, &snapshot, &options).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"sentinel");
    }
}

#[test]
fn loaded_bom_only_unicode_files_keep_physical_metadata_and_are_logically_empty() {
    use rust_vim::fileio::load_file_configured;
    for (name, source) in [
        ("utf-16", b"\xfe\xff".as_slice()),
        ("utf-16le", b"\xff\xfe"),
        ("ucs-4", b"\0\0\xfe\xff"),
        ("ucs-4le", b"\xff\xfe\0\0"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("source");
        std::fs::write(&path, source).unwrap();
        let loaded = load_file_configured(&path, request(name)).unwrap();
        assert!(loaded.text.is_empty());
        assert!(loaded.options.bom);
        assert_eq!(loaded.meta.as_ref().unwrap().len, source.len() as u64);
        assert!(loaded.is_empty_file(), "{name}");
    }
}

#[test]
fn retained_unconverted_suffix_does_not_select_the_fileformat() {
    use rv_core::FileFormat;
    use rv_engine::BadCharBehavior;
    for name in ["ucs-4", "ucs-4le"] {
        let decoded = decode_configured(
            b"A\r\nB\r\n",
            FileIoOptions {
                bad_char: Some(BadCharBehavior::Keep),
                ..request(name)
            },
        );
        assert_eq!(decoded.options.format, FileFormat::Unix, "{name}");
        assert!(decoded.text.to_bytes().ends_with(b"\r"));
        assert!(decoded.options.endofline);
    }
}
