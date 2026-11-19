use super::super::recovery;
use super::{SaveStage, check, file_meta};
use rv_core::{SavedMeta, WriteOptions};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Seek, SeekFrom, Write},
    os::{
        fd::AsRawFd,
        unix::{
            ffi::OsStrExt,
            fs::{FileExt, MetadataExt, PermissionsExt},
        },
    },
    path::Path,
};

fn backup_directory(parent: &Path) -> io::Result<tempfile::TempDir> {
    let mut builder = tempfile::Builder::new();
    builder
        .prefix(".rust-vim-backup-")
        .permissions(fs::Permissions::from_mode(0o700));
    match builder.tempdir_in(parent) {
        Err(error) if permission_error(&error) => builder.tempdir(),
        result => result,
    }
}

pub(super) fn permission_error(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem
    )
}

fn open_locked(
    target: &Path,
    options: &WriteOptions,
    original: &fs::Metadata,
) -> io::Result<(File, Option<File>)> {
    let mut access = OpenOptions::new();
    access.read(true).write(true).append(options.append);
    match access.open(target) {
        Ok(file) => {
            recovery::lock(&file)?;
            Ok((file, None))
        }
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied && options.append => {
            let (existing, owner_access) = match OpenOptions::new().append(true).open(target) {
                Ok(writable) => (writable, 0o400),
                Err(error) if options.force && error.kind() == io::ErrorKind::PermissionDenied => {
                    (File::open(target)?, 0o200)
                }
                Err(_) => return Err(error),
            };
            recovery::lock(&existing)?;
            let before = existing.metadata()?;
            if before.dev() != original.dev() || before.ino() != original.ino() {
                return Err(io::Error::other("保存前にファイルが置き換えられました"));
            }
            // Keep the inode locked while acquiring the backup and write
            // descriptor. Restore the mode before the backup or append starts.
            let permissions = before.permissions();
            existing.set_permissions(fs::Permissions::from_mode(
                permissions.mode() | owner_access,
            ))?;
            let writable = access.open(format!("/proc/self/fd/{}", existing.as_raw_fd()));
            existing.set_permissions(permissions)?;
            Ok((writable?, Some(existing)))
        }
        Err(error) => Err(error),
    }
}

fn write_counted(file: &mut File, mut chunk: &[u8], written: &mut usize) -> io::Result<()> {
    while !chunk.is_empty() {
        match file.write(chunk) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(count) => {
                *written += count;
                chunk = &chunk[count..];
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn rollback_append(file: &File, length: u64, suffix: &[u8]) -> io::Result<()> {
    if suffix.is_empty() {
        return Ok(());
    }
    let before = file_meta(&file.metadata()?);
    let changed = || io::Error::other("追記後にファイルが外部で変更されました");
    if length.checked_add(suffix.len() as u64) != Some(before.len) {
        return Err(changed());
    }
    // The inode lock serializes our own writers. Check the appended range
    // before truncating in case another application did not take the lock.
    let mut read = [0; 64 * 1024];
    let mut offset = length;
    for chunk in suffix.chunks(read.len()) {
        let staged = &mut read[..chunk.len()];
        file.read_exact_at(staged, offset)?;
        if staged != chunk {
            return Err(changed());
        }
        offset += chunk.len() as u64;
    }
    if file_meta(&file.metadata()?) != before {
        return Err(changed());
    }
    file.set_len(length)
}

pub(super) fn save(
    target: &Path,
    bytes: &[u8],
    version: u64,
    options: &WriteOptions,
    original: &fs::Metadata,
    hook: &mut impl FnMut(SaveStage) -> io::Result<()>,
) -> io::Result<SavedMeta> {
    let (mut file, _locked_original) = open_locked(target, options, original)?;
    let before = file.metadata()?;
    if before.dev() != original.dev() || before.ino() != original.ino() {
        return Err(io::Error::other("保存前にファイルが置き換えられました"));
    }
    let backup = backup_directory(target.parent().expect("resolved parent"))?;
    let guard = File::create(backup.path().join("lock"))?;
    recovery::lock(&guard)?;
    hook(SaveStage::BackupCreated)?;
    let mut old = File::create(backup.path().join("original"))?;
    let (length, hash) = recovery::copy_original(&mut file, &mut old)?;
    let mut record = File::create(backup.path().join("target"))?;
    record.write_all(target.as_os_str().as_bytes())?;
    hook(SaveStage::BackupWritten)?;
    old.sync_all()?;
    record.sync_all()?;
    File::open(backup.path())?.sync_all()?;
    let backup_parent = File::open(backup.path().parent().expect("backup parent"))?;
    backup_parent.sync_all()?;
    hook(SaveStage::BackupSynced)?;
    let current = check(target, options)?.ok_or_else(|| io::Error::other("保存先が消えました"))?;
    if file_meta(&before) != file_meta(&file.metadata()?)
        || before.dev() != current.dev()
        || before.ino() != current.ino()
    {
        return Err(io::Error::other("バックアップ中にファイルが変更されました"));
    }
    // SIGKILLではDropも復元処理も走らない。破壊前に旧内容と復元先を永続化する。
    recovery::mark_ready(backup.path(), &before, length, hash)?;
    hook(SaveStage::ReadySynced)?;
    let current = check(target, options)?.ok_or_else(|| io::Error::other("保存先が消えました"))?;
    if file_meta(&before) != file_meta(&file.metadata()?)
        || before.dev() != current.dev()
        || before.ino() != current.ino()
    {
        return Err(io::Error::other("保存前にファイルが外部で変更されました"));
    }
    let mut written = 0;
    let mut write = || -> io::Result<()> {
        if !options.append {
            file.set_len(0)?;
            file.rewind()?;
            hook(SaveStage::TargetTruncated)?;
        }
        for chunk in bytes.chunks(64 * 1024) {
            write_counted(&mut file, chunk, &mut written)?;
            hook(SaveStage::DirectChunkWritten)?;
        }
        file.sync_all()?;
        hook(SaveStage::DirectDataSynced)?;
        Ok(())
    };
    if let Err(error) = write() {
        let mut restore = || -> io::Result<()> {
            if options.append {
                rollback_append(&file, length, &bytes[..written])?;
            } else {
                let mut old = File::open(backup.path().join("original"))?;
                file.seek(SeekFrom::Start(0))?;
                file.set_len(0)?;
                io::copy(&mut old, &mut file)?;
            }
            file.sync_all()?;
            hook(SaveStage::RollbackSynced)?;
            recovery::unmark(backup.path())
        };
        if let Err(restore_error) = restore() {
            let retained = backup.keep();
            return Err(io::Error::other(format!(
                "{error}; 復元にも失敗: {restore_error}; バックアップ: {}",
                retained.display()
            )));
        }
        return Err(error);
    }
    let meta = file_meta(&file.metadata()?);
    if let Err(error) = recovery::unmark(backup.path()).and_then(|()| hook(SaveStage::CommitMarked))
    {
        let retained = backup.keep();
        return Err(io::Error::other(format!(
            "{error}; バックアップ: {}",
            retained.display()
        )));
    }
    backup.close()?;
    backup_parent.sync_all()?;
    hook(SaveStage::DirectCompleted)?;
    Ok(SavedMeta {
        report: None,
        new_file: false,
        meta,
        version,
    })
}
