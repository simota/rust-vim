use rust_vim::fileio::run_expansion_process;
use std::{
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
#[test]
fn process_runner_drains_both_pipes_without_deadlock() {
    let mut command = Command::new("/bin/sh");
    command.args([
        "-c",
        "head -c 100000 /dev/zero; head -c 100000 /dev/zero >&2",
    ]);
    let output = run_expansion_process(
        &mut command,
        Duration::from_secs(2),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout.len(), 100000);
    assert_eq!(output.stderr.len(), 100000);
}
#[test]
fn timeout_stops_descendants_even_after_leader_exits() {
    let temp = tempfile::tempdir().unwrap();
    let mut command = Command::new("/bin/sh");
    command
        .args(["-c", "(sleep 0.3; touch marker) & exit 0"])
        .current_dir(temp.path());
    let before = Instant::now();
    assert!(
        run_expansion_process(
            &mut command,
            Duration::from_millis(50),
            &AtomicBool::new(false)
        )
        .is_err()
    );
    assert!(before.elapsed() < Duration::from_secs(2));
    std::thread::sleep(Duration::from_millis(400));
    assert!(!temp.path().join("marker").exists());
}
#[test]
fn cancelled_request_does_not_start_a_process() {
    let temp = tempfile::tempdir().unwrap();
    let cancel = AtomicBool::new(false);
    cancel.store(true, Ordering::Release);
    let mut command = Command::new("/bin/sh");
    command
        .args(["-c", "touch marker"])
        .current_dir(temp.path());
    assert!(run_expansion_process(&mut command, Duration::from_secs(2), &cancel).is_err());
    assert!(!temp.path().join("marker").exists());
}

#[test]
fn cancellation_stops_a_running_process_group() {
    let temp = tempfile::tempdir().unwrap();
    let directory = temp.path().to_path_buf();
    let cancel = std::sync::Arc::new(AtomicBool::new(false));
    let token = cancel.clone();
    let worker = std::thread::spawn(move || {
        let mut command = Command::new("/bin/sh");
        command
            .args(["-c", "touch started; sleep 2; touch marker"])
            .current_dir(directory);
        run_expansion_process(&mut command, Duration::from_secs(3), &token)
    });
    let deadline = Instant::now() + Duration::from_secs(2);
    while !temp.path().join("started").exists() {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(5));
    }
    cancel.store(true, Ordering::Release);
    assert!(worker.join().unwrap().is_err());
    assert!(!temp.path().join("marker").exists());
}

#[test]
fn filename_pipeline_passes_its_deadline_to_shell_execution() {
    use rust_vim::fileio::{ExpansionControl, resolve_filename_pattern_controlled};
    use std::path::Path;
    let temp = tempfile::tempdir().unwrap();
    let cancel = AtomicBool::new(false);
    let before = Instant::now();
    let result = resolve_filename_pattern_controlled(
        Path::new("`sleep 3; touch marker; printf name`"),
        temp.path(),
        Path::new("/bin/sh"),
        |_| None,
        ExpansionControl {
            timeout: Duration::from_millis(50),
            cancelled: &cancel,
        },
    );
    assert!(result.is_err());
    assert!(before.elapsed() < Duration::from_secs(2));
    assert!(!temp.path().join("marker").exists());
}
