//! 全文検索を1本のワーカーで走査し、待機要求は最新の1件へ集約する。
use rv_engine::SearchHighlightResult;
use rv_engine::{Event, SearchHighlightRequest};
use std::{
    io,
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
};

#[derive(Default)]
struct Pending {
    request: Option<SearchHighlightRequest>,
    stopped: bool,
}
#[derive(Default)]
struct Shared {
    pending: Mutex<Pending>,
    ready: Condvar,
    epoch: AtomicU64,
}
pub struct SearchService {
    shared: Arc<Shared>,
    worker: Option<thread::JoinHandle<()>>,
}
type ScanResult = Result<Option<Arc<SearchHighlightResult>>, String>;
impl SearchService {
    pub fn new(events: mpsc::Sender<io::Result<Event>>) -> Self {
        Self::with_scanner(events, |request, cancelled| request.run(cancelled))
    }
    fn with_scanner(
        events: mpsc::Sender<io::Result<Event>>,
        mut scan: impl FnMut(&SearchHighlightRequest, &dyn Fn() -> bool) -> ScanResult + Send + 'static,
    ) -> Self {
        let shared = Arc::new(Shared::default());
        let state = shared.clone();
        let worker = thread::spawn(move || {
            loop {
                let (request, epoch) = {
                    let pending = state.pending.lock().expect("search queue");
                    let mut pending = state
                        .ready
                        .wait_while(pending, |pending| {
                            pending.request.is_none() && !pending.stopped
                        })
                        .expect("search queue");
                    if pending.stopped {
                        return;
                    }
                    (
                        pending.request.take().expect("search request"),
                        state.epoch.load(Ordering::Acquire),
                    )
                };
                let cancelled = || state.epoch.load(Ordering::Acquire) != epoch;
                let result = scan(&request, &cancelled);
                if cancelled() {
                    continue;
                }
                let result = match result {
                    Ok(Some(map)) => Ok(map),
                    Err(error) => Err(error),
                    Ok(None) => continue,
                };
                if events
                    .send(Ok(Event::SearchHighlighted {
                        request: request.id,
                        result,
                    }))
                    .is_err()
                {
                    return;
                }
            }
        });
        Self {
            shared,
            worker: Some(worker),
        }
    }
    pub fn submit(&self, request: SearchHighlightRequest) {
        let mut pending = self.shared.pending.lock().expect("search queue");
        self.shared.epoch.fetch_add(1, Ordering::AcqRel);
        pending.request = Some(request);
        self.shared.ready.notify_one();
    }
    pub fn cancel(&self) {
        let mut pending = self.shared.pending.lock().expect("search queue");
        self.shared.epoch.fetch_add(1, Ordering::AcqRel);
        pending.request = None;
    }
}
impl Drop for SearchService {
    fn drop(&mut self) {
        {
            let mut pending = self.shared.pending.lock().expect("search queue");
            self.shared.epoch.fetch_add(1, Ordering::AcqRel);
            pending.request = None;
            pending.stopped = true;
            self.shared.ready.notify_one();
        }
        if let Some(worker) = self.worker.take()
            && let Err(error) = worker.join()
            && !thread::panicking()
        {
            std::panic::resume_unwind(error);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rv_engine::RequestId;
    use std::time::Duration;
    fn job(id: u64) -> SearchHighlightRequest {
        SearchHighlightRequest {
            id: RequestId(id),
            snapshot: rv_core::Buffer::new("foo".into()).snapshot(),
            pattern: "foo".into(),
            ignore_case: false,
            smart_case: false,
            magic: true,
            allow_overlap: false,
            visual: None,
            preview: None,
        }
    }
    #[test]
    fn pending_jobs_are_replaced_and_running_jobs_observe_cancellation() {
        let (events, receiver) = mpsc::channel();
        let (started, starts) = mpsc::channel();
        let (release, released) = mpsc::channel();
        let service = SearchService::with_scanner(events, move |request, cancelled| {
            started.send(request.id).unwrap();
            if request.id == RequestId(1) {
                released.recv_timeout(Duration::from_secs(5)).unwrap();
                assert!(cancelled());
            }
            request.run(cancelled)
        });
        service.submit(job(1));
        assert_eq!(
            starts.recv_timeout(Duration::from_secs(5)).unwrap(),
            RequestId(1)
        );
        service.submit(job(2));
        service.submit(job(3));
        assert_eq!(
            service
                .shared
                .pending
                .lock()
                .unwrap()
                .request
                .as_ref()
                .unwrap()
                .id,
            RequestId(3)
        );
        release.send(()).unwrap();
        assert_eq!(
            starts.recv_timeout(Duration::from_secs(5)).unwrap(),
            RequestId(3)
        );
        assert!(matches!(
            receiver
                .recv_timeout(Duration::from_secs(5))
                .unwrap()
                .unwrap(),
            Event::SearchHighlighted {
                request: RequestId(3),
                result: Ok(_)
            }
        ));
        drop(service);
        assert!(starts.try_recv().is_err());
        assert!(receiver.try_recv().is_err());
    }
    #[test]
    fn cancel_removes_pending_work_and_drop_joins_the_running_worker() {
        let (events, receiver) = mpsc::channel();
        let (started, starts) = mpsc::channel();
        let (release, released) = mpsc::channel();
        let service = SearchService::with_scanner(events, move |request, cancelled| {
            started.send(request.id).unwrap();
            released.recv_timeout(Duration::from_secs(5)).unwrap();
            assert!(cancelled());
            request.run(cancelled)
        });
        service.submit(job(1));
        starts.recv_timeout(Duration::from_secs(5)).unwrap();
        service.submit(job(2));
        service.cancel();
        assert!(service.shared.pending.lock().unwrap().request.is_none());
        release.send(()).unwrap();
        drop(service);
        assert!(starts.try_recv().is_err());
        assert!(receiver.try_recv().is_err());
    }

    #[test]
    fn drop_cancels_and_joins_a_scan_that_is_still_running() {
        let (events, receiver) = mpsc::channel();
        let (started, starts) = mpsc::channel();
        let (finished, finishes) = mpsc::channel();
        let service = SearchService::with_scanner(events, move |request, cancelled| {
            started.send(()).unwrap();
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            while !cancelled() {
                assert!(
                    std::time::Instant::now() < deadline,
                    "drop did not cancel scan"
                );
                thread::park_timeout(Duration::from_millis(1));
            }
            finished.send(()).unwrap();
            request.run(cancelled)
        });
        service.submit(job(1));
        starts.recv_timeout(Duration::from_secs(5)).unwrap();
        drop(service);
        finishes.try_recv().expect("drop joined the scan");
        assert!(receiver.try_recv().is_err());
    }
}
