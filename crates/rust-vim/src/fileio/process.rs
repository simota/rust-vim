use rv_core::IoError;
use std::{
    io::Read,
    os::unix::process::CommandExt,
    process::{Command, Output, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

/// 展開専用の子プロセスグループを起動し、取消/期限でグループ全体を停止する。
pub fn run_expansion_process(
    command: &mut Command,
    timeout: Duration,
    cancelled: &AtomicBool,
) -> Result<Output, IoError> {
    run_expansion_process_inner(command, timeout, cancelled).map_err(ExpansionProcessError::into_io)
}

pub(super) enum ExpansionProcessError {
    Spawn(std::io::Error),
    Other(IoError),
}
impl ExpansionProcessError {
    pub(super) fn into_io(self) -> IoError {
        match self {
            Self::Spawn(error) => IoError(error.to_string()),
            Self::Other(error) => error,
        }
    }
}
impl From<IoError> for ExpansionProcessError {
    fn from(error: IoError) -> Self {
        Self::Other(error)
    }
}

pub(super) fn run_expansion_process_inner(
    command: &mut Command,
    timeout: Duration,
    cancelled: &AtomicBool,
) -> Result<Output, ExpansionProcessError> {
    if cancelled.load(Ordering::Acquire) {
        return Err(IoError("ファイル名展開を中断しました".into()).into());
    }
    let mut child = command
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(ExpansionProcessError::Spawn)?;
    let group = rustix::process::Pid::from_raw(i32::try_from(child.id()).expect("Linux child pid"))
        .expect("positive child pid");
    let (sender, receiver) = mpsc::channel();
    let streams: Vec<Box<dyn Read + Send>> = vec![
        Box::new(child.stdout.take().expect("stdout pipe")),
        Box::new(child.stderr.take().expect("stderr pipe")),
    ];
    for (index, mut stream) in streams.into_iter().enumerate() {
        let sender = sender.clone();
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let result = stream.read_to_end(&mut bytes).map(|_| bytes);
            let _ = sender.send((index, result));
        });
    }
    drop(sender);
    let started = Instant::now();
    let mut pipes = [None, None];
    let mut status = None;
    loop {
        let failure = if cancelled.load(Ordering::Acquire) {
            Some("ファイル名展開を中断しました".to_owned())
        } else if started.elapsed() >= timeout {
            Some("ファイル名展開が期限を超えました".to_owned())
        } else {
            None
        };
        if let Some(message) = failure {
            let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
            let _ = child.wait();
            return Err(IoError(message).into());
        }
        for (index, result) in receiver.try_iter() {
            pipes[index] = Some(result);
        }
        if status.is_none() {
            match child.try_wait() {
                Ok(value) => status = value,
                Err(error) => {
                    let _ =
                        rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
                    let _ = child.wait();
                    return Err(IoError(error.to_string()).into());
                }
            }
        }
        if let Some(status) = status.filter(|_| pipes.iter().all(Option::is_some)) {
            let stdout = pipes[0]
                .take()
                .unwrap()
                .map_err(|error| IoError(error.to_string()))?;
            let stderr = pipes[1]
                .take()
                .unwrap()
                .map_err(|error| IoError(error.to_string()))?;
            return Ok(Output {
                status,
                stdout,
                stderr,
            });
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[derive(Clone, Copy)]
pub struct ExpansionControl<'a> {
    pub timeout: Duration,
    pub cancelled: &'a AtomicBool,
}
static NOT_CANCELLED: AtomicBool = AtomicBool::new(false);
impl Default for ExpansionControl<'_> {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(10),
            cancelled: &NOT_CANCELLED,
        }
    }
}
impl<'a> ExpansionControl<'a> {
    pub(super) fn start(self) -> ExpansionDeadline<'a> {
        ExpansionDeadline {
            control: self,
            started: Instant::now(),
        }
    }

    pub(super) fn check(self) -> Result<(), IoError> {
        if self.cancelled.load(Ordering::Acquire) {
            Err(IoError("ファイル名展開を中断しました".into()))
        } else {
            Ok(())
        }
    }
}

pub(super) struct ExpansionDeadline<'a> {
    control: ExpansionControl<'a>,
    started: Instant,
}
impl<'a> ExpansionDeadline<'a> {
    pub(super) fn check(&self) -> Result<(), IoError> {
        self.control.check()?;
        if self.started.elapsed() >= self.control.timeout {
            Err(IoError("ファイル名展開が期限を超えました".into()))
        } else {
            Ok(())
        }
    }
    pub(super) fn remaining(&self) -> Result<ExpansionControl<'a>, IoError> {
        self.check()?;
        Ok(ExpansionControl {
            timeout: self.control.timeout.saturating_sub(self.started.elapsed()),
            cancelled: self.control.cancelled,
        })
    }
}
