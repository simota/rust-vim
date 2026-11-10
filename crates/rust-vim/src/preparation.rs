use crate::{
    input::{RawInput, RawRead, contains_interrupt},
    shell::{PreparationFailure, PreparedFilter, PreparedFilters, prepare_filter_controlled},
};
use rv_engine::{Editor, Effect, Event, RequestId};
use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

type Message = io::Result<Event>;
struct Pending {
    request: RequestId,
    effect: Box<Effect>,
    input: RawInput,
    buffered: Vec<u8>,
    events: mpsc::Sender<Message>,
}
struct Completed {
    ready: Option<PreparedFilter>,
    buffered: Vec<u8>,
}
struct Active {
    request: RequestId,
    cancelled: Arc<AtomicBool>,
    receiver: mpsc::Receiver<Completed>,
    thread: thread::JoinHandle<()>,
}
#[derive(Default)]
pub(crate) struct PreparationTasks {
    active: Option<Active>,
    queued: Option<Pending>,
    deferred: Vec<u8>,
}
impl PreparationTasks {
    pub(crate) fn busy(&self) -> bool {
        self.active.is_some() || self.queued.is_some()
    }
    pub(crate) fn start(
        &mut self,
        request: RequestId,
        effect: Box<Effect>,
        input: RawInput,
        buffered: Vec<u8>,
        events: &mpsc::Sender<Message>,
    ) -> io::Result<()> {
        if self
            .active
            .as_ref()
            .is_some_and(|job| job.request == request)
            || self
                .queued
                .as_ref()
                .is_some_and(|job| job.request == request)
        {
            return Ok(());
        }
        let mut pending = Pending {
            request,
            effect,
            input,
            buffered,
            events: events.clone(),
        };
        if let Some(active) = &self.active {
            active.cancelled.store(true, Ordering::Release);
            if let Some(previous) = self.queued.take() {
                let mut buffered = previous.buffered;
                buffered.append(&mut pending.buffered);
                pending.buffered = buffered;
            }
            self.queued = Some(pending);
        } else {
            self.active = Some(Self::spawn(pending)?);
        }
        Ok(())
    }
    fn spawn(mut pending: Pending) -> io::Result<Active> {
        let request = pending.request;
        let cancelled = Arc::new(AtomicBool::new(false));
        let cancel = cancelled.clone();
        let (sender, receiver) = mpsc::sync_channel(1);
        let worker = thread::Builder::new()
            .name("filter-input".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let mut fatal = None;
                    let result = if cancel.load(Ordering::Acquire) {
                        Err(PreparationFailure {
                            error: rv_core::IoError("filter preparation cancelled".into()).into(),
                            interrupted: false,
                        })
                    } else {
                        prepare_filter_controlled(request, &pending.effect, || {
                            if cancel.load(Ordering::Acquire) {
                                return true;
                            }
                            if crate::message_signals::take_interrupt() {
                                pending.buffered.clear();
                                return true;
                            }
                            if contains_interrupt(&pending.buffered) {
                                pending.buffered.clear();
                                return true;
                            }
                            let space = 4096usize.saturating_sub(pending.buffered.len());
                            if space == 0 {
                                return false;
                            }
                            match pending.input.read_packet(Some(Duration::ZERO), space) {
                                Ok(RawRead::Bytes(bytes)) => {
                                    if contains_interrupt(&bytes) {
                                        pending.buffered.clear();
                                        return true;
                                    }
                                    pending.buffered.extend(bytes);
                                    false
                                }
                                Ok(RawRead::Timeout) => false,
                                Ok(RawRead::Eof) => {
                                    fatal = Some(io::Error::new(
                                        io::ErrorKind::UnexpectedEof,
                                        "terminal input closed",
                                    ));
                                    true
                                }
                                Err(error) if error.kind() == io::ErrorKind::Interrupted => false,
                                Err(error) => {
                                    fatal = Some(error);
                                    true
                                }
                            }
                        })
                    };
                    let event = if let Some(error) = fatal {
                        Err(error)
                    } else {
                        Ok(match &result {
                            Ok(_) => Event::FilterPrepared {
                                request,
                                result: Ok(()),
                            },
                            Err(failure) if failure.interrupted => {
                                Event::FilterPreparationInterrupted {
                                    request,
                                    error: failure.error.clone(),
                                }
                            }
                            Err(failure) => Event::FilterPrepared {
                                request,
                                result: Err(failure.error.clone()),
                            },
                        })
                    };
                    let completion = Completed {
                        ready: result.ok(),
                        buffered: std::mem::take(&mut pending.buffered),
                    };
                    if sender.send(completion).is_ok() {
                        let _ = pending.events.send(event);
                    }
                }));
                if result.is_err() {
                    let _ = pending
                        .events
                        .send(Err(io::Error::other("filter input worker panicked")));
                }
            })?;
        Ok(Active {
            request,
            cancelled,
            receiver,
            thread: worker,
        })
    }
    pub(crate) fn retain_pending(&mut self, editor: &Editor) {
        if let Some(job) = &self.active
            && !editor.filter_request_is_pending(job.request)
        {
            job.cancelled.store(true, Ordering::Release);
        }
        if self
            .queued
            .as_ref()
            .is_some_and(|job| !editor.filter_request_is_pending(job.request))
        {
            // A queued job has never read its descriptor; active input remains
            // gated until its completion has returned ownership to Main.
            if let Some(queued) = self.queued.take() {
                self.deferred.extend(queued.buffered);
            }
        }
    }
    pub(crate) fn finish(
        &mut self,
        request: RequestId,
        editor: &Editor,
        pool: &PreparedFilters,
    ) -> io::Result<Option<Vec<u8>>> {
        if !self
            .active
            .as_ref()
            .is_some_and(|job| job.request == request)
        {
            return Ok(None);
        }
        let job = self.active.take().expect("matching preparation");
        let completion = job.receiver.recv();
        let joined = job.thread.join();
        let mut completion = completion
            .map_err(|_| io::Error::other("filter input worker closed its result channel"))?;
        joined.map_err(|_| io::Error::other("filter input worker panicked"))?;
        completion.buffered.append(&mut self.deferred);
        if editor.filter_request_is_pending(request)
            && let Some(ready) = completion.ready.take()
        {
            pool.insert(request, ready);
        }
        if let Some(mut queued) = self.queued.take() {
            completion.buffered.append(&mut queued.buffered);
            queued.buffered = std::mem::take(&mut completion.buffered);
            self.active = Some(Self::spawn(queued)?);
        }
        Ok(Some(completion.buffered))
    }
}
impl Drop for PreparationTasks {
    fn drop(&mut self) {
        self.queued = None;
        if let Some(job) = self.active.take() {
            job.cancelled.store(true, Ordering::Release);
            let _ = job.thread.join();
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::{io::Write, os::unix::net::UnixStream};
    fn effect(editor: &mut Editor, command: &str) -> (RequestId, Box<Effect>) {
        let effects = editor
            .execute_filter_os(command.as_ref(), 0..editor.buffer().line_count())
            .unwrap();
        let [Effect::PrepareFilter { request, filter }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        (*request, filter.clone())
    }
    fn notification(receiver: &mpsc::Receiver<Message>) -> Event {
        receiver
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .unwrap()
    }
    #[test]
    fn a_short_input_returns_the_owned_command_without_reading_pending_ctrl_c() {
        let directory = tempfile::tempdir().unwrap();
        let child = directory.path().join("child");
        let mut editor = Editor::with_text("abcdef\nnext".into());
        let (id, filter) = effect(&mut editor, &format!("touch {}; cat", child.display()));
        let (source, mut peer) = UnixStream::pair().unwrap();
        let mut main = RawInput::from_fd(&source).unwrap();
        peer.write_all(b"\x03").unwrap();
        let (sender, receiver) = mpsc::channel();
        let mut tasks = PreparationTasks::default();
        tasks
            .start(
                id,
                filter,
                RawInput::from_fd(&main).unwrap(),
                Vec::new(),
                &sender,
            )
            .unwrap();
        assert!(tasks.busy());
        let event = notification(&receiver);
        assert_eq!(
            event,
            Event::FilterPrepared {
                request: id,
                result: Ok(())
            }
        );
        let pool = PreparedFilters::default();
        assert_eq!(tasks.finish(id, &editor, &pool).unwrap(), Some(Vec::new()));
        assert!(!tasks.busy());
        assert_eq!(
            main.read_packet(Some(Duration::ZERO), 1).unwrap(),
            RawRead::Bytes(vec![3])
        );
        assert!(!child.exists());
        let ready = pool.take(id).unwrap();
        assert!(pool.take(id).is_none());
        ready.run().unwrap();
        assert!(child.exists());
    }
    pub(crate) fn verify_os_signal_checkpoint() {
        let directory = tempfile::tempdir().unwrap();
        let child = directory.path().join("child");
        let body = "abcdef\n".repeat(20000);
        let mut editor = Editor::with_text(body.trim_end_matches('\n').into());
        let original = editor.buffer().text();
        let (id, filter) = effect(&mut editor, &format!("touch {}; cat", child.display()));
        let (source, _peer) = UnixStream::pair().unwrap();
        let (sender, receiver) = mpsc::channel();
        let mut signals = crate::message_signals::MessageSignals::default();
        signals.sync(true).unwrap();
        // SAFETY: invoked only by the existing isolated signal child. The
        // worker sees the coalesced flag at its next write checkpoint.
        assert_eq!(unsafe { libc::raise(libc::SIGINT) }, 0);
        assert_eq!(unsafe { libc::raise(libc::SIGINT) }, 0);
        let mut tasks = PreparationTasks::default();
        tasks
            .start(
                id,
                filter,
                RawInput::from_fd(&source).unwrap(),
                Vec::new(),
                &sender,
            )
            .unwrap();
        let event = notification(&receiver);
        assert!(
            matches!(&event, Event::FilterPreparationInterrupted { error, .. } if error.input_attempted && error.error.0.contains("Interrupted"))
        );
        assert!(!signals.pending());
        let pool = PreparedFilters::default();
        assert_eq!(tasks.finish(id, &editor, &pool).unwrap(), Some(Vec::new()));
        assert!(pool.take(id).is_none());
        assert!(!tasks.busy());
        assert!(!child.exists());
        let effects = editor.handle(event);
        assert!(!effects.iter().any(|effect| matches!(
            effect,
            Effect::RunFilter { .. } | Effect::WarnReadonly { .. }
        )));
        assert_eq!(editor.buffer().text(), original);
        assert_eq!(editor.buffer().undo_sequence(), 0);
        assert!(
            editor
                .history_output()
                .unwrap()
                .prompt()
                .starts_with("Interrupt:")
        );
    }
    #[test]
    fn the_worker_consumes_an_interrupt_at_the_native_long_input_checkpoint() {
        let directory = tempfile::tempdir().unwrap();
        let child = directory.path().join("child");
        let body = "abcdef\n".repeat(20000);
        let mut editor = Editor::with_text(body.trim_end_matches('\n').into());
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        let (id, filter) = effect(&mut editor, &format!("touch {}; cat", child.display()));
        let (source, mut peer) = UnixStream::pair().unwrap();
        let mut main = RawInput::from_fd(&source).unwrap();
        peer.write_all(b"j\x03x").unwrap();
        let (sender, receiver) = mpsc::channel();
        let mut tasks = PreparationTasks::default();
        tasks
            .start(
                id,
                filter,
                RawInput::from_fd(&main).unwrap(),
                Vec::new(),
                &sender,
            )
            .unwrap();
        let event = notification(&receiver);
        let Event::FilterPreparationInterrupted { error, .. } = &event else {
            panic!("{event:?}")
        };
        assert!(error.input_attempted);
        let path = std::path::Path::new(error.error.0.split('"').nth(1).unwrap());
        assert!(!path.parent().unwrap().exists());
        let pool = PreparedFilters::default();
        assert_eq!(tasks.finish(id, &editor, &pool).unwrap(), Some(Vec::new()));
        assert!(pool.take(id).is_none());
        assert_eq!(
            main.read_packet(Some(Duration::ZERO), 1).unwrap(),
            RawRead::Timeout
        );
        assert!(!child.exists());
        assert!(editor.handle(event).is_empty());
        assert_eq!(editor.buffer().undo_sequence(), 0);
        assert_eq!(
            editor.history_output().unwrap().prompt(),
            "Interrupt: Press ENTER or type command to continue"
        );
        assert_eq!(editor.buffer().text(), body.trim_end_matches('\n'));
    }
    #[test]
    fn regular_typeahead_is_transferred_to_main_after_the_reader_has_joined() {
        let mut editor = Editor::with_text("abcdef\n".repeat(20000).trim_end_matches('\n').into());
        let (id, filter) = effect(&mut editor, "cat");
        let (source, mut peer) = UnixStream::pair().unwrap();
        let mut main = RawInput::from_fd(&source).unwrap();
        peer.write_all(b"jx").unwrap();
        let (sender, receiver) = mpsc::channel();
        let mut tasks = PreparationTasks::default();
        tasks
            .start(
                id,
                filter,
                RawInput::from_fd(&main).unwrap(),
                Vec::new(),
                &sender,
            )
            .unwrap();
        assert!(matches!(
            notification(&receiver),
            Event::FilterPrepared { result: Ok(()), .. }
        ));
        let pool = PreparedFilters::default();
        assert_eq!(
            tasks.finish(id, &editor, &pool).unwrap(),
            Some(b"jx".to_vec())
        );
        assert_eq!(
            main.read_packet(Some(Duration::ZERO), 1).unwrap(),
            RawRead::Timeout
        );
        assert!(pool.take(id).is_some());
    }
    #[test]
    fn dropping_the_owner_joins_the_worker_and_drops_its_unclaimed_command() {
        let directory = tempfile::tempdir().unwrap();
        let child = directory.path().join("child");
        let mut editor = Editor::with_text("abcdef\n".repeat(20000).trim_end_matches('\n').into());
        let (id, filter) = effect(&mut editor, &format!("touch {}; cat", child.display()));
        let (source, _peer) = UnixStream::pair().unwrap();
        let (sender, receiver) = mpsc::channel();
        let mut tasks = PreparationTasks::default();
        tasks
            .start(
                id,
                filter,
                RawInput::from_fd(&source).unwrap(),
                Vec::new(),
                &sender,
            )
            .unwrap();
        drop(tasks);
        drop(sender);
        while let Ok(_event) = receiver.try_recv() {}
        assert!(matches!(
            receiver.recv_timeout(Duration::ZERO),
            Err(mpsc::RecvTimeoutError::Disconnected)
        ));
        assert!(!child.exists());
    }
    #[test]
    fn a_new_request_waits_for_the_stale_reader_and_only_its_command_is_installed() {
        let directory = tempfile::tempdir().unwrap();
        let first = directory.path().join("first");
        let second = directory.path().join("second");
        let mut editor = Editor::with_text("abcdef\n".repeat(20000).trim_end_matches('\n').into());
        let (old, old_filter) = effect(&mut editor, &format!("touch {}; cat", first.display()));
        let (source, _peer) = UnixStream::pair().unwrap();
        let (sender, receiver) = mpsc::channel();
        let mut tasks = PreparationTasks::default();
        tasks
            .start(
                old,
                old_filter,
                RawInput::from_fd(&source).unwrap(),
                Vec::new(),
                &sender,
            )
            .unwrap();
        editor.handle(Event::Key(rv_engine::Key::Char('\x03')));
        let (new, new_filter) = effect(&mut editor, &format!("touch {}; cat", second.display()));
        assert_ne!(old, new);
        tasks.retain_pending(&editor);
        tasks
            .start(
                new,
                new_filter,
                RawInput::from_fd(&source).unwrap(),
                Vec::new(),
                &sender,
            )
            .unwrap();
        let first_event = notification(&receiver);
        assert!(
            matches!(first_event, Event::FilterPrepared { request, .. } | Event::FilterPreparationInterrupted { request, .. } if request == old)
        );
        let pool = PreparedFilters::default();
        assert_eq!(tasks.finish(old, &editor, &pool).unwrap(), Some(Vec::new()));
        assert!(pool.take(old).is_none());
        assert!(tasks.busy());
        editor.handle(first_event);
        let second_event = notification(&receiver);
        assert_eq!(
            second_event,
            Event::FilterPrepared {
                request: new,
                result: Ok(())
            }
        );
        tasks.finish(new, &editor, &pool).unwrap();
        assert!(!tasks.busy());
        assert!(!first.exists() && !second.exists());
        pool.take(new).unwrap().run().unwrap();
        assert!(!first.exists() && second.exists());
    }
}
