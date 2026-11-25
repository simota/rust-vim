use rv_core::IoError;
use rv_tui::{KeyEventKind, Terminal, TerminalEvent};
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
    acknowledge: impl FnMut() -> io::Result<Option<K>>,
) -> io::Result<ShellResponse<K>> {
    run_interactive_with_display(
        terminal,
        settings,
        shellquote,
        script,
        ShellDisplay::default(),
        acknowledge,
    )
}

#[derive(Default)]
pub(crate) struct ShellDisplay<'a> {
    pub silence: rv_engine::ExSilence,
    pub warn_modified: bool,
    pub save_error: Option<&'a str>,
    pub screen: rv_tui::CookedScreen<'a>,
    pub output: rv_tui::TerminalOutput<'a>,
    pub mac: bool,
}

pub(crate) fn run_interactive_with_display<K>(
    terminal: &Terminal,
    settings: crate::fileio::ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    display: ShellDisplay<'_>,
    mut acknowledge: impl FnMut() -> io::Result<Option<K>>,
) -> io::Result<ShellResponse<K>> {
    let shell_program = settings.program;
    let mut signals = ShellSignals::ignore()?;
    let quiet = display.silence != rv_engine::ExSilence::Inherit;
    let save_error = display
        .save_error
        .filter(|_| display.silence != rv_engine::ExSilence::MessagesAndErrors);
    if !quiet || save_error.is_some() {
        let mut out = io::stdout();
        let (_, rows) = rv_tui::size()?;
        write!(out, "\x1b[{};1H", rows.max(1))?;
        if let Some(error) = save_error {
            let line = rv_engine::format_native_message(error.as_bytes(), false);
            write!(out, "{}\x1b[K\r\n", line.display())?;
        }
        if !quiet {
            out.write_all(b":!")?;
            let quoted = crate::fileio::quote_shell_script(shellquote, script);
            let line = rv_engine::format_highlighted_message(&quoted, display.mac);
            let bytes = line.display().as_bytes();
            let mut start = 0;
            for highlight in line.highlights() {
                out.write_all(&bytes[start..highlight.display.start])?;
                rv_tui::write_special_key(
                    &mut out,
                    &line.display()[highlight.display.clone()],
                    display.output,
                )?;
                start = highlight.display.end;
            }
            out.write_all(&bytes[start..])?;
            out.write_all(b"\x1b[K\r")?;
        }
        out.flush()?;
    }
    let result = terminal.with_cooked_screen(display.screen, || {
        let mut out = io::stdout();
        if !quiet || save_error.is_some() {
            if display.screen.enter == Some(&[]) {
                let (_, rows) = rv_tui::size()?;
                rv_tui::move_cursor(
                    &mut out,
                    0,
                    rows.saturating_sub(1),
                    display.output.cursor_address,
                )?;
            }
            out.write_all(b"\n")?;
            if display.warn_modified {
                out.write_all(b"[No write since last change]\n")?;
            }
            out.flush()?;
        }
        if shell_program.as_os_str().is_empty() {
            let result = Err(IoError(rv_engine::EMPTY_SHELL_DIAGNOSTIC.into()));
            let next_key = if display.silence == rv_engine::ExSilence::MessagesAndErrors {
                None
            } else {
                if !quiet {
                    out.write_all(b"\n")?;
                }
                out.write_all(rv_engine::EMPTY_SHELL_DIAGNOSTIC.as_bytes())?;
                acknowledge()?
            };
            return Ok(ShellResponse { result, next_key });
        }
        let result = (|| {
            let mut command = crate::fileio::prepare_shell_command(
                settings,
                shellquote,
                script,
                &std::env::current_dir().map_err(|e| IoError(e.to_string()))?,
            )?;
            reset_child_signals(&mut command);
            shell_command_status(command.status(), shell_program, display.silence)
        })();
        if quiet {
            let next_key = if save_error.is_some() {
                acknowledge()?
            } else {
                None
            };
            return Ok(ShellResponse { result, next_key });
        }
        match &result {
            Ok(status) => {
                if let Some(message) = rv_engine::shell_status_message(*status, shell_program) {
                    writeln!(out, "\n{message}")?;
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
            match crate::app::decoded_key(rv_tui::DecodedInput::Key(key))
                .map(rv_engine::Key::external_acknowledgement)
            {
                Some(rv_engine::ExternalAcknowledgement::Ignore) | None => continue,
                Some(rv_engine::ExternalAcknowledgement::Consume) => return Ok(None),
                Some(rv_engine::ExternalAcknowledgement::Replay) => return Ok(Some(event)),
            }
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
    run_captured_with_silence(
        command,
        shell,
        flag,
        quote,
        xquote,
        xescape,
        rv_engine::ExSilence::Inherit,
    )
}

pub fn run_captured_with_silence(
    command: impl AsRef<OsStr>,
    shell: &std::path::Path,
    flag: &OsStr,
    quote: &OsStr,
    xquote: &OsStr,
    xescape: &OsStr,
    silence: rv_engine::ExSilence,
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
    let status = command
        .stdin(std::process::Stdio::null())
        .output()
        .map(|output| output.status);
    shell_command_status(status, shell, silence)
}

fn shell_command_status(
    status: io::Result<ExitStatus>,
    shell: &std::path::Path,
    silence: rv_engine::ExSilence,
) -> Result<ExitStatus, IoError> {
    match status {
        Ok(status) => Ok(status),
        Err(error) => {
            if silence != rv_engine::ExSilence::Inherit
                && let Some(output) = crate::fileio::FilterOutput::shell_exec_failure(&error)
            {
                return Ok(output.status);
            }
            Err(IoError(format!("Cannot execute shell {}", shell.display())))
        }
    }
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
    run_shell_io_snapshot_configured(
        settings,
        shellquote,
        script,
        input,
        cwd,
        crate::fileio::ShellIoConfig {
            mode,
            options: &rv_engine::ShellIoOptions::default(),
        },
    )
}
pub fn run_shell_io_snapshot_configured(
    settings: crate::fileio::ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: FilterInput<'_>,
    cwd: &std::path::Path,
    config: crate::fileio::ShellIoConfig<'_>,
) -> Result<rv_engine::FilterResult, IoError> {
    run_shell_io_snapshot_controlled(settings, shellquote, script, input, cwd, config, None)
}
fn run_shell_io_snapshot_controlled(
    settings: crate::fileio::ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: FilterInput<'_>,
    cwd: &std::path::Path,
    config: crate::fileio::ShellIoConfig<'_>,
    terminal: Option<crate::fileio::PipeInput<'_>>,
) -> Result<rv_engine::FilterResult, IoError> {
    let directory = config
        .options
        .temporary
        .then(crate::fileio::filter_temp_directory)
        .transpose()?;
    let input_path = directory
        .as_ref()
        .map(|directory| directory.path().join("input"));
    let bytes = encode_filter_input(&input, config, input_path.as_deref())?;
    let output = if let Some(directory) = directory {
        crate::fileio::prepare_shell_io_plan_in(
            directory,
            settings,
            shellquote,
            script,
            bytes.as_ref(),
            cwd,
            config,
        )?
        .run()?
    } else {
        crate::fileio::run_shell_io_command_controlled(
            settings,
            shellquote,
            script,
            bytes.as_ref().map(|input| input.bytes.as_slice()),
            cwd,
            config,
            terminal,
        )?
    };
    decode_filter_output(output, &input.options, config)
}

fn encode_filter_input(
    input: &FilterInput<'_>,
    config: crate::fileio::ShellIoConfig<'_>,
    input_path: Option<&std::path::Path>,
) -> Result<Option<crate::fileio::ShellInput>, IoError> {
    encode_filter_input_controlled(input, config, input_path, None).map_err(|failure| {
        debug_assert!(!failure.interrupted);
        failure.error.error
    })
}
fn encode_filter_input_controlled(
    input: &FilterInput<'_>,
    config: crate::fileio::ShellIoConfig<'_>,
    input_path: Option<&std::path::Path>,
    check: Option<&mut dyn FnMut() -> bool>,
) -> Result<Option<crate::fileio::ShellInput>, PreparationFailure> {
    let mode = config.mode;
    let bytes = if mode == rv_engine::ShellIoMode::Read {
        None
    } else {
        let snapshot = input
            .snapshot
            .select_lines(input.lines.clone())
            .ok_or_else(|| IoError("filterの行範囲が不正です".into()))?;
        let mut options = input.options.clone();
        options.endofline = !((input.lines.end == input.snapshot.line_count()
            && !input.options.endofline)
            || (config.options.file_options.is_binary() && config.options.no_eol_at_end));
        if let Some(format) = config.options.file_options.format {
            options.format = format;
        } else if config.options.file_options.is_binary() {
            options.format = crate::fileio::FileFormat::Unix;
        }
        if let Some(encoding) = config.options.file_options.encoding.clone() {
            options.encoding = encoding;
        }
        let encoding = options.encoding.clone();
        let conversion_error = |error: crate::fileio::EncodeError| {
            let error = IoError(error.to_string());
            PreparationFailure::from(if let Some(path) = input_path {
                crate::fileio::input_conversion_diagnostic(path, &encoding)
            } else {
                error
            })
        };
        let bytes = if !config.options.temporary {
            let mut bytes = snapshot.byte_text().to_bytes();
            if !(config.options.no_eol_at_end
                || (input.lines.end == input.snapshot.line_count() && !input.options.endofline))
            {
                bytes.push(b'\n');
            }
            crate::fileio::ShellInput::single(bytes)
        } else {
            if snapshot.is_empty_buffer() {
                options.endofline = false;
                options.bom = false;
            }
            if let Some(check) = check {
                crate::fileio::encode_shell_input_controlled(
                    snapshot.byte_text(),
                    options,
                    config.options.file_options.is_binary(),
                    check,
                )
                .map_err(conversion_error)?
                .ok_or_else(|| PreparationFailure {
                    error: IoError("Interrupted".into()).into(),
                    interrupted: true,
                })?
            } else {
                crate::fileio::encode_shell_input(
                    snapshot.byte_text(),
                    options,
                    config.options.file_options.is_binary(),
                )
                .map_err(conversion_error)?
            }
        };
        Some(bytes)
    };
    Ok(bytes)
}
fn decode_filter_output(
    output: crate::fileio::FilterOutput,
    options: &rv_core::FileOptions,
    config: crate::fileio::ShellIoConfig<'_>,
) -> Result<rv_engine::FilterResult, IoError> {
    let mode = config.mode;
    let adopt_options = config.options.temporary
        && config.options.file_options.read_edit
        && mode == rv_engine::ShellIoMode::Read;
    let mut file_options = None;
    let mut no_eol = false;
    let text = if config.options.temporary && (!output.output.is_empty() || adopt_options) {
        let mut read_options = config.options.file_options.clone();
        read_options.keep_bom = options.bom && !adopt_options;
        let mut decoded = crate::fileio::decode_configured(&output.output, read_options);
        no_eol = !decoded.empty_buffer && !decoded.options.endofline;
        if adopt_options {
            if decoded.empty_buffer {
                decoded.options.endofline = true;
            }
            file_options = Some(decoded.options);
        }
        (!decoded.empty_buffer).then_some(decoded.text)
    } else if output.output.is_empty() {
        None
    } else {
        no_eol = !output.output.ends_with(b"\n");
        let mut bytes = Vec::new();
        for (at, line) in output.output.split_inclusive(|b| *b == b'\n').enumerate() {
            if at > 0 {
                bytes.push(b'\n');
            }
            let line = line.strip_suffix(b"\n").unwrap_or(line);
            bytes.extend_from_slice(if config.options.file_options.default_binary {
                line
            } else {
                line.strip_suffix(b"\r").unwrap_or(line)
            });
        }
        Some(rv_core::ByteText::from_bytes(&bytes))
    };
    Ok(rv_engine::FilterResult {
        no_eol,
        status: output.status,
        output: text,
        file_options,
    })
}

pub struct PreparedFilter {
    files: crate::fileio::PreparedShellIo,
    options: rv_core::FileOptions,
    shell_io: rv_engine::ShellIoOptions,
    mode: rv_engine::ShellIoMode,
    shell: std::path::PathBuf,
}
impl PreparedFilter {
    pub fn run(self) -> Result<rv_engine::FilterResult, IoError> {
        decode_filter_output(
            self.files.run()?,
            &self.options,
            crate::fileio::ShellIoConfig {
                mode: self.mode,
                options: &self.shell_io,
            },
        )
    }
}
#[derive(Default)]
pub struct PreparedFilters {
    values: std::cell::RefCell<std::collections::BTreeMap<u64, PreparedFilter>>,
}
impl PreparedFilters {
    pub fn prepare(
        &self,
        request: rv_engine::RequestId,
        effect: &rv_engine::Effect,
    ) -> Result<(), rv_engine::FilterPreparationError> {
        if self.values.borrow().contains_key(&request.0) {
            return Ok(());
        }
        let ready = prepare_filter_controlled(request, effect, || false).map_err(|failure| {
            debug_assert!(!failure.interrupted);
            failure.error
        })?;
        self.insert(request, ready);
        Ok(())
    }
    pub(crate) fn insert(&self, request: rv_engine::RequestId, ready: PreparedFilter) {
        self.values.borrow_mut().insert(request.0, ready);
    }
    pub fn take(&self, request: rv_engine::RequestId) -> Option<PreparedFilter> {
        self.values.borrow_mut().remove(&request.0)
    }
    pub fn retain_pending(&self, editor: &rv_engine::Editor) {
        self.values
            .borrow_mut()
            .retain(|id, _| editor.filter_request_is_pending(rv_engine::RequestId(*id)));
    }
}

#[derive(Debug)]
pub(crate) struct PreparationFailure {
    pub error: rv_engine::FilterPreparationError,
    pub interrupted: bool,
}
impl From<IoError> for PreparationFailure {
    fn from(error: IoError) -> Self {
        Self {
            error: error.into(),
            interrupted: false,
        }
    }
}
pub(crate) fn prepare_filter_controlled(
    request: rv_engine::RequestId,
    effect: &rv_engine::Effect,
    mut check: impl FnMut() -> bool,
) -> Result<PreparedFilter, PreparationFailure> {
    let rv_engine::Effect::RunFilter {
        request: id,
        command,
        shell,
        command_flag,
        shellquote,
        xquote,
        xescape,
        snapshot,
        lines,
        options,
        mode,
        shell_io,
    } = effect
    else {
        return Err(IoError("filterの準備内容が不正です".into()).into());
    };
    if *id != request {
        return Err(IoError("filterの準備要求が一致しません".into()).into());
    }
    let input = FilterInput {
        snapshot,
        lines: lines.clone(),
        options: options.clone(),
    };
    let config = crate::fileio::ShellIoConfig {
        mode: *mode,
        options: shell_io,
    };
    let directory = crate::fileio::filter_temp_directory()?;
    let bytes = encode_filter_input_controlled(
        &input,
        config,
        Some(&directory.path().join("input")),
        Some(&mut check),
    )
    .map_err(|failure| PreparationFailure {
        error: rv_engine::FilterPreparationError {
            error: if failure.interrupted {
                crate::fileio::interrupted_input_diagnostic(&directory.path().join("input"))
            } else {
                failure.error.error
            },
            input_attempted: *mode != rv_engine::ShellIoMode::Read,
        },
        interrupted: failure.interrupted,
    })?;
    let settings = crate::fileio::ExpansionShell {
        program: shell,
        command_flag,
        xquote,
        xescape,
    };
    let cwd = std::env::current_dir().map_err(|error| IoError(error.to_string()))?;
    let files = crate::fileio::prepare_shell_io_controlled_in(
        directory,
        settings,
        shellquote,
        command,
        bytes.as_ref().map(|plan| crate::fileio::ControlledInput {
            plan,
            check: &mut check,
        }),
        &cwd,
        config,
    )
    .map_err(|failure| PreparationFailure {
        error: rv_engine::FilterPreparationError {
            error: failure.error,
            input_attempted: *mode != rv_engine::ShellIoMode::Read,
        },
        interrupted: failure.interrupted,
    })?;
    Ok(PreparedFilter {
        files,
        options: options.clone(),
        shell_io: shell_io.clone(),
        mode: *mode,
        shell: shell.clone(),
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
    acknowledge: impl FnMut() -> io::Result<Option<K>>,
) -> io::Result<FilterResponse<K>> {
    run_shell_io_interactive_configured_with_ack(
        terminal,
        settings,
        shellquote,
        script,
        filter,
        crate::fileio::ShellIoConfig {
            mode,
            options: &rv_engine::ShellIoOptions::default(),
        },
        acknowledge,
    )
}
pub fn run_shell_io_interactive_configured_with_ack<K>(
    terminal: &Terminal,
    settings: crate::fileio::ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    filter: FilterInput<'_>,
    config: crate::fileio::ShellIoConfig<'_>,
    mut acknowledge: impl FnMut() -> io::Result<Option<K>>,
) -> io::Result<FilterResponse<K>> {
    let mut read = |_, _| Ok(crate::input::RawRead::Timeout);
    let mut unread = |_: &[u8]| {};
    run_shell_io_interactive_configured_with_input(
        terminal,
        settings,
        shellquote,
        script,
        filter,
        config,
        ShellIoInput {
            read: &mut read,
            unread: &mut unread,
            acknowledge: &mut acknowledge,
        },
    )
}
pub struct ShellIoInput<'a, K> {
    pub read:
        &'a mut dyn FnMut(Option<std::time::Duration>, usize) -> io::Result<crate::input::RawRead>,
    pub unread: &'a mut dyn FnMut(&[u8]),
    pub acknowledge: &'a mut dyn FnMut() -> io::Result<Option<K>>,
}
pub fn run_shell_io_interactive_configured_with_input<K>(
    terminal: &Terminal,
    settings: crate::fileio::ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    filter: FilterInput<'_>,
    config: crate::fileio::ShellIoConfig<'_>,
    input: ShellIoInput<'_, K>,
) -> io::Result<FilterResponse<K>> {
    let cwd = std::env::current_dir()?;
    run_shell_io_interactive_work(
        terminal,
        settings.program,
        config.mode,
        config.options.silence,
        input,
        |terminal| {
            run_shell_io_snapshot_controlled(
                settings,
                shellquote,
                script,
                filter,
                &cwd,
                config,
                Some(terminal),
            )
        },
    )
}
pub fn run_prepared_filter_interactive<K>(
    terminal: &Terminal,
    prepared: PreparedFilter,
    input: ShellIoInput<'_, K>,
) -> io::Result<FilterResponse<K>> {
    let shell = prepared.shell.clone();
    run_shell_io_interactive_work(
        terminal,
        &shell,
        prepared.mode,
        prepared.shell_io.silence,
        input,
        |_| prepared.run(),
    )
}
fn run_shell_io_interactive_work<K>(
    terminal: &Terminal,
    shell: &std::path::Path,
    mode: rv_engine::ShellIoMode,
    silence: rv_engine::ExSilence,
    input: ShellIoInput<'_, K>,
    run: impl FnOnce(crate::fileio::PipeInput<'_>) -> Result<rv_engine::FilterResult, IoError>,
) -> io::Result<FilterResponse<K>> {
    if shell.as_os_str().is_empty() {
        return Ok(FilterResponse {
            result: run(crate::fileio::PipeInput {
                read: input.read,
                unread: input.unread,
            }),
            next_key: None,
        });
    }
    let mut signals = ShellSignals::ignore()?;
    let work = || {
        let mut input_needs_ack = false;
        let mut read = |wait, maximum| {
            let packet = (input.read)(wait, maximum)?;
            input_needs_ack |= matches!(&packet, crate::input::RawRead::Bytes(bytes)
                if !bytes.is_empty() && bytes.as_slice() != b"\x04");
            Ok(packet)
        };
        let result = run(crate::fileio::PipeInput {
            read: &mut read,
            unread: input.unread,
        });
        if silence != rv_engine::ExSilence::Inherit {
            return Ok(FilterResponse {
                result,
                next_key: None,
            });
        }
        let editor_report = matches!(&result, Err(error) if error.0.lines().count() > 1);
        let message = match &result {
            Ok(result) => rv_engine::shell_status_message(result.status, shell),
            Err(_) if editor_report => None,
            Err(error) => Some(error.0.clone()),
        };
        let needs_ack = !editor_report
            && (message.is_some() || mode == rv_engine::ShellIoMode::Write || input_needs_ack);
        if let Some(message) = message {
            writeln!(io::stdout(), "{message}")?;
        }
        let next_key = if needs_ack {
            (input.acknowledge)()?
        } else {
            None
        };
        Ok(FilterResponse { result, next_key })
    };
    let result =
        if mode == rv_engine::ShellIoMode::Replace && silence != rv_engine::ExSilence::Inherit {
            terminal.with_cooked_input(work)
        } else {
            terminal.with_cooked_mode(work)
        };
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

#[cfg(test)]
mod preparation_tests {
    use super::*;
    use rv_engine::{Editor, Effect, Event, OptionValue};
    fn request(e: &mut Editor, command: &str) -> (rv_engine::RequestId, Box<Effect>) {
        e.set_option("ro", OptionValue::Bool(true)).unwrap();
        let effects = e.execute_filter_os(command.as_ref(), 0..1).unwrap();
        let [Effect::PrepareFilter { request, filter }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        (*request, filter.clone())
    }
    #[test]
    fn duplicate_preparation_executes_no_child_and_yields_one_owned_command() {
        let temp = tempfile::tempdir().unwrap();
        let marker = temp.path().join("executed");
        let mut e = Editor::with_text("abcdef\nnext".into());
        let (id, effect) = request(&mut e, &format!("touch {}; cat", marker.display()));
        let prepared = PreparedFilters::default();
        prepared.prepare(id, &effect).unwrap();
        prepared.prepare(id, &effect).unwrap();
        assert!(!marker.exists());
        let ready = prepared.take(id).unwrap();
        assert!(prepared.take(id).is_none());
        let result = ready.run().unwrap();
        assert!(marker.exists());
        assert!(result.status.success());
        assert_eq!(result.output.unwrap().to_bytes(), b"abcdef");
    }
    #[test]
    fn stale_preparation_is_removed_from_the_host_pool_without_execution() {
        let temp = tempfile::tempdir().unwrap();
        let marker = temp.path().join("executed");
        let mut e = Editor::with_text("abcdef\nnext".into());
        let (id, effect) = request(&mut e, &format!("touch {}; cat", marker.display()));
        let prepared = PreparedFilters::default();
        prepared.prepare(id, &effect).unwrap();
        e.handle(Event::FilterPrepared {
            request: id,
            result: Err(IoError("cancelled".into()).into()),
        });
        prepared.retain_pending(&e);
        assert!(prepared.take(id).is_none());
        assert!(!marker.exists());
    }
}

#[cfg(test)]
mod owned_preparation_worker_tests {
    use super::*;
    use rv_engine::{Editor, Effect, OptionValue};
    #[test]
    fn an_unavailable_input_converter_reports_both_errors_without_starting_a_child() {
        for mode in [
            rv_engine::ShellIoMode::Write,
            rv_engine::ShellIoMode::Replace,
        ] {
            for text in ["", "A"] {
                let directory = tempfile::tempdir().unwrap();
                let child = directory.path().join("child");
                let mut editor = Editor::with_text(text.into());
                let effects = editor
                    .execute_shell_io_os_configured(
                        format!("touch {}; cat", child.display()).as_ref(),
                        0..1,
                        mode,
                        None,
                        rv_engine::FileIoOptions {
                            encoding: Some(rv_core::Encoding::Named("not-a-codec".into())),
                            ..Default::default()
                        },
                    )
                    .unwrap();
                let [Effect::PrepareFilter { request, filter }] = effects.as_slice() else {
                    panic!("{effects:?}")
                };
                let error = prepare_filter_controlled(*request, filter, || false)
                    .err()
                    .expect("unavailable converter");
                assert!(!error.interrupted);
                assert!(error.error.input_attempted);
                assert!(
                    error.error.error.0.contains("E213: Cannot convert"),
                    "{error:?}"
                );
                assert!(
                    error.error.error.0.contains("\nE482: Can't create file "),
                    "{error:?}"
                );
                assert_eq!(error.error.error.0.lines().count(), 2);
                assert!(!child.exists());
                editor.handle(rv_engine::Event::FilterPrepared {
                    request: *request,
                    result: Err(error.error),
                });
                assert!(
                    editor
                        .history_output()
                        .unwrap()
                        .prompt()
                        .contains("Press ENTER")
                );
                assert_eq!(editor.buffer().undo_sequence(), 0);
            }
        }
    }
    #[test]
    fn a_preparation_worker_transfers_one_command_without_executing_the_child() {
        let directory = tempfile::tempdir().unwrap();
        let child = directory.path().join("child");
        let mut editor = Editor::with_text("abcdef\nnext".into());
        editor.set_option("ro", OptionValue::Bool(true)).unwrap();
        let effects = editor
            .execute_filter_os(format!("touch {}; cat", child.display()).as_ref(), 0..1)
            .unwrap();
        let [Effect::PrepareFilter { request, filter }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        let request = *request;
        let filter = filter.clone();
        let (sender, receiver) = std::sync::mpsc::sync_channel(1);
        let worker = std::thread::spawn(move || {
            let result = prepare_filter_controlled(request, &filter, || false);
            assert!(sender.send(result).is_ok());
        });
        let ready = receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
            .unwrap();
        worker.join().unwrap();
        assert!(!child.exists());
        let pool = PreparedFilters::default();
        pool.insert(request, ready);
        let ready = pool.take(request).unwrap();
        assert!(pool.take(request).is_none());
        let result = ready.run().unwrap();
        assert!(child.exists());
        assert_eq!(result.output.unwrap().to_bytes(), b"abcdef");
    }
}
