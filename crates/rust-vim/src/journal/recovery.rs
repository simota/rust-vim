use super::{MAGIC, fingerprint};
use crate::fnv1a;
use rv_core::{ByteText, Edit, Pos, Snapshot};
use std::{
    fs::{self, File},
    io::{self, Read, Seek},
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::{Path, PathBuf},
    time::SystemTime,
};

pub(super) struct Recovery {
    pub(super) snapshot: Snapshot,
    pub(super) cursor: Pos,
    pub(super) torn_tail: bool,
    pub(super) path: PathBuf,
    pub(super) lock: File,
}

impl Recovery {
    pub(super) fn retire(self) -> io::Result<()> {
        let at_path = fs::symlink_metadata(&self.path)?;
        let opened = self.lock.metadata()?;
        if at_path.dev() != opened.dev() || at_path.ino() != opened.ino() {
            return Err(invalid());
        }
        fs::remove_file(&self.path)?;
        File::open(self.path.parent().expect("journal parent"))?.sync_all()
    }
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "編集ジャーナルの記録が不正です")
}

enum Frame {
    Complete(Vec<u8>),
    End,
    Torn,
}

fn read_frame(file: &mut File, length: u64) -> io::Result<Frame> {
    let remaining = length.saturating_sub(file.stream_position()?);
    if remaining == 0 {
        return Ok(Frame::End);
    }
    if remaining < 16 {
        return Ok(Frame::Torn);
    }
    let mut header = [0u8; 16];
    file.read_exact(&mut header)?;
    let size = u64::from_le_bytes(header[..8].try_into().unwrap());
    let checksum = u64::from_le_bytes(header[8..].try_into().unwrap());
    if size > remaining - 16 {
        return Ok(Frame::Torn);
    }
    let size = usize::try_from(size).map_err(|_| invalid())?;
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(size).map_err(io::Error::other)?;
    bytes.resize(size, 0);
    file.read_exact(&mut bytes)?;
    if fnv1a::extend(fnv1a::OFFSET_BASIS, &bytes) != checksum {
        return Err(invalid());
    }
    Ok(Frame::Complete(bytes))
}

struct Payload<'a>(&'a [u8]);

impl<'a> Payload<'a> {
    fn bytes(&mut self, size: usize) -> io::Result<&'a [u8]> {
        let (prefix, rest) = self.0.split_at_checked(size).ok_or_else(invalid)?;
        self.0 = rest;
        Ok(prefix)
    }

    fn number(&mut self) -> io::Result<u64> {
        Ok(u64::from_le_bytes(self.bytes(8)?.try_into().unwrap()))
    }

    fn size(&mut self) -> io::Result<usize> {
        usize::try_from(self.number()?).map_err(|_| invalid())
    }
}

fn replay_record(bytes: &[u8], version: &mut u64, snapshot: &mut Snapshot) -> io::Result<Pos> {
    let mut payload = Payload(bytes);
    let before = payload.number()?;
    let after = payload.number()?;
    if before != *version || before.checked_add(1) != Some(after) {
        return Err(invalid());
    }
    let cursor = Pos {
        line: payload.size()?,
        byte: payload.size()?,
    };
    let count = payload.size()?;
    let empty = match payload.bytes(1)? {
        [0] => false,
        [1] => true,
        _ => return Err(invalid()),
    };
    if count > payload.0.len() / 32 {
        return Err(invalid());
    }
    let mut edits = Vec::with_capacity(count);
    for _ in 0..count {
        let range = payload.size()?..payload.size()?;
        let length = payload.size()?;
        let raw_count = payload.size()?;
        let text = std::str::from_utf8(payload.bytes(length)?).map_err(|_| invalid())?;
        if raw_count > payload.0.len() / 8 {
            return Err(invalid());
        }
        let offsets: Vec<_> = (0..raw_count)
            .map(|_| payload.size())
            .collect::<io::Result<_>>()?;
        let text = ByteText::from_marked_utf8(text.to_owned(), offsets).ok_or_else(invalid)?;
        edits.push(Edit { range, text });
    }
    if !payload.0.is_empty() || !snapshot.replay_edits(&edits, empty) {
        return Err(invalid());
    }
    *version = after;
    Ok(cursor)
}

fn read_recovery(path: &Path, source: &[u8], baseline: &Snapshot) -> io::Result<Option<Recovery>> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file()
        || meta.nlink() != 1
        || meta.uid() != rustix::process::geteuid().as_raw()
        || meta.mode() & 0o077 != 0
    {
        return Ok(None);
    }
    let mut file = File::open(path)?;
    let opened = file.metadata()?;
    if opened.dev() != meta.dev() || opened.ino() != meta.ino() {
        return Ok(None);
    }
    match file.try_lock() {
        Ok(()) => {}
        Err(fs::TryLockError::WouldBlock) => return Ok(None),
        Err(fs::TryLockError::Error(error)) => return Err(error),
    }
    let length = file.metadata()?.len();
    let mut magic = [0u8; 8];
    if length < magic.len() as u64 {
        return Ok(None);
    }
    file.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Ok(None);
    }
    let Frame::Complete(header) = read_frame(&mut file, length)? else {
        return Ok(None);
    };
    let mut header = Payload(&header);
    let mut version = header.number()?;
    let expected = header.number()?;
    if header.0 != source || expected != fingerprint(baseline) {
        return Ok(None);
    }
    let mut cursor = None;
    let mut snapshot = baseline.clone();
    let torn_tail = loop {
        match read_frame(&mut file, length)? {
            Frame::Complete(bytes) => {
                cursor = Some(replay_record(&bytes, &mut version, &mut snapshot)?);
            }
            Frame::End => break false,
            Frame::Torn => break true,
        }
    };
    Ok(cursor.map(|cursor| Recovery {
        snapshot,
        cursor,
        torn_tail,
        path: path.to_owned(),
        lock: file,
    }))
}

pub(super) fn find_recovery(
    root: &Path,
    source: Option<&Path>,
    baseline: &Snapshot,
) -> io::Result<Option<Recovery>> {
    let metadata = match fs::symlink_metadata(root) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !metadata.is_dir()
        || metadata.uid() != rustix::process::geteuid().as_raw()
        || metadata.mode() & 0o077 != 0
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "編集ジャーナルのディレクトリが不正です",
        ));
    }
    let identity = super::source_identity(source)?;
    let source = identity
        .as_ref()
        .map_or(&[][..], |path| path.as_os_str().as_bytes());
    let mut candidates: Vec<_> = fs::read_dir(root)?
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().as_bytes().starts_with(b"edit-"))
        .map(|entry| {
            (
                entry
                    .metadata()
                    .and_then(|meta| meta.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH),
                entry.path(),
            )
        })
        .collect();
    candidates.sort_unstable_by(|a, b| b.cmp(a));
    for (_, path) in candidates {
        match read_recovery(&path, source, baseline) {
            Ok(Some(recovery)) => return Ok(Some(recovery)),
            Ok(None) => {}
            Err(error)
                if error.kind() == io::ErrorKind::NotFound
                    || error.kind() == io::ErrorKind::InvalidData => {}
            Err(error) => return Err(error),
        }
    }
    Ok(None)
}
