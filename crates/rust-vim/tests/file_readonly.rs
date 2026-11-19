use rust_vim::fileio::load_file;
use std::os::unix::fs::PermissionsExt;

#[test]
fn readonly_access_is_owned_by_the_successful_load_without_roundtrip_warning() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("input");
    std::fs::write(&path, b"abc\n").unwrap();
    for mode in [0o644, 0o444, 0o464, 0o644] {
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        let expected_readonly =
            mode == 0o444 || std::fs::OpenOptions::new().write(true).open(&path).is_err();
        let loaded = load_file(&path).unwrap();
        assert_eq!(loaded.readonly, expected_readonly, "{mode:o}");
        assert!(!loaded.roundtrip_warning);
        assert_eq!(loaded.text, "abc".into());
        assert_eq!(std::fs::read(&path).unwrap(), b"abc\n");
    }
}

#[test]
fn a_new_missing_file_is_writable() {
    let directory = tempfile::tempdir().unwrap();
    let loaded = load_file(&directory.path().join("missing")).unwrap();
    assert!(!loaded.readonly);
    assert!(loaded.meta.is_none());
}

#[test]
fn saving_still_checks_physical_access_when_logical_readonly_is_overridden() {
    use rust_vim::fileio::{file_write_initializes, save_file};
    use rv_core::{Buffer, WriteOptions};
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("input");
    std::fs::write(&path, b"original\n").unwrap();
    for mode in [0o644, 0o444, 0o464, 0o644] {
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        std::fs::write(&path, b"original\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        let expected_readonly =
            mode == 0o444 || std::fs::OpenOptions::new().write(true).open(&path).is_err();
        let loaded = load_file(&path).unwrap();
        let options = WriteOptions {
            append: false,
            binary: false,
            format: loaded.options,
            expected: loaded.meta,
            force: false,
            roundtrip_warning: false,
        };
        let initialized = file_write_initializes(&path, &options);
        let result = save_file(&path, &Buffer::new("changed".into()).snapshot(), &options);
        assert_eq!(result.is_err(), expected_readonly, "{mode:o}");
        assert_eq!(initialized, !expected_readonly, "{mode:o}");
        assert_eq!(
            std::fs::read(&path).unwrap(),
            if expected_readonly {
                b"original\n".as_slice()
            } else {
                b"changed\n".as_slice()
            }
        );
    }
}
