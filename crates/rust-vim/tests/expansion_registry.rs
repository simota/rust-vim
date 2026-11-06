use rust_vim::fileio::ExpansionRegistry;
use rv_engine::RequestId;
use std::{sync::atomic::Ordering, time::Duration};

#[test]
fn duplicate_live_requests_are_rejected_and_completion_releases_id() {
    let registry = ExpansionRegistry::default();
    let first = registry.begin(RequestId(1)).unwrap();
    assert!(registry.begin(RequestId(1)).is_err());
    drop(first);
    assert!(registry.begin(RequestId(1)).is_ok());
}

#[test]
fn cancellation_is_isolated_and_old_completion_preserves_reused_id() {
    let registry = ExpansionRegistry::default();
    let old = registry.begin(RequestId(1)).unwrap();
    let other = registry.begin(RequestId(2)).unwrap();
    registry.cancel(RequestId(1));
    assert!(
        old.control(Duration::from_secs(1))
            .cancelled
            .load(Ordering::Acquire)
    );
    assert!(
        !other
            .control(Duration::from_secs(1))
            .cancelled
            .load(Ordering::Acquire)
    );
    let new = registry.begin(RequestId(1)).unwrap();
    drop(old);
    assert!(registry.begin(RequestId(1)).is_err());
    registry.cancel(RequestId(1));
    assert!(
        new.control(Duration::from_secs(1))
            .cancelled
            .load(Ordering::Acquire)
    );
}

#[test]
fn dropping_registry_cancels_every_outstanding_lease() {
    let registry = ExpansionRegistry::default();
    let first = registry.begin(RequestId(1)).unwrap();
    let second = registry.begin(RequestId(2)).unwrap();
    drop(registry);
    for lease in [first, second] {
        assert!(
            lease
                .control(Duration::from_secs(1))
                .cancelled
                .load(Ordering::Acquire)
        );
    }
}

#[test]
fn registry_cancellation_interrupts_a_running_shell() {
    let temp = tempfile::tempdir().unwrap();
    let registry = ExpansionRegistry::default();
    let lease = registry.begin(RequestId(7)).unwrap();
    let directory = temp.path().to_path_buf();
    let worker = std::thread::spawn(move || {
        let mut command = std::process::Command::new("/bin/sh");
        command
            .args(["-c", "touch started; sleep 3; touch finished"])
            .current_dir(directory);
        let control = lease.control(Duration::from_secs(5));
        rust_vim::fileio::run_expansion_process(&mut command, control.timeout, control.cancelled)
    });
    let start = std::time::Instant::now();
    while !temp.path().join("started").exists() {
        assert!(start.elapsed() < Duration::from_secs(2));
        std::thread::sleep(Duration::from_millis(5));
    }
    registry.cancel(RequestId(7));
    assert!(worker.join().unwrap().is_err());
    assert!(start.elapsed() < Duration::from_secs(2));
    assert!(!temp.path().join("finished").exists());
}
