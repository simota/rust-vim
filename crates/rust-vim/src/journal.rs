use rv_core::{JournalNotice, Snapshot};
use rv_engine::{BufferId, EditJournalTarget, Effect, Event};
use std::{
    cell::RefCell,
    collections::HashMap,
    fs::{self, DirBuilder, File},
    io::{self, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{DirBuilderExt, MetadataExt},
    },
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};

const MAGIC: &[u8; 8] = b"RVEDJR01";
const HASH_START: u64 = 0xcbf29ce484222325;

fn hash_bytes(mut hash: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
    hash
}

fn fingerprint(snapshot: &Snapshot) -> u64 {
    let mut hash = HASH_START;
    let mut offset = 0;
    while offset < snapshot.len_bytes() {
        let (chunk, _) = snapshot.chunk_at_byte(offset).expect("snapshot chunk");
        hash = hash_bytes(hash, chunk.as_bytes());
        offset += chunk.len();
    }
    for offset in snapshot.raw_offsets() {
        hash = hash_bytes(hash, &(offset as u64).to_le_bytes());
    }
    hash_bytes(hash, &[u8::from(snapshot.is_empty_buffer())])
}

fn number(bytes: &mut Vec<u8>, value: u64) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn write_frame(file: &mut File, bytes: &[u8]) -> io::Result<()> {
    let mut frame = Vec::with_capacity(16 + bytes.len());
    push_frame(&mut frame, bytes);
    file.write_all(&frame)
}

/// Appends one frame (length, hash, bytes) to `out`.
fn push_frame(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    out.extend_from_slice(&hash_bytes(HASH_START, bytes).to_le_bytes());
    out.extend_from_slice(bytes);
}

/// Notice frames are written in pieces of about this many bytes, so that a
/// bulk edit costs a few writes instead of several per changed line.
const FRAME_BATCH_BYTES: usize = 1 << 20;

fn encode_notice(entry: JournalNotice) -> Vec<u8> {
    let notice = entry.notice;
    let mut bytes = Vec::new();
    for value in [
        notice.version_before,
        notice.version_after,
        notice.cursor_after.line as u64,
        notice.cursor_after.byte as u64,
        notice.edits.len() as u64,
    ] {
        number(&mut bytes, value);
    }
    bytes.push(u8::from(entry.empty));
    for edit in notice.edits {
        for value in [
            edit.range.start,
            edit.range.end,
            edit.text.len(),
            edit.text.raw_offsets().len(),
        ] {
            number(&mut bytes, value as u64);
        }
        bytes.extend_from_slice(edit.text.as_str().as_bytes());
        for offset in edit.text.raw_offsets() {
            number(&mut bytes, offset as u64);
        }
    }
    bytes
}

fn private_directory(path: &Path) -> io::Result<()> {
    match DirBuilder::new().mode(0o700).create(path) {
        Ok(()) => File::open(path.parent().expect("journal parent"))?.sync_all()?,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_dir()
        || meta.uid() != rustix::process::geteuid().as_raw()
        || meta.mode() & 0o077 != 0
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "編集ジャーナルのディレクトリが不正です",
        ));
    }
    Ok(())
}

fn source_identity(source: Option<&Path>) -> io::Result<Option<PathBuf>> {
    source
        .map(|path| fs::canonicalize(path).or_else(|_| std::path::absolute(path)))
        .transpose()
}

mod recovery;

struct Entry {
    file: File,
    path: PathBuf,
    version: u64,
    write_failed: bool,
    synced: bool,
}

struct Journals {
    root: PathBuf,
    entries: HashMap<BufferId, Entry>,
}

impl Journals {
    fn new(root: PathBuf) -> Self {
        Self {
            root,
            entries: HashMap::new(),
        }
    }

    fn append(
        &mut self,
        id: BufferId,
        source: Option<&Path>,
        notices: Vec<JournalNotice>,
    ) -> io::Result<()> {
        use std::collections::hash_map::Entry as Slot;
        let Some(first) = notices.first() else {
            return Ok(());
        };
        let entry = match self.entries.entry(id) {
            Slot::Occupied(entry) => entry.into_mut(),
            Slot::Vacant(entry) => {
                let baseline = first
                    .baseline
                    .as_ref()
                    .ok_or_else(|| io::Error::other("編集前の状態がありません"))?;
                private_directory(&self.root)?;
                let mut file = tempfile::Builder::new()
                    .prefix("edit-")
                    .tempfile_in(&self.root)?;
                file.as_file().try_lock().map_err(io::Error::other)?;
                let identity = source_identity(source)?;
                let mut header = Vec::new();
                number(&mut header, baseline.version());
                number(&mut header, fingerprint(baseline));
                header.extend_from_slice(
                    identity
                        .as_ref()
                        .map_or(&[], |path| path.as_os_str().as_bytes()),
                );
                file.write_all(MAGIC)?;
                write_frame(file.as_file_mut(), &header)?;
                let (file, path) = file.keep().map_err(|error| error.error)?;
                File::open(&self.root)?.sync_all()?;
                entry.insert(Entry {
                    file,
                    path,
                    version: baseline.version(),
                    write_failed: false,
                    synced: false,
                })
            }
        };
        entry.synced = false;
        // Frames go out in order; `entry.version` advances once the frames up
        // to that version have been written.
        let mut pending = Vec::new();
        let mut version = entry.version;
        let mut notices = notices.into_iter().peekable();
        let flush = |entry: &mut Entry, pending: &mut Vec<u8>, version| {
            if let Err(error) = entry.file.write_all(pending) {
                entry.write_failed = true;
                return Err(error);
            }
            pending.clear();
            entry.version = version;
            Ok(())
        };
        while let Some(notice) = notices.next() {
            if entry.write_failed || notice.notice.version_before != version {
                // The notices before this one are still written, as when
                // each frame was written on its own.
                if !entry.write_failed && !pending.is_empty() {
                    flush(entry, &mut pending, version)?;
                }
                return Err(io::Error::other(
                    "編集ジャーナルの変更番号が連続していません",
                ));
            }
            version = notice.notice.version_after;
            push_frame(&mut pending, &encode_notice(notice));
            if pending.len() >= FRAME_BATCH_BYTES || notices.peek().is_none() {
                flush(entry, &mut pending, version)?;
            }
        }
        entry.file.sync_data()?;
        entry.synced = true;
        Ok(())
    }

    fn reset(&mut self, id: BufferId) -> io::Result<()> {
        if let Some(entry) = self.entries.get(&id) {
            fs::remove_file(&entry.path)?;
            self.entries.remove(&id);
            File::open(&self.root)?.sync_all()?;
        }
        Ok(())
    }

    fn finish(&mut self) {
        let ids: Vec<_> = self.entries.keys().copied().collect();
        for id in ids {
            let _ = self.reset(id);
        }
    }
}

enum Job {
    Find(EditJournalTarget),
    Accept(BufferId, u64),
    Append(BufferId, Option<PathBuf>, Vec<JournalNotice>),
    Reset(BufferId),
    Finish,
}

type EventSender = mpsc::Sender<io::Result<Event>>;

pub(crate) struct JournalService {
    events: EventSender,
    worker: RefCell<Option<(mpsc::Sender<Job>, thread::JoinHandle<()>)>>,
}

impl JournalService {
    pub(crate) fn new(events: EventSender) -> Self {
        Self {
            events,
            worker: RefCell::new(None),
        }
    }

    pub(crate) fn submit(&self, effect: Effect) {
        let job = match effect {
            Effect::AppendJournal {
                buffer,
                path,
                notices,
            } => Job::Append(buffer, path, notices),
            Effect::ResetJournal { buffer } => Job::Reset(buffer),
            Effect::AcceptEditJournal { buffer, token } => Job::Accept(buffer, token),
            _ => unreachable!("journal effect"),
        };
        self.send(job);
    }

    pub(crate) fn find(&self, target: EditJournalTarget) {
        match journal_root().try_exists() {
            Ok(true) => self.send(Job::Find(target)),
            Ok(false) => {}
            Err(error) => {
                let _ = self
                    .events
                    .send(Ok(Event::JournalReadFailed(error.to_string())));
            }
        }
    }

    fn send(&self, job: Job) {
        let mut worker = self.worker.borrow_mut();
        if worker.is_none() {
            if matches!(job, Job::Reset(_)) {
                return;
            }
            let (sender, receiver) = mpsc::channel();
            let events = self.events.clone();
            let handle = thread::Builder::new()
                .name("edit-journal".into())
                .spawn(move || run_worker(receiver, events));
            match handle {
                Ok(handle) => *worker = Some((sender, handle)),
                Err(error) => {
                    report_failure(&self.events, error);
                    return;
                }
            }
        }
        if let Some((sender, _)) = worker.as_ref()
            && let Err(error) = sender.send(job)
        {
            report_failure(&self.events, error);
        }
    }

    pub(crate) fn finish(&self) {
        if let Some((sender, thread)) = self.worker.borrow_mut().take() {
            let _ = sender.send(Job::Finish);
            let _ = thread.join();
        }
    }
}

fn journal_root() -> PathBuf {
    std::env::temp_dir().join(format!(
        "rust-vim-journal-{}",
        rustix::process::geteuid().as_raw()
    ))
}

fn run_worker(receiver: mpsc::Receiver<Job>, events: EventSender) {
    let mut journals = Journals::new(journal_root());
    let mut offered = HashMap::new();
    let mut token = 0u64;
    for job in receiver {
        let result = match job {
            Job::Find(target) => {
                match recovery::find_recovery(
                    &journals.root,
                    target.path.as_deref(),
                    target.disk_baseline.as_ref().unwrap_or(&target.baseline),
                ) {
                    Ok(Some(candidate)) => {
                        token = token.checked_add(1).expect("journal token");
                        let event = Event::EditJournalFound {
                            target,
                            token,
                            snapshot: candidate.snapshot.clone(),
                            cursor: candidate.cursor,
                            torn_tail: candidate.torn_tail,
                        };
                        offered.insert(token, candidate);
                        let _ = events.send(Ok(event));
                    }
                    Ok(None) => {}
                    Err(error) => {
                        let _ = events.send(Ok(Event::JournalReadFailed(error.to_string())));
                    }
                }
                continue;
            }
            Job::Accept(id, token) => {
                if journals.entries.get(&id).is_some_and(|entry| entry.synced) {
                    if let Some(candidate) = offered.remove(&token) {
                        candidate.retire()
                    } else {
                        Ok(())
                    }
                } else {
                    Ok(())
                }
            }
            Job::Append(id, source, notices) => journals.append(id, source.as_deref(), notices),
            Job::Reset(id) => journals.reset(id),
            Job::Finish => {
                journals.finish();
                return;
            }
        };
        if let Err(error) = result {
            report_failure(&events, error);
        }
    }
}

fn report_failure(events: &EventSender, error: impl std::fmt::Display) {
    let _ = events.send(Ok(Event::JournalWriteFailed(error.to_string())));
}

#[cfg(test)]
mod tests {
    use super::{recovery::find_recovery, *};
    use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction, UndoSave};

    #[test]
    fn append_preserves_existing_records_and_reset_removes_only_its_own_file() {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path().join("journals");
        let mut writer = Journals::new(root.clone());
        let editor = rv_engine::Editor::default();
        let editor = editor
            .window(editor.active_window_id())
            .unwrap()
            .buffer_id();
        let mut buffer = Buffer::new("abc".into());
        buffer.set_journal_recording(true);
        let source = temporary.path().join("file");
        fs::write(&source, "abc\n").unwrap();
        let append = |writer: &mut Journals, buffer: &mut Buffer, text| {
            buffer.apply(Transaction {
                edits: vec![Edit { range: 0..0, text }],
                mark_policy: MarkPolicy::Text,
                undo_save: UndoSave::Save,
                cursor_after: Pos::default(),
                cursor_before: Pos::default(),
            });
            writer
                .append(editor, Some(&source), buffer.take_journal_notices())
                .unwrap();
        };
        append(&mut writer, &mut buffer, "X".into());
        let path = writer.entries[&editor].path.clone();
        assert!(File::open(&path).unwrap().try_lock().is_err());
        let first = fs::read(&path).unwrap();
        assert!(first.starts_with(MAGIC));
        append(&mut writer, &mut buffer, "Y".into());
        let second = fs::read(&path).unwrap();
        assert!(second.starts_with(&first));
        assert!(second.len() > first.len());
        assert_eq!(fs::read(&source).unwrap(), b"abc\n");

        let other_path = root.join("unrelated");
        fs::write(&other_path, b"other session").unwrap();
        writer.reset(editor).unwrap();
        assert!(!path.exists());
        assert_eq!(fs::read(other_path).unwrap(), b"other session");
    }
    #[test]
    fn recovery_requires_a_matching_inactive_source_and_skips_a_torn_tail() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("source");
        fs::write(&source, b"abc\n").unwrap();
        let mut writer = Journals::new(directory.path().join("journals"));
        let editor = rv_engine::Editor::default();
        let id = editor
            .window(editor.active_window_id())
            .unwrap()
            .buffer_id();
        let mut buffer = Buffer::new("abc".into());
        let baseline = buffer.snapshot();
        buffer.set_journal_recording(true);
        let mut raw = rv_core::ByteText::from_bytes(b"\xc2");
        raw.push_text(&rv_core::ByteText::from_bytes(b"\xa1"));
        buffer.apply(Transaction {
            edits: vec![Edit {
                range: 0..1,
                text: raw.clone(),
            }],
            mark_policy: MarkPolicy::Text,
            undo_save: UndoSave::Save,
            cursor_before: Pos::default(),
            cursor_after: Pos::default(),
        });
        writer
            .append(id, Some(&source), buffer.take_journal_notices())
            .unwrap();
        let path = writer.entries[&id].path.clone();
        assert!(
            find_recovery(&writer.root, Some(&source), &baseline)
                .unwrap()
                .is_none()
        );
        let root = writer.root.clone();
        drop(writer);
        let mut tail = fs::OpenOptions::new().append(true).open(path).unwrap();
        tail.write_all(&[1, 2, 3]).unwrap();
        drop(tail);
        assert!(
            find_recovery(&root, Some(&source), &Buffer::new("xyz".into()).snapshot())
                .unwrap()
                .is_none()
        );
        assert!(
            find_recovery(&root, Some(&directory.path().join("other")), &baseline)
                .unwrap()
                .is_none()
        );
        let proposal = find_recovery(&root, Some(&source), &baseline)
            .unwrap()
            .unwrap();
        assert_eq!(proposal.snapshot.text_range(0..raw.len()), Some(raw));
        assert_eq!(proposal.snapshot.byte_text().to_bytes(), b"\xc2\xa1bc");
        assert!(proposal.torn_tail);
        assert_eq!(fs::read(source).unwrap(), b"abc\n");
    }
}
