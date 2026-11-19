use rust_vim::fileio::{file_write_initializes, preflight_file_write, save_file};
use rv_core::{Buffer, FileOptions, WriteOptions};
use std::{
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt},
};

#[test]
fn failed_copy_writes_keep_native_diagnostics_and_leave_targets_untouched() {
    if fs::metadata("/proc/self").unwrap().uid() == 0 {
        use std::os::unix::process::CommandExt;
        assert!(
            std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "failed_copy_writes_keep_native_diagnostics_and_leave_targets_untouched",
                    "--nocapture"
                ])
                .uid(65534)
                .gid(65534)
                .status()
                .unwrap()
                .success()
        );
        return;
    }
    let directory = tempfile::tempdir().unwrap();
    let existing = directory.path().join("existing");
    let folder = directory.path().join("directory");
    let denied = directory.path().join("denied");
    fs::write(&existing, b"untouched\n").unwrap();
    fs::create_dir(&folder).unwrap();
    fs::create_dir(&denied).unwrap();
    fs::set_permissions(&denied, fs::Permissions::from_mode(0o500)).unwrap();
    for (path, force, initialized, expected) in [
        (
            existing.clone(),
            false,
            false,
            "E13: File exists (add ! to override)".to_owned(),
        ),
        (
            folder.clone(),
            false,
            false,
            format!("E17: \"{}\" is a directory", folder.display()),
        ),
        (
            folder.clone(),
            true,
            true,
            format!("E502: \"{}\" is a directory", folder.display()),
        ),
    ]
    .into_iter()
    .chain([false, true].into_iter().flat_map(|force| {
        [directory.path().join("missing/file"), denied.join("file")].map(|path| {
            let message = format!("\"{}\" E212: Can't open file for writing", path.display());
            (path, force, true, message)
        })
    })) {
        let options = WriteOptions {
            append: false,
            binary: false,
            format: FileOptions::default(),
            expected: None,
            force,
            roundtrip_warning: false,
        };
        assert_eq!(
            file_write_initializes(&path, &options),
            initialized,
            "{}",
            path.display()
        );
        let preflight = preflight_file_write(&path, &options);
        if initialized {
            assert!(preflight.is_ok());
        } else {
            assert_eq!(preflight.unwrap_err().0, expected);
        }
        let error = save_file(
            &path,
            &Buffer::new("replacement".into()).snapshot(),
            &options,
        )
        .unwrap_err();
        assert_eq!(error.0, expected);
        assert_eq!(fs::read(&existing).unwrap(), b"untouched\n");
        assert!(fs::read_dir(&folder).unwrap().next().is_none());
        assert!(fs::read_dir(&denied).unwrap().next().is_none());
        assert!(!directory.path().join("missing").exists());
        assert_eq!(
            fs::metadata(&denied).unwrap().permissions().mode() & 0o777,
            0o500
        );
    }
    let options = WriteOptions {
        append: false,
        binary: false,
        format: FileOptions {
            encoding: rv_core::Encoding::Named("not-a-codec".into()),
            ..FileOptions::default()
        },
        expected: None,
        force: false,
        roundtrip_warning: false,
    };
    assert_eq!(
        preflight_file_write(&existing, &options).unwrap_err().0,
        "E13: File exists (add ! to override)"
    );
    assert!(
        save_file(
            &existing,
            &Buffer::new("replacement".into()).snapshot(),
            &options
        )
        .unwrap_err()
        .0
        .contains("E213")
    );
    assert_eq!(fs::read(&existing).unwrap(), b"untouched\n");
}
