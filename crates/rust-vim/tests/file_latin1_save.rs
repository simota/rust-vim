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
fn unusable_latin1_save_destinations_report_opening_errors_before_strict_conversion() {
    use rust_vim::fileio::save_file_with_hook;
    use std::{
        fs,
        os::unix::fs::{PermissionsExt, symlink},
    };

    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fs::write(root.join("plain"), b"sentinel").unwrap();
    fs::create_dir(root.join("directory")).unwrap();
    symlink("missing/child", root.join("link")).unwrap();
    let protected = root.join("protected");
    fs::create_dir(&protected).unwrap();
    fs::set_permissions(&protected, fs::Permissions::from_mode(0o500)).unwrap();
    symlink("protected/child", root.join("protected-link")).unwrap();
    let writable = match fs::File::create(protected.join("permission-probe")) {
        Ok(file) => {
            drop(file);
            fs::remove_file(protected.join("permission-probe")).unwrap();
            true
        }
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => false,
        Err(error) => panic!("permission probe: {error}"),
    };
    let snapshot = Buffer::new("😀".into()).snapshot();
    let conversion = "文字コードで表現できない文字があります";

    for (relative, force, append, code) in [
        ("missing/child", false, false, "E212:"),
        ("missing/child", true, false, "E212:"),
        ("plain/child", false, false, "E212:"),
        ("plain/child", true, false, "E212:"),
        ("link", false, false, "E166:"),
        ("link", true, false, "E166:"),
        ("directory", false, false, "E17:"),
        ("directory", true, false, "E502:"),
        (
            "protected/child",
            false,
            false,
            if writable { conversion } else { "E212:" },
        ),
        (
            "protected-link",
            true,
            false,
            if writable { conversion } else { "E166:" },
        ),
        (
            "protected/child",
            true,
            true,
            if writable { conversion } else { "E212:" },
        ),
        (
            "protected-link",
            true,
            true,
            if writable { conversion } else { "E166:" },
        ),
    ] {
        let options = WriteOptions {
            append,
            binary: false,
            format: FileOptions {
                encoding: Encoding::Latin1,
                ..Default::default()
            },
            expected: None,
            force,
            roundtrip_warning: false,
        };
        let error = save_file_with_hook(&root.join(relative), &snapshot, &options, |stage| {
            panic!("unexpected write stage {stage:?} for {relative}")
        })
        .unwrap_err();
        assert!(
            error.0.contains(code),
            "{relative} {force} {append}: {error:?}"
        );
    }
    assert!(!root.join("missing").exists());
    assert_eq!(fs::read(root.join("plain")).unwrap(), b"sentinel");
    assert_eq!(fs::read_dir(root.join("directory")).unwrap().count(), 0);
    assert_eq!(fs::read_dir(protected).unwrap().count(), 0);
    assert_eq!(
        fs::read_link(root.join("link")).unwrap(),
        std::path::Path::new("missing/child")
    );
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
