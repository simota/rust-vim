use rust_vim::fileio::{
    RecoveryStage, SaveStage, load_file, recover_file, recover_file_with_hook, save_file_with_hook,
};
use rv_core::{Buffer, WriteOptions};
use std::{
    fs,
    io::{BufRead, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::Duration,
};
const OLD: &[u8] = b"original\r\nJapanese \xe6\x97\xa5\xe6\x9c\xac\r\n";
struct ChildGuard(Child);
impl Drop for ChildGuard {
    fn drop(&mut self) {
        if self.0.try_wait().unwrap().is_none() {
            self.0.kill().unwrap();
            self.0.wait().unwrap();
        }
    }
}
fn child(path: &Path, action: &str, stage: &str) -> ChildGuard {
    let mut child = ChildGuard(
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "save_and_recovery_crashes_keep_a_complete_original",
                "--nocapture",
            ])
            .env("RV_RECOVERY_PATH", path)
            .env("RV_RECOVERY_ACTION", action)
            .env("RV_RECOVERY_STAGE", stage)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let output = child.0.stdout.take().unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::BufReader::new(output).lines() {
            if line.unwrap().contains("SAVE-STAGE") {
                sender.send(()).unwrap();
                break;
            }
        }
    });
    receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("stage reached");
    child
}
fn crash(path: &Path, action: &str, stage: &str) {
    let mut child = child(path, action, stage);
    child.0.kill().unwrap();
    assert!(!child.0.wait().unwrap().success());
}
fn ready(path: &Path) {
    fs::write(path, OLD.repeat(20_000)).unwrap();
    fs::hard_link(path, path.with_extension("link")).unwrap();
    crash(path, "save", "DirectChunkWritten");
}
#[test]
fn save_and_recovery_crashes_keep_a_complete_original() {
    if let Some(path) = std::env::var_os("RV_RECOVERY_PATH") {
        let path = PathBuf::from(path);
        let stage = std::env::var("RV_RECOVERY_STAGE").unwrap();
        let hook = |current: String| {
            if current == stage {
                println!("SAVE-STAGE");
                std::io::stdout().flush().unwrap();
                loop {
                    std::thread::park();
                }
            }
            Ok(())
        };
        let loaded = load_file(&path).unwrap();
        if std::env::var("RV_RECOVERY_ACTION").unwrap() == "save" {
            save_file_with_hook(
                &path,
                &Buffer::new("new".repeat(100_000)).snapshot(),
                &WriteOptions {
                    append: false,
                    binary: false,
                    format: loaded.options,
                    expected: loaded.meta,
                    force: false,
                    roundtrip_warning: false,
                },
                |stage| hook(format!("{stage:?}")),
            )
            .unwrap();
        } else {
            recover_file_with_hook(&path, loaded.recovery.as_ref().unwrap(), 0, |stage| {
                hook(format!("{stage:?}"))
            })
            .unwrap();
        }
        panic!("stage not reached");
    }
    for stage in [
        SaveStage::ReadySynced,
        SaveStage::TargetTruncated,
        SaveStage::DirectChunkWritten,
        SaveStage::DirectDataSynced,
    ] {
        use std::os::unix::fs::MetadataExt;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("file");
        fs::write(&path, OLD.repeat(20_000)).unwrap();
        fs::hard_link(&path, path.with_extension("link")).unwrap();
        let inode = fs::metadata(&path).unwrap().ino();
        crash(&path, "save", &format!("{stage:?}"));
        let partial = fs::read(&path).unwrap();
        let loaded = load_file(&path).unwrap();
        let recovery = loaded.recovery.unwrap();
        assert_eq!(
            rust_vim::fileio::encode(&loaded.text, loaded.options).unwrap(),
            OLD.repeat(20_000)
        );
        assert_eq!(
            fs::read(&path).unwrap(),
            partial,
            "loading must not overwrite"
        );
        for stage in [
            RecoveryStage::TargetTruncated,
            RecoveryStage::ChunkWritten,
            RecoveryStage::DataSynced,
        ] {
            crash(&path, "recover", &format!("{stage:?}"));
            assert_eq!(
                fs::read(recovery.backup.join("original")).unwrap(),
                OLD.repeat(20_000)
            );
            assert!(load_file(&path).unwrap().recovery.is_some());
        }
        let current = load_file(&path).unwrap().recovery.unwrap();
        recover_file(&path, &current, 0).unwrap();
        assert_eq!(fs::read(&path).unwrap(), OLD.repeat(20_000));
        assert_eq!(
            fs::read(path.with_extension("link")).unwrap(),
            OLD.repeat(20_000)
        );
        assert_eq!(fs::metadata(&path).unwrap().ino(), inode);
        assert!(load_file(&path).unwrap().recovery.is_none());
        assert!(!recovery.backup.exists());
    }
}
#[test]
fn recovery_refuses_external_changes_replaced_inodes_and_corrupt_backups() {
    for change in ["external", "replace", "corrupt"] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("file");
        ready(&path);
        let recovery = load_file(&path).unwrap().recovery.unwrap();
        match change {
            "external" => fs::write(&path, b"external change").unwrap(),
            "replace" => {
                fs::rename(&path, path.with_extension("moved")).unwrap();
                fs::write(&path, b"replacement").unwrap();
            }
            _ => {
                let mut bytes = fs::read(recovery.backup.join("original")).unwrap();
                bytes[0] ^= 1;
                fs::write(recovery.backup.join("original"), bytes).unwrap();
            }
        }
        let before = fs::read(&path).unwrap();
        assert!(recover_file(&path, &recovery, 0).is_err());
        assert_eq!(fs::read(&path).unwrap(), before);
        assert!(recovery.backup.join("original").exists());
    }
}
#[test]
fn live_writer_blocks_loading_and_force_does_not_overwrite_pending_recovery() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    fs::write(&path, OLD).unwrap();
    fs::hard_link(&path, path.with_extension("link")).unwrap();
    let mut writer = child(&path, "save", "ReadySynced");
    assert!(load_file(&path).is_err());
    writer.0.kill().unwrap();
    writer.0.wait().unwrap();
    let loaded = load_file(&path).unwrap();
    assert!(loaded.recovery.is_some());
    assert!(
        rust_vim::fileio::save_file(
            &path,
            &Buffer::new("other".into()).snapshot(),
            &WriteOptions {
                append: false,
                binary: false,
                format: loaded.options,
                expected: loaded.meta,
                force: true,
                roundtrip_warning: false
            }
        )
        .is_err()
    );
    assert_eq!(fs::read(&path).unwrap(), OLD);
}

#[test]
fn recover_command_restores_and_edits_a_real_file_on_a_pty() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    ready(&path);
    let status = Command::new("python3")
        .args(["scripts/pty-recover.py", env!("CARGO_BIN_EXE_rust-vim")])
        .arg(&path)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(
        fs::read(&path).unwrap(),
        [b"X".as_slice(), &OLD.repeat(20_000)].concat()
    );
    assert_eq!(
        fs::read(path.with_extension("link")).unwrap(),
        fs::read(&path).unwrap()
    );
    assert!(load_file(&path).unwrap().recovery.is_none());
}

#[test]
fn committed_recovery_can_be_interrupted_without_loading_an_incomplete_backup() {
    for stage in [RecoveryStage::Committed, RecoveryStage::Completed] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("file");
        ready(&path);
        crash(&path, "recover", &format!("{stage:?}"));
        assert_eq!(fs::read(&path).unwrap(), OLD.repeat(20_000));
        assert!(load_file(&path).unwrap().recovery.is_none());
    }
}

#[test]
fn recovery_resolves_symlinks_and_same_directory_hardlink_aliases() {
    use std::os::unix::fs::symlink;
    for symlink_alias in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("file");
        ready(&path);
        let alias = if symlink_alias {
            let alias = directory.path().join("sym");
            symlink("file", &alias).unwrap();
            alias
        } else {
            path.with_extension("link")
        };
        let recovery = load_file(&alias).unwrap().recovery.unwrap();
        recover_file(&alias, &recovery, 0).unwrap();
        assert_eq!(fs::read(&path).unwrap(), OLD.repeat(20_000));
        if symlink_alias {
            assert!(fs::symlink_metadata(&alias).unwrap().is_symlink());
        }
    }
}

#[test]
fn older_backups_without_a_ready_record_are_reported_without_overwriting_data() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file");
    ready(&path);
    let recovery = load_file(&path).unwrap().recovery.unwrap();
    fs::remove_file(recovery.backup.join("ready")).unwrap();
    fs::remove_file(recovery.backup.join("lock")).unwrap();
    let before = fs::read(&path).unwrap();
    assert!(matches!(load_file(&path), Err(error) if error.0.contains("旧形式")));
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(
        fs::read(recovery.backup.join("original")).unwrap(),
        OLD.repeat(20_000)
    );
}

#[test]
fn recovery_checks_temporary_backups_when_the_target_parent_cannot_be_listed() {
    use std::os::unix::{
        fs::{MetadataExt, PermissionsExt},
        process::CommandExt,
    };
    const MARKER: &str = "RV_UNLISTABLE_RECOVERY_CHILD";
    if fs::metadata("/proc/self").unwrap().uid() == 0
        && !std::env::args()
            .collect::<Vec<_>>()
            .windows(2)
            .any(|args| args == ["--skip", MARKER])
    {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "recovery_checks_temporary_backups_when_the_target_parent_cannot_be_listed",
                "--skip",
                MARKER,
            ])
            .gid(65534)
            .uid(65534)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }
    let directory = tempfile::tempdir().unwrap();
    struct Restore(PathBuf);
    impl Drop for Restore {
        fn drop(&mut self) {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700)).unwrap();
        }
    }
    let _restore = Restore(directory.path().to_owned());
    let path = directory.path().join("file");
    let original = OLD.repeat(20_000);
    fs::write(&path, &original).unwrap();
    fs::hard_link(&path, directory.path().join("alias")).unwrap();
    let expected = load_file(&path).unwrap();
    fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o500)).unwrap();
    crash(&path, "save", "DirectChunkWritten");
    let backup = load_file(&path).unwrap().recovery.unwrap();
    assert_eq!(backup.backup.parent(), Some(std::env::temp_dir().as_path()));
    fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o111)).unwrap();
    let loaded = load_file(&path).unwrap();
    assert_eq!(loaded.text, expected.text);
    assert_eq!(loaded.recovery.as_ref(), Some(&backup));
    let partial = fs::read(&path).unwrap();
    let mut corrupt = original.clone();
    corrupt[0] ^= 1;
    fs::write(backup.backup.join("original"), corrupt).unwrap();
    assert!(load_file(&path).is_err());
    assert_eq!(fs::read(&path).unwrap(), partial);
    fs::write(backup.backup.join("original"), &original).unwrap();
    recover_file(&path, &backup, 0).unwrap();
    assert_eq!(fs::read(&path).unwrap(), original);
    assert!(!backup.backup.exists());
}
