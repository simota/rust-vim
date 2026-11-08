use rv_core::IoError;
use rv_tui::{KeyCode, KeyEventKind, Terminal, TerminalEvent};
use std::{
    ffi::OsStr,
    io::{self, Write},
    os::unix::process::CommandExt,
    process::{Command, ExitStatus},
    sync::{
        Condvar, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Default)]
pub struct TerminalInputGate {
    paused: AtomicBool,
    lock: Mutex<()>,
    changed: Condvar,
}
impl TerminalInputGate {
    pub fn read(&self) -> io::Result<TerminalEvent> {
        loop {
            let mut guard = self.lock.lock().expect("terminal input lock");
            while self.paused.load(Ordering::Acquire) {
                guard = self.changed.wait(guard).expect("terminal input lock");
            }
            if rv_tui::poll(std::time::Duration::from_millis(20))? {
                return rv_tui::read();
            }
        }
    }
    fn pause(&self) -> InputPause<'_> {
        self.paused.store(true, Ordering::Release);
        let guard = self.lock.lock().expect("terminal input lock");
        self.paused.store(true, Ordering::Release);
        InputPause {
            gate: self,
            guard: Some(guard),
        }
    }
}
struct InputPause<'a> {
    gate: &'a TerminalInputGate,
    guard: Option<MutexGuard<'a, ()>>,
}
impl Drop for InputPause<'_> {
    fn drop(&mut self) {
        self.guard.take();
        self.gate.paused.store(false, Ordering::Release);
        self.gate.changed.notify_all();
    }
}

pub struct ShellResponse<K = TerminalEvent> {
    pub result: Result<ExitStatus, IoError>,
    pub next_key: Option<K>,
}

pub fn run_interactive(
    terminal: &Terminal,
    input: &TerminalInputGate,
    settings: crate::fileio::ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
) -> io::Result<ShellResponse> {
    let _input = input.pause();
    run_interactive_with_ack(terminal, settings, shellquote, script, acknowledge)
}

pub fn run_interactive_with_ack<K>(
    terminal: &Terminal,
    settings: crate::fileio::ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    mut acknowledge: impl FnMut() -> io::Result<Option<K>>,
) -> io::Result<ShellResponse<K>> {
    let shell_program = settings.program;
    let mut signals = ShellSignals::ignore()?;
    let result = terminal.with_cooked_mode(|| {
        use std::os::unix::ffi::OsStrExt;
        let mut out = io::stdout();
        out.write_all(b":!")?;
        out.write_all(script.as_bytes())?;
        out.write_all(b"\n")?;
        out.flush()?;
        let result = (|| {
            let mut command = crate::fileio::prepare_shell_command(
                settings,
                shellquote,
                script,
                &std::env::current_dir().map_err(|e| IoError(e.to_string()))?,
            )?;
            reset_child_signals(&mut command);
            command
                .status()
                .map_err(|_| IoError(format!("Cannot execute shell {}", shell_program.display())))
        })();
        match &result {
            Ok(status) => {
                if let Some(message) = rv_engine::shell_status_message(*status, shell_program) {
                    writeln!(out, "{message}")?;
                }
            }
            Err(error) => writeln!(out, "{}", error.0)?,
        }
        let next_key = acknowledge()?;
        Ok(ShellResponse { result, next_key })
    });
    let restored = signals.restore();
    match (result, restored) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
        (Err(work), Err(restore)) => Err(io::Error::other(format!("{work}; {restore}"))),
    }
}

fn acknowledge() -> io::Result<Option<TerminalEvent>> {
    let mut out = io::stdout();
    // crossterm's cooked snapshot stays owned by with_cooked_mode.
    let raw = |tty: &dyn std::os::fd::AsFd| -> io::Result<()> {
        let mut attrs = rustix::termios::tcgetattr(tty)?;
        attrs.make_raw();
        rustix::termios::tcsetattr(tty, rustix::termios::OptionalActions::Now, &attrs)?;
        Ok(())
    };
    if rustix::termios::tcgetattr(io::stdin()).is_ok() {
        raw(&io::stdin())?;
    } else {
        raw(&std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/tty")?)?;
    }
    out.write_all(b"\r\nPress ENTER or type command to continue")?;
    out.flush()?;
    loop {
        let event = rv_tui::read()?;
        if let TerminalEvent::Key(key) = event {
            if key.kind == KeyEventKind::Release {
                continue;
            }
            let next_key =
                (!matches!(key.code, KeyCode::Enter | KeyCode::Esc | KeyCode::Char(' ')))
                    .then_some(event);
            return Ok(next_key);
        }
    }
}

struct ShellSignals {
    saved: Option<[libc::sigaction; 2]>,
}
fn disposition(signal: i32, handler: usize) -> io::Result<libc::sigaction> {
    // SAFETY: both sigaction objects are initialized and remain live for the calls.
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = handler;
        libc::sigemptyset(&mut action.sa_mask);
        let mut old = std::mem::MaybeUninit::uninit();
        if libc::sigaction(signal, &action, old.as_mut_ptr()) != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(old.assume_init())
    }
}
impl ShellSignals {
    fn ignore() -> io::Result<Self> {
        let first = disposition(libc::SIGINT, libc::SIG_IGN)?;
        match disposition(libc::SIGQUIT, libc::SIG_IGN) {
            Ok(second) => Ok(Self {
                saved: Some([first, second]),
            }),
            Err(error) => {
                // SAFETY: first is the previously returned initialized disposition.
                if unsafe { libc::sigaction(libc::SIGINT, &first, std::ptr::null_mut()) } != 0 {
                    return Err(io::Error::other(format!(
                        "{error}; {}",
                        io::Error::last_os_error()
                    )));
                }
                Err(error)
            }
        }
    }
    fn restore(&mut self) -> io::Result<()> {
        let Some(saved) = self.saved.take() else {
            return Ok(());
        };
        let mut errors = Vec::new();
        for (signal, action) in [libc::SIGINT, libc::SIGQUIT].into_iter().zip(saved) {
            // SAFETY: action is an initialized disposition saved by sigaction.
            if unsafe { libc::sigaction(signal, &action, std::ptr::null_mut()) } != 0 {
                errors.push(io::Error::last_os_error().to_string());
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(io::Error::other(errors.join("; ")))
        }
    }
}
impl Drop for ShellSignals {
    fn drop(&mut self) {
        if let Err(error) = self.restore() {
            eprintln!("シグナル設定の復元に失敗しました: {error}");
        }
    }
}
pub(crate) fn reset_child_signals(command: &mut Command) {
    // SAFETY: the child callback only calls async-signal-safe sigaction operations.
    unsafe {
        command.pre_exec(|| {
            disposition(libc::SIGINT, libc::SIG_DFL)?;
            disposition(libc::SIGQUIT, libc::SIG_DFL)?;
            Ok(())
        });
    }
}

/// Headless drivers execute the same argv without owning an interactive terminal.
pub fn run_captured(
    command: impl AsRef<OsStr>,
    shell: &std::path::Path,
    flag: &OsStr,
    quote: &OsStr,
    xquote: &OsStr,
    xescape: &OsStr,
) -> Result<ExitStatus, IoError> {
    let cwd = std::env::current_dir().map_err(|error| IoError(error.to_string()))?;
    let mut command = crate::fileio::prepare_shell_command(
        crate::fileio::ExpansionShell {
            program: shell,
            command_flag: flag,
            xquote,
            xescape,
        },
        quote,
        command.as_ref(),
        &cwd,
    )?;
    command
        .stdin(std::process::Stdio::null())
        .output()
        .map(|output| output.status)
        .map_err(|_| IoError(format!("Cannot execute shell {}", shell.display())))
}

pub struct FilterInput<'a> {
    pub snapshot: &'a rv_core::Snapshot,
    pub lines: std::ops::Range<usize>,
    pub options: rv_core::FileOptions,
}
pub fn run_filter_snapshot(
    settings: crate::fileio::ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: FilterInput<'_>,
    cwd: &std::path::Path,
) -> Result<rv_engine::FilterResult, IoError> {
    run_shell_io_snapshot(
        settings,
        shellquote,
        script,
        input,
        cwd,
        rv_engine::ShellIoMode::Replace,
    )
}
pub fn run_shell_io_snapshot(
    settings: crate::fileio::ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: FilterInput<'_>,
    cwd: &std::path::Path,
    mode: rv_engine::ShellIoMode,
) -> Result<rv_engine::FilterResult, IoError> {
    let bytes = if mode == rv_engine::ShellIoMode::Read {
        None
    } else {
        let snapshot = input
            .snapshot
            .select_lines(input.lines)
            .ok_or_else(|| IoError("filterの行範囲が不正です".into()))?;
        let mut options = input.options;
        options.endofline = true;
        let bytes = if snapshot.is_empty_buffer() {
            Vec::new()
        } else {
            crate::fileio::encode(snapshot.byte_text(), options)
                .map_err(|error| IoError(error.to_string()))?
        };
        Some(bytes)
    };
    let output = crate::fileio::run_shell_io_command(
        settings,
        shellquote,
        script,
        bytes.as_deref(),
        cwd,
        mode,
    )?;
    let text = if output.output.is_empty() {
        None
    } else {
        Some(crate::fileio::decode(&output.output).text)
    };
    Ok(rv_engine::FilterResult {
        status: output.status,
        output: text,
    })
}
pub struct FilterResponse<K = TerminalEvent> {
    pub result: Result<rv_engine::FilterResult, IoError>,
    pub next_key: Option<K>,
}
pub fn run_filter_interactive(
    terminal: &Terminal,
    input: &TerminalInputGate,
    settings: crate::fileio::ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    filter: FilterInput<'_>,
) -> io::Result<FilterResponse> {
    let _input = input.pause();
    run_filter_interactive_with_ack(terminal, settings, shellquote, script, filter, acknowledge)
}

pub fn run_filter_interactive_with_ack<K>(
    terminal: &Terminal,
    settings: crate::fileio::ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    filter: FilterInput<'_>,
    acknowledge: impl FnMut() -> io::Result<Option<K>>,
) -> io::Result<FilterResponse<K>> {
    run_shell_io_interactive_with_ack(
        terminal,
        settings,
        shellquote,
        script,
        filter,
        rv_engine::ShellIoMode::Replace,
        acknowledge,
    )
}
pub fn run_shell_io_interactive_with_ack<K>(
    terminal: &Terminal,
    settings: crate::fileio::ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    filter: FilterInput<'_>,
    mode: rv_engine::ShellIoMode,
    mut acknowledge: impl FnMut() -> io::Result<Option<K>>,
) -> io::Result<FilterResponse<K>> {
    let mut signals = ShellSignals::ignore()?;
    let cwd = std::env::current_dir()?;
    let result = terminal.with_cooked_mode(|| {
        let result = run_shell_io_snapshot(settings, shellquote, script, filter, &cwd, mode);
        let message = match &result {
            Ok(result) => rv_engine::shell_status_message(result.status, settings.program),
            Err(error) => Some(error.0.clone()),
        };
        let needs_ack = message.is_some() || mode == rv_engine::ShellIoMode::Write;
        if let Some(message) = message {
            writeln!(io::stdout(), "{message}")?;
        }
        let next_key = if needs_ack { acknowledge()? } else { None };
        Ok(FilterResponse { result, next_key })
    });
    let restored = signals.restore();
    match (result, restored) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
        (Err(work), Err(restore)) => Err(io::Error::other(format!("{work}; {restore}"))),
    }
}

pub fn wait_for_ack_with<K>(
    terminal: &Terminal,
    acknowledge: impl FnOnce() -> io::Result<Option<K>>,
) -> io::Result<Option<K>> {
    let mut signals = ShellSignals::ignore()?;
    let result = terminal.with_cooked_mode(acknowledge);
    let restored = signals.restore();
    match (result, restored) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
        (Err(work), Err(restore)) => Err(io::Error::other(format!("{work}; {restore}"))),
    }
}
