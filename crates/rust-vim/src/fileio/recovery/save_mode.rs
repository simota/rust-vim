use super::{lock, persist_record, regular, small};
use crate::fileio::SaveStage;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
    },
    path::Path,
};
use tempfile::TempDir;

pub(in crate::fileio) const RECORD: &str = "save-mode";
const MAGIC: &[u8; 8] = b"RVSAVE01";

struct Mode {
    device: u64,
    inode: u64,
    original: u32,
    added: u32,
}

impl Mode {
    fn encode(&self) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        bytes.extend(self.device.to_le_bytes());
        bytes.extend(self.inode.to_le_bytes());
        bytes.extend(self.original.to_le_bytes());
        bytes.extend(self.added.to_le_bytes());
        bytes
    }

    fn decode(bytes: &[u8]) -> io::Result<Self> {
        let invalid = || io::Error::other("保存時の権限記録が不正です");
        if bytes.len() != 32 || &bytes[..8] != MAGIC {
            return Err(invalid());
        }
        let mode = Self {
            device: u64::from_le_bytes(bytes[8..16].try_into().unwrap()),
            inode: u64::from_le_bytes(bytes[16..24].try_into().unwrap()),
            original: u32::from_le_bytes(bytes[24..28].try_into().unwrap()),
            added: u32::from_le_bytes(bytes[28..32].try_into().unwrap()),
        };
        if !matches!(mode.added, 0o200 | 0o400)
            || mode.original & !0o7777 != 0
            || mode.original & mode.added != 0
        {
            return Err(invalid());
        }
        Ok(mode)
    }

    fn restore(&self, file: &File) -> io::Result<()> {
        let meta = file.metadata()?;
        if !meta.is_file()
            || meta.uid() != fs::metadata("/proc/self")?.uid()
            || meta.dev() != self.device
            || meta.ino() != self.inode
        {
            return Err(io::Error::other(
                "権限の復元先が保存時のinodeと一致しません",
            ));
        }
        let current = meta.mode() & 0o7777;
        if current == (self.original | self.added) {
            file.set_permissions(fs::Permissions::from_mode(self.original))?;
        } else if current != self.original {
            return Err(io::Error::other("保存後にファイルの権限が変更されました"));
        }
        file.sync_all()
    }
}

// The caller keeps this inode locked across opening the new descriptor.
pub(in crate::fileio) fn with_access(
    journal: TempDir,
    target: &Path,
    file: &File,
    meta: &fs::Metadata,
    added: u32,
    hook: &mut impl FnMut(SaveStage) -> io::Result<()>,
    open: impl FnOnce() -> io::Result<File>,
) -> io::Result<File> {
    let mode = Mode {
        device: meta.dev(),
        inode: meta.ino(),
        original: meta.mode() & 0o7777,
        added,
    };
    if meta.uid() != fs::metadata("/proc/self")?.uid() || mode.original & added != 0 {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let guard = File::create(journal.path().join("lock"))?;
    lock(&guard)?;
    let mut path = File::create(journal.path().join("target"))?;
    path.write_all(target.as_os_str().as_bytes())?;
    path.sync_all()?;
    persist_record(journal.path(), RECORD, &mode.encode())?;
    let parent = File::open(journal.path().parent().expect("journal parent"))?;
    parent.sync_all()?;
    hook(SaveStage::SaveModeRecorded)?;
    if file.metadata()?.mode() & 0o7777 != mode.original {
        return Err(io::Error::other("保存前にファイルの権限が変更されました"));
    }
    let opened = file
        .set_permissions(fs::Permissions::from_mode(mode.original | added))
        .and_then(|()| hook(SaveStage::SavePermissionsRaised))
        .and_then(|()| open());
    if let Err(error) = mode.restore(file) {
        let retained = journal.keep();
        return Err(io::Error::other(format!(
            "{error}（権限記録: {}）",
            retained.display()
        )));
    }
    hook(SaveStage::SaveModeRestored)?;
    journal.close()?;
    parent.sync_all()?;
    opened
}

pub(super) fn repair(directory: &Path, target: &Path) -> io::Result<()> {
    let guard = match regular(&directory.join("lock")) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    lock(&guard)?;
    let mode = match small(&directory.join(RECORD), 32) {
        Ok(bytes) => Mode::decode(&bytes)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let flags = libc::O_NONBLOCK | libc::O_NOFOLLOW;
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(flags)
        .open(target)
    {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => OpenOptions::new()
            .write(true)
            .custom_flags(flags)
            .open(target)?,
        Err(error) => return Err(error),
    };
    lock(&file)?;
    mode.restore(&file)?;
    fs::remove_dir_all(directory)?;
    File::open(directory.parent().expect("journal parent"))?.sync_all()
}
