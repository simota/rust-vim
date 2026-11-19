use rust_vim::fileio::{SaveStage, load_file, save_file_with_hook};
use rv_core::{Buffer, WriteOptions};
use std::{
    fs,
    io::{BufRead, Write},
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    path::{Path, PathBuf},
};

fn options(path: &Path) -> WriteOptions {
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
fn stages() -> [SaveStage; 7] {
    [
        SaveStage::BackupCreated,
        SaveStage::BackupWritten,
        SaveStage::BackupSynced,
        SaveStage::ReadySynced,
        SaveStage::TargetTruncated,
        SaveStage::DirectChunkWritten,
        SaveStage::DirectDataSynced,
    ]
}
fn backups(root: &Path) -> Vec<PathBuf> {
    fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.file_name()
                .unwrap()
                .as_bytes()
                .starts_with(b".rust-vim-backup-")
        })
        .collect()
}

#[test]
fn direct_write_errors_restore_original_content_and_links() {
    use std::os::unix::fs::MetadataExt;
    for stage in stages() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("file");
        let link = directory.path().join("link");
        fs::write(&path, b"original").unwrap();
        fs::hard_link(&path, &link).unwrap();
        let inode = fs::metadata(&path).unwrap().ino();
        let error = save_file_with_hook(
            &path,
            &Buffer::new("new".repeat(100_000)).snapshot(),
            &options(&path),
            |current| {
                if current == stage {
                    Err(std::io::Error::other("injected"))
                } else {
                    Ok(())
                }
            },
        )
        .unwrap_err();
        assert!(error.0.contains("injected"), "{error:?}");
        assert_eq!(fs::read(&path).unwrap(), b"original", "{stage:?}");
        assert_eq!(fs::read(&link).unwrap(), b"original", "{stage:?}");
        assert_eq!(fs::metadata(&path).unwrap().ino(), inode);
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 2);
    }
}

#[test]
fn external_changes_during_backup_are_not_overwritten() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    fs::write(&path, b"original").unwrap();
    fs::hard_link(&path, directory.path().join("link")).unwrap();
    let error = save_file_with_hook(
        &path,
        &Buffer::new("new".into()).snapshot(),
        &options(&path),
        |stage| {
            if stage == SaveStage::BackupSynced {
                fs::write(&path, b"external change")?;
            }
            Ok(())
        },
    )
    .unwrap_err();
    assert!(error.0.contains("外部で変更"), "{error:?}");
    assert_eq!(fs::read(&path).unwrap(), b"external change");
    assert!(backups(directory.path()).is_empty());
}

#[test]
fn append_refuses_a_replacement_after_the_backup_is_ready() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    let moved = directory.path().join("moved");
    fs::write(&path, b"original").unwrap();
    let options = WriteOptions {
        append: true,
        force: true,
        ..options(&path)
    };
    let result = save_file_with_hook(
        &path,
        &Buffer::new("new".into()).snapshot(),
        &options,
        |stage| {
            if stage == SaveStage::ReadySynced {
                fs::rename(&path, &moved)?;
                fs::write(&path, b"replacement")?;
            }
            Ok(())
        },
    );
    assert!(result.is_err());
    assert_eq!(fs::read(&path).unwrap(), b"replacement");
    assert_eq!(fs::read(&moved).unwrap(), b"original");
    assert!(backups(directory.path()).is_empty());
}

#[test]
fn append_rollback_preserves_external_changes_to_the_suffix() {
    use std::os::unix::fs::FileExt;

    for (operation, expected) in [
        ("append", b"originalnewexternal".as_slice()),
        ("overwrite", b"originalneX"),
        ("truncate", b"ori"),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("file");
        let link = directory.path().join("link");
        fs::write(&path, b"original").unwrap();
        fs::hard_link(&path, &link).unwrap();
        let options = WriteOptions {
            append: true,
            ..options(&path)
        };
        let error = save_file_with_hook(
            &path,
            &Buffer::new("new".into()).snapshot(),
            &options,
            |stage| {
                if stage != SaveStage::DirectChunkWritten {
                    return Ok(());
                }
                match operation {
                    "append" => fs::OpenOptions::new()
                        .append(true)
                        .open(&link)?
                        .write_all(b"external")?,
                    "overwrite" => fs::OpenOptions::new()
                        .write(true)
                        .open(&link)?
                        .write_all_at(b"X", 10)?,
                    "truncate" => fs::OpenOptions::new().write(true).open(&link)?.set_len(3)?,
                    _ => unreachable!(),
                }
                Err(std::io::Error::other("injected"))
            },
        )
        .unwrap_err();
        assert_eq!(fs::read(&path).unwrap(), expected, "{operation}");
        assert_eq!(fs::read(&link).unwrap(), expected, "{operation}");
        assert!(
            error.0.contains("injected") && error.0.contains("外部で変更"),
            "{error:?}"
        );
        let [backup] = backups(directory.path()).try_into().unwrap();
        assert_eq!(fs::read(backup.join("original")).unwrap(), b"original");
        assert_eq!(load_file(&path).unwrap().recovery.unwrap().backup, backup);
    }
}

#[test]
fn append_rollback_removes_its_own_suffix_after_a_write_error() {
    for failure in [SaveStage::DirectChunkWritten, SaveStage::DirectDataSynced] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("file");
        fs::write(&path, b"original").unwrap();
        let options = WriteOptions {
            append: true,
            ..options(&path)
        };
        let error = save_file_with_hook(
            &path,
            &Buffer::new("new".into()).snapshot(),
            &options,
            |stage| {
                if stage == failure {
                    return Err(std::io::Error::other("injected"));
                }
                Ok(())
            },
        )
        .unwrap_err();
        assert!(error.0.contains("injected"), "{error:?}");
        assert_eq!(fs::read(&path).unwrap(), b"original");
        assert!(backups(directory.path()).is_empty());
    }
}

struct RestoreDirectoryMode(PathBuf);
impl Drop for RestoreDirectoryMode {
    fn drop(&mut self) {
        fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700)).unwrap();
    }
}

#[test]
fn direct_save_crashes_leave_a_complete_old_copy_in_a_durable_backup() {
    direct_save_crash_matrix(
        false,
        false,
        "direct_save_crashes_leave_a_complete_old_copy_in_a_durable_backup",
    );
}

#[test]
fn append_crashes_leave_the_original_prefix_and_allow_rollback() {
    direct_save_crash_matrix(
        true,
        false,
        "append_crashes_leave_the_original_prefix_and_allow_rollback",
    );
}

#[test]
fn write_only_append_preserves_the_mode_and_recovers_after_crashes() {
    direct_save_crash_matrix(
        true,
        true,
        "write_only_append_preserves_the_mode_and_recovers_after_crashes",
    );
}

fn direct_save_crash_matrix(append: bool, write_only: bool, test: &str) {
    use std::io::{Read, Seek};
    use std::os::unix::{fs::MetadataExt, process::CommandExt};
    // コンテナのrootはDACを迂回するため、同じテストを非特権UIDで実行する。
    if fs::metadata("/proc/self").unwrap().uid() == 0 {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test, "--nocapture"])
            .uid(65534)
            .gid(65534)
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    if let Some(path) = std::env::var_os("RUST_VIM_DIRECT_PATH") {
        let path = PathBuf::from(path);
        let stage = std::env::var("RUST_VIM_DIRECT_STAGE").unwrap();
        if stage == "recover" {
            let loaded = load_file(&path).unwrap();
            rust_vim::fileio::recover_file(&path, loaded.recovery.as_ref().unwrap(), 0).unwrap();
            return;
        }
        let options = if write_only {
            WriteOptions {
                append,
                binary: false,
                format: rv_core::FileOptions {
                    endofline: false,
                    ..Default::default()
                },
                expected: None,
                force: false,
                roundtrip_warning: false,
            }
        } else {
            WriteOptions {
                append,
                ..options(&path)
            }
        };
        save_file_with_hook(
            &path,
            &Buffer::new("new".repeat(100_000)).snapshot(),
            &options,
            |current| {
                if stage == "RollbackSynced" && current == SaveStage::DirectChunkWritten {
                    return Err(std::io::Error::other("injected write error"));
                }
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
        assert_eq!(stage, "success");
        return;
    }
    for read_only_directory in [false, true] {
        let stage_names = stages().map(|stage| format!("{stage:?}"));
        for stage in stage_names
            .iter()
            .map(String::as_str)
            .filter(|stage| !append || *stage != "TargetTruncated")
            .chain([
                "CommitMarked",
                "RollbackSynced",
                "DirectCompleted",
                "success",
            ])
        {
            let directory = tempfile::tempdir().unwrap();
            let source = directory.path().join("source");
            let recovery = directory.path().join("recovery");
            fs::create_dir(&source).unwrap();
            fs::create_dir(&recovery).unwrap();
            let path = source.join("file");
            let old = b"original\x00\xff".repeat(20_000);
            fs::write(&path, &old).unwrap();
            let mut reader = fs::File::open(&path).unwrap();
            let mut contents = || {
                reader.rewind().unwrap();
                let mut bytes = Vec::new();
                reader.read_to_end(&mut bytes).unwrap();
                bytes
            };
            if write_only {
                fs::set_permissions(&path, fs::Permissions::from_mode(0o200)).unwrap();
            }
            let _restore_mode = RestoreDirectoryMode(source.clone());
            if read_only_directory {
                fs::set_permissions(&source, fs::Permissions::from_mode(0o500)).unwrap();
                assert!(tempfile::tempfile_in(&source).is_err());
            } else {
                fs::hard_link(&path, source.join("link")).unwrap();
            }
            // 対象ファイルはLatin1へフォールバックするため、出力文字は表現可能。
            let mut child = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", test, "--nocapture"])
                .env("RUST_VIM_DIRECT_PATH", &path)
                .env("RUST_VIM_DIRECT_STAGE", stage)
                .env("TMPDIR", &recovery)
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
            if stage == "success" {
                assert!(child.wait().unwrap().success());
            } else {
                let reached = receiver.recv_timeout(std::time::Duration::from_secs(5));
                child.kill().unwrap();
                assert!(!child.wait().unwrap().success());
                if let Err(error) = reached {
                    let retained = directory.keep();
                    panic!(
                        "save stage reached: {error:?}; stage={stage}; read_only_directory={read_only_directory}; fixture={}",
                        retained.display()
                    );
                }
            }
            let root = if read_only_directory {
                &recovery
            } else {
                &source
            };
            let found = backups(root);
            let current = if write_only {
                assert_eq!(fs::metadata(&path).unwrap().mode() & 0o777, 0o200);
                contents()
            } else {
                fs::read(&path).unwrap()
            };
            let new_bytes = if append {
                current
                    .strip_prefix(old.as_slice())
                    .expect("original prefix")
            } else {
                current.as_slice()
            };
            match stage {
                "BackupCreated" | "BackupWritten" | "BackupSynced" | "ReadySynced"
                | "RollbackSynced" => assert_eq!(current, old),
                "TargetTruncated" => assert!(new_bytes.is_empty()),
                "DirectChunkWritten" => assert!(!new_bytes.is_empty() && new_bytes.len() < 300_000),
                _ => assert_eq!(new_bytes, "new".repeat(100_000).as_bytes()),
            }
            if matches!(stage, "success" | "DirectCompleted") {
                assert!(found.is_empty());
            } else {
                assert_eq!(found.len(), 1);
                assert_eq!(
                    fs::metadata(&found[0]).unwrap().permissions().mode() & 0o777,
                    0o700
                );
                if stage != "BackupCreated" {
                    assert_eq!(fs::read(found[0].join("original")).unwrap(), old);
                    assert_eq!(
                        fs::read(found[0].join("target")).unwrap(),
                        path.as_os_str().as_bytes()
                    );
                }
            }
            if !read_only_directory {
                let link = source.join("link");
                assert_eq!(
                    fs::metadata(&link).unwrap().ino(),
                    fs::metadata(&path).unwrap().ino()
                );
                if !write_only {
                    assert_eq!(fs::read(&link).unwrap(), current);
                }
            }
            if matches!(
                stage,
                "ReadySynced"
                    | "TargetTruncated"
                    | "DirectChunkWritten"
                    | "DirectDataSynced"
                    | "RollbackSynced"
            ) {
                let status = std::process::Command::new(std::env::current_exe().unwrap())
                    .args(["--exact", test])
                    .env("RUST_VIM_DIRECT_PATH", &path)
                    .env("RUST_VIM_DIRECT_STAGE", "recover")
                    .env("TMPDIR", &recovery)
                    .stdout(std::process::Stdio::null())
                    .status()
                    .unwrap();
                assert!(status.success());
                if write_only {
                    assert_eq!(fs::metadata(&path).unwrap().mode() & 0o777, 0o200);
                    assert_eq!(contents(), old);
                } else {
                    assert_eq!(fs::read(&path).unwrap(), old);
                }
                assert!(backups(root).is_empty());
                if !read_only_directory && !write_only {
                    assert_eq!(fs::read(source.join("link")).unwrap(), old);
                }
            }
        }
    }
}
