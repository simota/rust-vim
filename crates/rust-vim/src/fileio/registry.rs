use super::ExpansionControl;
use rv_core::IoError;
use rv_engine::RequestId;
use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

type Requests = Arc<Mutex<BTreeMap<u64, Arc<AtomicBool>>>>;

/// 実行ループが所有し、要求ごとの展開ワーカーを取り消す。
#[derive(Default)]
pub struct ExpansionRegistry {
    requests: Requests,
}

impl ExpansionRegistry {
    pub fn begin(&self, request: RequestId) -> Result<ExpansionLease, IoError> {
        let mut requests = self.requests.lock().expect("expansion registry lock");
        if requests.contains_key(&request.0) {
            return Err(IoError("ファイル名展開の要求IDが重複しています".into()));
        }
        let cancelled = Arc::new(AtomicBool::new(false));
        requests.insert(request.0, cancelled.clone());
        Ok(ExpansionLease {
            request,
            cancelled,
            requests: self.requests.clone(),
        })
    }

    pub fn cancel(&self, request: RequestId) {
        if let Some(cancelled) = self
            .requests
            .lock()
            .expect("expansion registry lock")
            .remove(&request.0)
        {
            cancelled.store(true, Ordering::Release);
        }
    }
}

impl Drop for ExpansionRegistry {
    fn drop(&mut self) {
        let mut requests = self.requests.lock().expect("expansion registry lock");
        for cancelled in requests.values() {
            cancelled.store(true, Ordering::Release);
        }
        requests.clear();
    }
}

/// ワーカーが所有する登録。完了時に同じ世代の登録だけを除去する。
pub struct ExpansionLease {
    request: RequestId,
    cancelled: Arc<AtomicBool>,
    requests: Requests,
}

impl ExpansionLease {
    pub fn control(&self, timeout: Duration) -> ExpansionControl<'_> {
        ExpansionControl {
            timeout,
            cancelled: &self.cancelled,
        }
    }
}

impl Drop for ExpansionLease {
    fn drop(&mut self) {
        let mut requests = self.requests.lock().expect("expansion registry lock");
        if requests
            .get(&self.request.0)
            .is_some_and(|current| Arc::ptr_eq(current, &self.cancelled))
        {
            requests.remove(&self.request.0);
        }
    }
}
