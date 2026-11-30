use super::saving::{file_meta, resolve};
pub(super) mod save_mode;
use rv_core::{IoError, RecoveryInfo, SavedMeta};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{MetadataExt, PermissionsExt},
    },
    path::{Path, PathBuf},
};
pub(super) fn effective_uid() -> io::Result<u32> {
    #[cfg(target_os = "linux")]
    {
        Ok(fs::metadata("/proc/self")?.uid())
    }
    #[cfg(not(target_os = "linux"))]
    {
        Ok(unsafe { libc::geteuid() })
    }
}
pub(super) fn reopen(file: &File, path: &Path, options: &OpenOptions) -> io::Result<File> {
    #[cfg(target_os = "linux")]
    {
        let _ = path;
        use std::os::fd::AsRawFd;
        options.open(format!("/proc/self/fd/{}", file.as_raw_fd()))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let reopened = options.open(path)?;
        let (held, named) = (file.metadata()?, reopened.metadata()?);
        if held.dev() != named.dev() || held.ino() != named.ino() {
            return Err(io::Error::other("ファイルが置き換えられました"));
        }
        Ok(reopened)
    }
}
const MAGIC: &[u8; 8] = b"RVBACK01";
const HASH_START: u64 = 0xcbf29ce484222325;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecoveryStage {
    PermissionsRaised,
    TargetTruncated,
    ChunkWritten,
    DataSynced,
    Committed,
    Completed,
}
fn checksum(bytes: &[u8], mut hash: u64) -> u64 {
    for &byte in bytes {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
    hash
}
pub(super) fn copy_original(input: &mut File, output: &mut File) -> io::Result<(u64, u64)> {
    let mut bytes = [0u8; 64 * 1024];
    let mut length = 0;
    let mut hash = HASH_START;
    loop {
        let count = input.read(&mut bytes)?;
        if count == 0 {
            break;
        }
        output.write_all(&bytes[..count])?;
        length += count as u64;
        hash = checksum(&bytes[..count], hash);
    }
    Ok((length, hash))
}
pub(super) fn lock(file: &File) -> io::Result<()> {
    file.try_lock().map_err(|error| match error {
        fs::TryLockError::WouldBlock => {
            io::Error::other("保存または復元を別のプロセスが実行中です")
        }
        fs::TryLockError::Error(error) => error,
    })
}
pub(super) fn mark_ready(
    directory: &Path,
    meta: &fs::Metadata,
    length: u64,
    hash: u64,
) -> io::Result<()> {
    let mut bytes = MAGIC.to_vec();
    for value in [meta.dev(), meta.ino(), length, hash] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    persist_record(directory, "ready", &bytes)
}
fn persist_record(directory: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    let mut record = tempfile::NamedTempFile::new_in(directory)?;
    record.write_all(bytes)?;
    record.as_file().sync_all()?;
    record
        .persist(directory.join(name))
        .map_err(|error| error.error)?;
    File::open(directory)?.sync_all()
}
pub(super) fn unmark(directory: &Path) -> io::Result<()> {
    match fs::remove_file(directory.join("ready")) {
        Ok(()) => File::open(directory)?.sync_all(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}
fn regular(path: &Path) -> io::Result<File> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() || meta.nlink() != 1 {
        return Err(io::Error::other("バックアップのファイル種別が不正です"));
    }
    let file = File::open(path)?;
    let opened = file.metadata()?;
    if opened.dev() != meta.dev() || opened.ino() != meta.ino() {
        return Err(io::Error::other(
            "バックアップが読み込み中に置き換えられました",
        ));
    }
    Ok(file)
}
fn small(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    regular(path)?.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(io::Error::other("バックアップ記録が大きすぎます"));
    }
    Ok(bytes)
}
struct Backup {
    device: u64,
    inode: u64,
    _lock: File,
    bytes: Vec<u8>,
}
fn read_backup(directory: &Path, target: &Path) -> io::Result<Backup> {
    let meta = fs::symlink_metadata(directory)?;
    if !meta.is_dir()
        || meta.permissions().mode() & 0o777 != 0o700
        || meta.uid() != effective_uid()?
    {
        return Err(io::Error::other("バックアップの所有者または権限が不正です"));
    }
    let guard = regular(&directory.join("lock"))?;
    lock(&guard)?;
    let record = small(&directory.join("ready"), 40)?;
    if record.len() != 40 || &record[..8] != MAGIC {
        return Err(io::Error::other("バックアップ記録の形式が不正です"));
    }
    let values: Vec<u64> = record[8..]
        .chunks_exact(8)
        .map(|v| u64::from_le_bytes(v.try_into().expect("u64 record")))
        .collect();
    let current = fs::metadata(target)?;
    let recorded = small(&directory.join("target"), 65_536)?;
    if recorded != target.as_os_str().as_bytes() {
        let recorded = PathBuf::from(std::ffi::OsStr::from_bytes(&recorded));
        let original = fs::metadata(&recorded)?;
        if original.dev() != current.dev() || original.ino() != current.ino() {
            return Err(io::Error::other("復元先がバックアップと一致しません"));
        }
    }
    if current.dev() != values[0] || current.ino() != values[1] {
        return Err(io::Error::other("復元先のinodeが置き換えられています"));
    }
    let mut bytes = Vec::new();
    regular(&directory.join("original"))?.read_to_end(&mut bytes)?;
    if bytes.len() as u64 != values[2] || checksum(&bytes, HASH_START) != values[3] {
        return Err(io::Error::other("バックアップの完全性検査に失敗しました"));
    }
    Ok(Backup {
        device: values[0],
        inode: values[1],
        _lock: guard,
        bytes,
    })
}
fn visit_candidates(
    path: &Path,
    mut visit: impl FnMut(&Path, &Path) -> io::Result<bool>,
) -> io::Result<()> {
    let target = match resolve(path, 0) {
        Ok(target) => target,
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(());
        }
        Err(error) => {
            if fs::metadata(path).is_err_and(|cause| {
                cause.kind() == io::ErrorKind::PermissionDenied
                    || cause.raw_os_error() == Some(libc::ELOOP)
            }) {
                return Ok(());
            }
            return Err(error);
        }
    };
    // Only regular files are backed up; the root directory has no parent.
    let Some(parent) = target.parent() else {
        return Ok(());
    };
    let temp = std::env::temp_dir();
    let mut roots = vec![parent.to_owned()];
    if !roots.contains(&temp) {
        roots.push(temp);
    }
    let owner = effective_uid()?;
    for root in roots {
        let entries = match fs::read_dir(root) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => continue,
            Err(error) => return Err(error),
        };
        for entry in entries {
            let directory = entry?.path();
            if !directory
                .file_name()
                .is_some_and(|name| name.as_bytes().starts_with(b".rust-vim-backup-"))
            {
                continue;
            }
            let meta = match fs::symlink_metadata(&directory) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                result => result?,
            };
            if !meta.is_dir() || meta.uid() != owner || meta.permissions().mode() & 0o777 != 0o700 {
                continue;
            }
            let ready = directory.join("ready").try_exists()?;
            let save_mode = !ready && directory.join(save_mode::RECORD).try_exists()?;
            if !ready && !save_mode && directory.join("lock").try_exists()? {
                continue;
            }
            let recorded = match small(&directory.join("target"), 65_536) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                result => result?,
            };
            if recorded != target.as_os_str().as_bytes() {
                let recorded = PathBuf::from(std::ffi::OsStr::from_bytes(&recorded));
                let same = fs::metadata(&recorded)
                    .ok()
                    .zip(fs::metadata(&target).ok())
                    .is_some_and(|(a, b)| a.dev() == b.dev() && a.ino() == b.ino());
                if !same {
                    continue;
                }
            }
            if save_mode {
                save_mode::repair(&directory, &target).map_err(|error| {
                    io::Error::other(format!("{}: {error}", directory.display()))
                })?;
                continue;
            }
            if !ready {
                return Err(io::Error::other(format!(
                    "旧形式の保存バックアップがあります。元データを確認してください: {}",
                    directory.join("original").display()
                )));
            }
            if visit(&directory, &target)? {
                return Ok(());
            }
        }
    }
    Ok(())
}
pub(super) fn has_candidate(path: &Path) -> io::Result<bool> {
    let mut found = false;
    visit_candidates(path, |_, _| {
        found = true;
        Ok(true)
    })?;
    Ok(found)
}
pub(super) fn find(path: &Path) -> io::Result<Option<(RecoveryInfo, Vec<u8>)>> {
    let mut found = None;
    visit_candidates(path, |directory, target| {
        let backup = read_backup(directory, target)
            .map_err(|error| io::Error::other(format!("{}: {error}", directory.display())))?;
        if found.is_some() {
            return Err(io::Error::other(
                "複数の保存バックアップがあります。復元元を特定できません",
            ));
        }
        found = Some((
            RecoveryInfo {
                backup: directory.to_owned(),
                expected: file_meta(&fs::metadata(target)?),
            },
            backup.bytes,
        ));
        Ok(false)
    })?;
    Ok(found)
}
pub fn recover_file(
    path: &Path,
    recovery: &RecoveryInfo,
    version: u64,
) -> Result<SavedMeta, IoError> {
    recover_file_with_hook(path, recovery, version, |_| Ok(()))
}

fn open_recovery_target(
    target: &Path,
    backup: &Backup,
    recovery: &RecoveryInfo,
    hook: &mut impl FnMut(RecoveryStage) -> io::Result<()>,
) -> io::Result<(File, Option<File>)> {
    let access = OpenOptions::new().write(true).open(target);
    let (opened, writable) = match access {
        Ok(file) => (file, true),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            (File::open(target)?, false)
        }
        Err(error) => return Err(error),
    };
    lock(&opened)?;
    let current = opened.metadata()?;
    let named = fs::metadata(target)?;
    if current.dev() != backup.device
        || current.ino() != backup.inode
        || file_meta(&current) != recovery.expected
        || named.dev() != current.dev()
        || named.ino() != current.ino()
    {
        return Err(io::Error::other("復元前にファイルが外部で変更されました"));
    }

    let mode = current.mode() & 0o7777;
    let record = recovery.backup.join("restore-mode");
    let pending = match small(&record, 4) {
        Ok(bytes) => {
            let original = bytes
                .try_into()
                .map(u32::from_le_bytes)
                .map_err(|_| io::Error::other("復元用の権限記録が不正です"))?;
            if original & !0o7777 != 0
                || original & 0o200 != 0
                || (mode != original && mode != (original | 0o200))
            {
                return Err(io::Error::other("復元前にファイルの権限が変更されました"));
            }
            Some(original)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    if writable && pending.is_none() {
        return Ok((opened, None));
    }
    if current.uid() != effective_uid()? {
        return Err(io::ErrorKind::PermissionDenied.into());
    }

    let original = pending.unwrap_or(mode);
    if !writable && original & 0o200 != 0 {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let reopened = if writable {
        None
    } else {
        if pending.is_none() {
            persist_record(&recovery.backup, "restore-mode", &original.to_le_bytes())?;
        }
        opened.set_permissions(fs::Permissions::from_mode(original | 0o200))?;
        Some(
            hook(RecoveryStage::PermissionsRaised)
                .and_then(|()| reopen(&opened, target, OpenOptions::new().write(true))),
        )
    };
    // Keep the original inode locked and restore its mode before writing data.
    let mode = opened.metadata()?.mode() & 0o7777;
    if mode != original && mode != (original | 0o200) {
        return Err(io::Error::other("復元前にファイルの権限が変更されました"));
    }
    opened.set_permissions(fs::Permissions::from_mode(original))?;
    opened.sync_all()?;
    fs::remove_file(record)?;
    File::open(&recovery.backup)?.sync_all()?;
    match reopened {
        Some(file) => Ok((file?, Some(opened))),
        None => Ok((opened, None)),
    }
}

pub fn recover_file_with_hook(
    path: &Path,
    recovery: &RecoveryInfo,
    version: u64,
    mut hook: impl FnMut(RecoveryStage) -> io::Result<()>,
) -> Result<SavedMeta, IoError> {
    let restore = || -> io::Result<SavedMeta> {
        let target = resolve(path, 0)?;
        let backup = read_backup(&recovery.backup, &target)?;
        let (mut file, _locked_original) =
            open_recovery_target(&target, &backup, recovery, &mut hook)?;
        let current = file.metadata()?;
        let named = fs::metadata(&target)?;
        if file_meta(&current) != recovery.expected
            || named.dev() != current.dev()
            || named.ino() != current.ino()
        {
            return Err(io::Error::other("復元前にファイルが外部で変更されました"));
        }
        file.set_len(0)?;
        hook(RecoveryStage::TargetTruncated)?;
        for chunk in backup.bytes.chunks(64 * 1024) {
            file.write_all(chunk)?;
            hook(RecoveryStage::ChunkWritten)?;
        }
        file.sync_all()?;
        hook(RecoveryStage::DataSynced)?;
        let meta = file_meta(&file.metadata()?);
        unmark(&recovery.backup)?;
        hook(RecoveryStage::Committed)?;
        fs::remove_dir_all(&recovery.backup)?;
        File::open(recovery.backup.parent().expect("backup parent"))?.sync_all()?;
        hook(RecoveryStage::Completed)?;
        Ok(SavedMeta {
            report: None,
            new_file: false,
            meta,
            version,
        })
    };
    let mut restore = restore;
    restore().map_err(|error| IoError(format!("{}: {error}", path.display())))
}

#[cfg(test)]
mod candidate_tests {
    use super::*;

    #[test]
    fn a_candidate_can_be_detected_without_opening_original_data() {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("argument");
        let backup = tempfile::Builder::new()
            .prefix(".rust-vim-backup-")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in(root.path())
            .unwrap();
        fs::write(backup.path().join("target"), target.as_os_str().as_bytes()).unwrap();
        fs::write(backup.path().join("ready"), b"").unwrap();
        fs::create_dir(backup.path().join("original")).unwrap();
        assert!(has_candidate(&target).unwrap());
        assert!(find(&target).is_err());
    }
}
