use rust_vim::fileio::{load_file, save_file};
use rv_core::{Buffer, WriteOptions};
fn options(path: &std::path::Path) -> WriteOptions {
    let loaded = load_file(path).unwrap();
    WriteOptions {
        append: false,
        binary: false,
        format: loaded.options,
        expected: loaded.meta,
        force: false,
        roundtrip_warning: loaded.roundtrip_warning,
    }
}

#[test]
fn save_restores_crlf_permissions_and_returns_metadata() {
    use std::os::unix::fs::PermissionsExt;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    std::fs::write(&path, b"old\r\n").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
    let saved = save_file(
        &path,
        &Buffer::new("new\nline".into()).snapshot(),
        &options(&path),
    )
    .unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"new\r\nline\r\n");
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o640
    );
    assert_eq!(saved.meta.len, 11);
}

#[test]
fn external_change_is_refused_unless_forced() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    std::fs::write(&path, b"old").unwrap();
    let mut options = options(&path);
    std::fs::write(&path, b"externally changed").unwrap();
    let snapshot = Buffer::new("new".into()).snapshot();
    assert!(save_file(&path, &snapshot, &options).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"externally changed");
    options.force = true;
    save_file(&path, &snapshot, &options).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"new");
}

#[test]
fn forced_append_creation_preserves_a_concurrently_created_destination() {
    use rust_vim::fileio::{SaveStage, save_file_with_hook};

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("out");
    let options = WriteOptions {
        append: true,
        force: true,
        binary: false,
        expected: None,
        roundtrip_warning: false,
        format: Default::default(),
    };
    let result = save_file_with_hook(
        &path,
        &Buffer::new("new".into()).snapshot(),
        &options,
        |stage| {
            if stage == SaveStage::PermissionsCopied {
                std::fs::write(&path, b"external bytes")?;
            }
            Ok(())
        },
    );
    assert!(result.is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"external bytes");
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[test]
fn save_follows_symlink_and_preserves_the_link() {
    use std::os::unix::fs::symlink;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    let link = directory.path().join("link");
    std::fs::write(&path, b"old").unwrap();
    symlink("file", &link).unwrap();
    save_file(
        &link,
        &Buffer::new("new".into()).snapshot(),
        &options(&link),
    )
    .unwrap();
    assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(std::fs::read(&path).unwrap(), b"new");
}

#[test]
fn precommit_errors_preserve_original_and_cleanup_temporary_file() {
    use rust_vim::fileio::{SaveStage, save_file_with_hook};
    for stage in [
        SaveStage::TempCreated,
        SaveStage::DataWritten,
        SaveStage::DataSynced,
        SaveStage::PermissionsCopied,
    ] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("file");
        std::fs::write(&path, b"original").unwrap();
        let result = save_file_with_hook(
            &path,
            &Buffer::new("new".into()).snapshot(),
            &options(&path),
            |current| {
                if current == stage {
                    Err(std::io::Error::other("injected"))
                } else {
                    Ok(())
                }
            },
        );
        assert!(result.is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"original");
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
    }
}

#[test]
fn creating_a_missing_symlink_target_preserves_link() {
    use std::os::unix::fs::symlink;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("new");
    let link = directory.path().join("link");
    symlink("new", &link).unwrap();
    save_file(
        &link,
        &Buffer::new("new".into()).snapshot(),
        &options(&link),
    )
    .unwrap();
    assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(std::fs::read(&path).unwrap(), b"new\n");
}

#[test]
fn warning_requires_force_and_encoding_error_keeps_original() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cp932");
    std::fs::write(&path, b"\x87\x90").unwrap();
    let options = options(&path);
    assert!(save_file(&path, &Buffer::new("x".into()).snapshot(), &options).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"\x87\x90");
    let mut options = options;
    options.force = true;
    assert!(save_file(&path, &Buffer::new("😀".into()).snapshot(), &options).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"\x87\x90");
}

#[test]
fn hardlinks_are_not_accidentally_replaced_by_atomic_rename() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    let link = directory.path().join("hard");
    std::fs::write(&path, b"original").unwrap();
    std::fs::hard_link(&path, &link).unwrap();
    use std::os::unix::fs::MetadataExt;
    let inode = std::fs::metadata(&path).unwrap().ino();
    save_file(
        &path,
        &Buffer::new("new".into()).snapshot(),
        &options(&path),
    )
    .unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"new");
    assert_eq!(std::fs::read(&link).unwrap(), b"new");
    assert_eq!(std::fs::metadata(&path).unwrap().ino(), inode);
    assert_eq!(std::fs::metadata(&link).unwrap().ino(), inode);
    assert_eq!(std::fs::metadata(&path).unwrap().nlink(), 2);
}

#[test]
fn forced_termination_preserves_complete_contents() {
    use rust_vim::fileio::{SaveStage, save_file_with_hook};
    use std::io::{BufRead, Write};
    if let Ok(stage) = std::env::var("RUST_VIM_SAVE_CRASH_STAGE") {
        let path = std::path::PathBuf::from(std::env::var_os("RUST_VIM_SAVE_CRASH_PATH").unwrap());
        save_file_with_hook(
            &path,
            &Buffer::new("new".repeat(1024)).snapshot(),
            &options(&path),
            |current| {
                if format!("{current:?}") == stage {
                    println!("SAVE-STAGE");
                    std::io::stdout().flush().unwrap();
                    loop {
                        std::thread::park();
                    }
                }
                Ok(())
            },
        )
        .unwrap();
        panic!("stage not reached");
    }
    for stage in [
        SaveStage::TempCreated,
        SaveStage::DataWritten,
        SaveStage::DataSynced,
        SaveStage::PermissionsCopied,
        SaveStage::Renamed,
        SaveStage::DirectorySynced,
    ] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("file");
        std::fs::write(&path, b"original").unwrap();
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "forced_termination_preserves_complete_contents",
                "--nocapture",
            ])
            .env("RUST_VIM_SAVE_CRASH_STAGE", format!("{stage:?}"))
            .env("RUST_VIM_SAVE_CRASH_PATH", &path)
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let stdout = child.stdout.take().unwrap();
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(stdout).lines() {
                if line.unwrap().contains("SAVE-STAGE") {
                    sender.send(()).unwrap();
                    break;
                }
            }
        });
        let reached = receiver.recv_timeout(std::time::Duration::from_secs(5));
        child.kill().unwrap();
        assert!(!child.wait().unwrap().success());
        reached.expect("save stage reached");
        let expected = if matches!(stage, SaveStage::Renamed | SaveStage::DirectorySynced) {
            "new".repeat(1024).into_bytes()
        } else {
            b"original".to_vec()
        };
        assert_eq!(std::fs::read(&path).unwrap(), expected, "{stage:?}");
    }
}

#[test]
fn saved_metadata_distinguishes_creation_from_replacement_and_direct_write() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    let snapshot = Buffer::new("new".into()).snapshot();
    let created = save_file(&path, &snapshot, &options(&path)).unwrap();
    assert!(created.new_file);
    assert_eq!(std::fs::read(&path).unwrap(), b"new\n");
    let replaced = save_file(&path, &snapshot, &options(&path)).unwrap();
    assert!(!replaced.new_file);
    let linked = directory.path().join("linked");
    std::fs::hard_link(&path, &linked).unwrap();
    let direct = save_file(&path, &snapshot, &options(&path)).unwrap();
    assert!(!direct.new_file);
    assert_eq!(std::fs::read(&linked).unwrap(), b"new\n");
}

#[test]
fn new_files_take_their_mode_from_the_umask() {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let directory = tempfile::tempdir().unwrap();
    // The mode an ordinary 0666 creation gets here, without touching the
    // process-wide umask that other tests share.
    let probe = directory.path().join("probe");
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o666)
        .open(&probe)
        .unwrap();
    let expected = std::fs::metadata(&probe).unwrap().permissions().mode() & 0o7777;
    for append in [false, true] {
        let path = directory.path().join(format!("new-{append}"));
        let options = WriteOptions {
            append,
            force: append,
            ..options(&path)
        };
        let saved = save_file(&path, &Buffer::new("text".into()).snapshot(), &options).unwrap();
        assert!(saved.new_file);
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o7777,
            expected,
            "append={append}"
        );
    }
}

#[test]
fn replacing_a_file_keeps_its_owner_and_group() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("shared");
    std::fs::write(&path, b"old\n").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o660)).unwrap();
    let mine = std::fs::metadata(&path).unwrap();
    // Without privileges (or with the ids unmapped in a user namespace) no
    // other owner can be given, so this then only checks that we keep ours.
    let (uid, gid) = if std::os::unix::fs::chown(&path, Some(12345), Some(23456)).is_ok() {
        (12345, 23456)
    } else {
        (mine.uid(), mine.gid())
    };
    save_file(
        &path,
        &Buffer::new("new".into()).snapshot(),
        &options(&path),
    )
    .unwrap();
    let saved = std::fs::metadata(&path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"new\n");
    assert_eq!((saved.uid(), saved.gid()), (uid, gid));
    assert_eq!(saved.mode() & 0o7777, 0o660);
}

#[test]
fn the_root_directory_is_reported_instead_of_panicking() {
    let root = std::path::Path::new("/");
    assert!(load_file(root).is_err());
    for append in [false, true] {
        let options = WriteOptions {
            append,
            binary: false,
            format: Default::default(),
            expected: None,
            force: true,
            roundtrip_warning: false,
        };
        let error = save_file(root, &Buffer::new("x".into()).snapshot(), &options).unwrap_err();
        assert!(!error.0.is_empty(), "append={append}");
    }
}

const FALLBACK_TARGET: &str = "RUST_VIM_TEST_FOREIGN_OWNER_TARGET";

/// Runs the save as an unprivileged child, which cannot hand the replacement
/// back to root and so must write the writable file in place.
#[test]
fn a_file_whose_owner_cannot_be_kept_is_written_in_place() {
    use std::os::unix::{fs::MetadataExt, fs::PermissionsExt, process::CommandExt};
    if let Some(target) = std::env::var_os(FALLBACK_TARGET) {
        let path = std::path::PathBuf::from(target);
        save_file(
            &path,
            &Buffer::new("new".into()).snapshot(),
            &options(&path),
        )
        .unwrap();
        return;
    }
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("foreign");
    std::fs::write(&path, b"old\n").unwrap();
    if std::fs::metadata(&path).unwrap().uid() != 0 {
        return; // Needs root to create a file another user cannot own.
    }
    std::fs::set_permissions(directory.path(), std::fs::Permissions::from_mode(0o777)).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666)).unwrap();
    let before = std::fs::metadata(&path).unwrap();
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "a_file_whose_owner_cannot_be_kept_is_written_in_place",
            "--test-threads=1",
        ])
        .env(FALLBACK_TARGET, &path)
        .uid(65534)
        .gid(65534)
        .status()
        .unwrap();
    assert!(status.success());
    let after = std::fs::metadata(&path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"new\n");
    assert_eq!((after.uid(), after.gid()), (before.uid(), before.gid()));
    assert_eq!((after.dev(), after.ino()), (before.dev(), before.ino()));
    assert_eq!(after.mode() & 0o7777, 0o666);
    let leftovers: Vec<_> = std::fs::read_dir(directory.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .filter(|name| name != "foreign")
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}
