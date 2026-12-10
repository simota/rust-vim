//! One worker owns the trees for the currently drawn buffers in a known language.

use rv_core::{Edit, JournalNotices, Snapshot};
use rv_engine::{BufferId, Editor, Effect, Event, SyntaxRequest};
use rv_syntax::{Language, SyntaxParser};
use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    io,
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};

const MAX_HISTORY: usize = 32;
const MAX_BATCH_BYTES: usize = 64 * 1024;

struct ChangeBatch {
    before: Snapshot,
    after_version: u64,
    edits: Vec<Edit>,
}

struct Work {
    request: SyntaxRequest,
    language: Language,
    changes: Vec<Arc<ChangeBatch>>,
    cancelled: Arc<AtomicBool>,
}

#[derive(Default)]
struct Pending {
    queue: VecDeque<Work>,
    live: Vec<BufferId>,
    active: HashMap<BufferId, Arc<AtomicBool>>,
    prune: bool,
    stopping: bool,
}

#[derive(Default)]
struct Mailbox {
    state: Mutex<Pending>,
    ready: Condvar,
}

pub(crate) struct SyntaxService {
    events: mpsc::Sender<io::Result<Event>>,
    history: RefCell<HashMap<BufferId, VecDeque<Arc<ChangeBatch>>>>,
    mailbox: Arc<Mailbox>,
    thread: Option<thread::JoinHandle<()>>,
}

impl SyntaxService {
    pub(crate) fn new(events: mpsc::Sender<io::Result<Event>>) -> Self {
        let mailbox = Arc::new(Mailbox::default());
        let worker = mailbox.clone();
        let sender = events.clone();
        let thread = thread::spawn(move || run(&worker, &sender));
        Self {
            events,
            history: RefCell::default(),
            mailbox,
            thread: Some(thread),
        }
    }

    pub(crate) fn observe(&self, effect: &Effect) {
        match effect {
            Effect::AppendJournal {
                buffer, notices, ..
            } => {
                let mut history = self.history.borrow_mut();
                let Some(history) = history.get_mut(buffer) else {
                    return;
                };
                if let Some(batch) = change_batch(notices) {
                    history.push_back(Arc::new(batch));
                    if history.len() > MAX_HISTORY {
                        history.pop_front();
                    }
                } else {
                    history.clear();
                }
            }
            Effect::ResetJournal { buffer } => {
                if let Some(history) = self.history.borrow_mut().get_mut(buffer) {
                    history.clear();
                }
            }
            _ => {}
        }
    }

    pub(crate) fn refresh(&self, editor: &mut Editor, frame: &rv_view::Frame) {
        let mut viewports = Vec::<(BufferId, Option<Language>, Vec<_>)>::new();
        for (buffer, bytes) in frame.syntax_viewports() {
            let language = grammar(editor, *buffer);
            if language.is_none() && !editor.shows_syntax_highlights(*buffer) {
                continue;
            }
            if let Some((_, _, ranges)) = viewports.iter_mut().find(|(id, _, _)| id == buffer) {
                ranges.push(bytes.clone());
            } else {
                viewports.push((*buffer, language, vec![bytes.clone()]));
            }
        }
        let live: Vec<_> = viewports.iter().map(|(id, _, _)| *id).collect();
        editor.retain_visible_syntax(&live);
        let mut history = self.history.borrow_mut();
        history.retain(|id, _| live.contains(id));
        let mut state = self.mailbox.state.lock().expect("syntax queue");
        if state.live != live {
            state.live = live;
            let Pending {
                live,
                active,
                queue,
                ..
            } = &mut *state;
            active.retain(|id, cancelled| {
                let keep = live.contains(id);
                if !keep {
                    cancelled.store(true, Ordering::Relaxed);
                }
                keep
            });
            queue.retain(|work| live.contains(&work.request.buffer));
            state.prune = true;
        }
        for (buffer, language, ranges) in viewports {
            let Some(language) = language else {
                if let Some(Effect::ParseSyntax(request)) =
                    editor.request_syntax(buffer, "", ranges)
                {
                    let _ = self.events.send(Ok(Event::SyntaxReady {
                        request: request.id,
                        buffer,
                        highlights: rv_core::Highlights::default(),
                    }));
                }
                continue;
            };
            let history = history.entry(buffer).or_default();
            let Some(Effect::ParseSyntax(request)) =
                editor.request_syntax(buffer, language.name(), ranges)
            else {
                continue;
            };
            let cancelled = Arc::new(AtomicBool::new(false));
            if let Some(old) = state.active.insert(buffer, cancelled.clone()) {
                old.store(true, Ordering::Relaxed);
            }
            state.queue.retain(|work| work.request.buffer != buffer);
            state.queue.push_back(Work {
                request,
                language,
                changes: history.iter().cloned().collect(),
                cancelled,
            });
        }
        if state.prune || !state.queue.is_empty() {
            self.mailbox.ready.notify_one();
        }
    }
}

impl Drop for SyntaxService {
    fn drop(&mut self) {
        {
            let mut state = self.mailbox.state.lock().expect("syntax queue");
            state.stopping = true;
            for cancelled in state.active.values() {
                cancelled.store(true, Ordering::Relaxed);
            }
            self.mailbox.ready.notify_one();
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The buffer's 'filetype' decides when set; otherwise its file name and
/// first line do.
fn grammar(editor: &Editor, buffer: BufferId) -> Option<Language> {
    if let Some(filetype) = editor.syntax_filetype(buffer) {
        return filetype.split('.').next().and_then(Language::from_name);
    }
    let path = editor.syntax_path(buffer)?;
    Language::detect(path, || editor.syntax_first_line(buffer))
}

fn change_batch(notices: &JournalNotices) -> Option<ChangeBatch> {
    // Past the limit the loop below gives up; a large line batch is not
    // built to find that out.
    if notices.inserted_len() > MAX_BATCH_BYTES {
        return None;
    }
    let notices = &notices.to_vec();
    let before = notices.first()?.baseline.as_ref()?;
    let mut version = before.version();
    let mut bytes = 0usize;
    for entry in notices {
        if entry.notice.version_before != version {
            return None;
        }
        version = entry.notice.version_after;
        for edit in &entry.notice.edits {
            bytes = bytes.checked_add(edit.text.len())?;
            if bytes > MAX_BATCH_BYTES {
                return None;
            }
        }
    }
    let edits = notices
        .iter()
        .flat_map(|entry| entry.notice.edits.iter().cloned())
        .collect();
    Some(ChangeBatch {
        before: before.clone(),
        after_version: version,
        edits,
    })
}

fn changes_since(
    changes: &[Arc<ChangeBatch>],
    baseline: &Snapshot,
    target: &Snapshot,
) -> Option<Vec<Edit>> {
    let start = changes.iter().position(|batch| {
        batch.before.version() == baseline.version() && batch.before.shares_text(baseline)
    })?;
    let mut version = baseline.version();
    let mut edits = Vec::new();
    for batch in &changes[start..] {
        if batch.before.version() != version {
            return None;
        }
        edits.extend_from_slice(&batch.edits);
        version = batch.after_version;
        if version == target.version() {
            return Some(edits);
        }
    }
    None
}

fn run(mailbox: &Mailbox, events: &mpsc::Sender<io::Result<Event>>) {
    let mut documents = HashMap::<BufferId, SyntaxParser>::new();
    loop {
        let work = {
            let state = mailbox.state.lock().expect("syntax queue");
            let mut state = mailbox
                .ready
                .wait_while(state, |pending| {
                    pending.queue.is_empty() && !pending.prune && !pending.stopping
                })
                .expect("syntax queue");
            if state.stopping {
                return;
            }
            if std::mem::take(&mut state.prune) {
                documents.retain(|id, _| state.live.contains(id));
            }
            state.queue.pop_front()
        };
        let Some(work) = work else { continue };
        let cancelled = || work.cancelled.load(Ordering::Relaxed);
        if cancelled() {
            continue;
        }
        let request = &work.request;
        let parser = match documents.entry(request.buffer) {
            std::collections::hash_map::Entry::Occupied(entry)
                if entry.get().language() == work.language =>
            {
                entry.into_mut()
            }
            entry => {
                let Ok(parser) = SyntaxParser::new(work.language) else {
                    continue;
                };
                entry.insert_entry(parser).into_mut()
            }
        };
        let baseline = parser.baseline().cloned();
        let edits = baseline
            .as_ref()
            .and_then(|baseline| changes_since(&work.changes, baseline, &request.snapshot));
        let changes = baseline.as_ref().zip(edits.as_deref());
        if parser.reparse(&request.snapshot, changes, cancelled)
            && let Some(highlights) = parser.highlights(&request.viewports, cancelled)
            && !cancelled()
            && events
                .send(Ok(Event::SyntaxReady {
                    request: request.id,
                    buffer: request.buffer,
                    highlights,
                }))
                .is_err()
        {
            return;
        }
    }
}
