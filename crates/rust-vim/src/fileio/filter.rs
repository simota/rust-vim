use super::{ExpansionShell, prepare_shell_command};
use rv_core::IoError;
use std::{
    ffi::{OsStr, OsString},
    io::Write,
    os::unix::process::ExitStatusExt,
    path::Path,
    process::{Command, ExitStatus},
};

#[derive(Debug)]
pub struct FilterOutput {
    pub status: ExitStatus,
    pub output: Vec<u8>,
}

impl FilterOutput {
    pub(super) fn empty_shell() -> Self {
        // No child was started. The engine uses the empty shell setting to
        // report E91 separately from the filter's output and exit status.
        Self {
            status: ExitStatus::from_raw(1 << 8),
            output: Vec::new(),
        }
    }

    pub(crate) fn shell_exec_failure(error: &std::io::Error) -> Option<Self> {
        matches!(
            error.raw_os_error(),
            Some(
                libc::ENOENT
                    | libc::EACCES
                    | libc::ENOEXEC
                    | libc::ENOTDIR
                    | libc::EISDIR
                    | libc::ELOOP
                    | libc::ETXTBSY
                    | libc::E2BIG
                    | libc::ENAMETOOLONG
            )
        )
        .then(|| Self {
            status: ExitStatus::from_raw(122 << 8),
            output: Vec::new(),
        })
    }
}

#[derive(Clone, Copy)]
pub struct ShellIoConfig<'a> {
    pub mode: rv_engine::ShellIoMode,
    pub options: &'a rv_engine::ShellIoOptions,
}
/// Build Vim's Unix filter redirections before applying shq/sxq/sxe.
/// Paths must be absolute and shell-safe, as are the runner's private names.
pub fn prepare_filter_command(
    settings: ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: &Path,
    output: &Path,
    cwd: &Path,
) -> Result<Command, IoError> {
    prepare_shell_io_command(
        settings,
        shellquote,
        script,
        input,
        output,
        cwd,
        rv_engine::ShellIoMode::Replace,
    )
}
pub fn prepare_shell_io_command(
    settings: ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: &Path,
    output: &Path,
    cwd: &Path,
    mode: rv_engine::ShellIoMode,
) -> Result<Command, IoError> {
    prepare_shell_io_command_configured(
        settings,
        shellquote,
        script,
        input,
        output,
        cwd,
        ShellIoConfig {
            mode,
            options: &rv_engine::ShellIoOptions::default(),
        },
    )
}
pub fn prepare_shell_io_command_configured(
    settings: ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: &Path,
    output: &Path,
    cwd: &Path,
    config: ShellIoConfig<'_>,
) -> Result<Command, IoError> {
    if !config.options.temporary {
        return prepare_shell_command(settings, shellquote, script, cwd);
    }
    let mode = config.mode;
    use std::os::unix::ffi::OsStrExt;
    let first = settings
        .program
        .as_os_str()
        .as_bytes()
        .split(|b| matches!(b, b' ' | b'\t'))
        .next()
        .expect("first shell word");
    let fish = first.rsplit(|b| *b == b'/').next() == Some(b"fish".as_slice());
    let mut command = OsString::from(if fish { "begin; " } else { "(" });
    command.push(shellquote);
    command.push(script);
    command.push(shellquote);
    command.push(if fish { "; end" } else { ")" });
    if mode != rv_engine::ShellIoMode::Read {
        command.push(" < ");
        command.push(input);
    }
    if mode != rv_engine::ShellIoMode::Write {
        command.push(redirection(&config.options.redirect, output));
    }
    prepare_shell_command(settings, OsStr::new(""), &command, cwd)
}

/// The caller owns terminal mode, signals and the eventual buffer transaction.
pub fn run_filter_command(
    settings: ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: &[u8],
    cwd: &Path,
) -> Result<FilterOutput, IoError> {
    run_shell_io_command(
        settings,
        shellquote,
        script,
        Some(input),
        cwd,
        rv_engine::ShellIoMode::Replace,
    )
}
pub fn run_shell_io_command(
    settings: ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: Option<&[u8]>,
    cwd: &Path,
    mode: rv_engine::ShellIoMode,
) -> Result<FilterOutput, IoError> {
    run_shell_io_command_configured(
        settings,
        shellquote,
        script,
        input,
        cwd,
        ShellIoConfig {
            mode,
            options: &rv_engine::ShellIoOptions::default(),
        },
    )
}
pub fn run_shell_io_command_configured(
    settings: ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: Option<&[u8]>,
    cwd: &Path,
    config: ShellIoConfig<'_>,
) -> Result<FilterOutput, IoError> {
    run_shell_io_command_controlled(settings, shellquote, script, input, cwd, config, None)
}
pub fn run_shell_io_command_controlled(
    settings: ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: Option<&[u8]>,
    cwd: &Path,
    config: ShellIoConfig<'_>,
    terminal: Option<super::PipeInput<'_>>,
) -> Result<FilterOutput, IoError> {
    if !config.options.temporary {
        return super::pipe::run_pipe_command(
            settings, shellquote, script, input, cwd, config, terminal,
        );
    }
    prepare_shell_io_files(settings, shellquote, script, input, cwd, config)?.run()
}

#[derive(Debug)]
pub struct PreparedShellIo {
    _directory: tempfile::TempDir,
    command: Option<Command>,
    output_path: std::path::PathBuf,
    mode: rv_engine::ShellIoMode,
    quiet: bool,
}
impl PreparedShellIo {
    pub fn run(mut self) -> Result<FilterOutput, IoError> {
        let Some(command) = self.command.as_mut() else {
            if self.mode == rv_engine::ShellIoMode::Write {
                return Ok(FilterOutput::empty_shell());
            }
            return Err(IoError(format!(
                "{}\nE485: Can't read file {}",
                rv_engine::EMPTY_SHELL_DIAGNOSTIC,
                self.output_path.display(),
            )));
        };
        let status = match command.status() {
            Ok(status) => status,
            Err(error) => {
                if self.quiet
                    && self.mode == rv_engine::ShellIoMode::Write
                    && let Some(output) = FilterOutput::shell_exec_failure(&error)
                {
                    return Ok(output);
                }
                return Err(self.read_error(error));
            }
        };
        let output = if self.mode == rv_engine::ShellIoMode::Write {
            Vec::new()
        } else {
            std::fs::read(&self.output_path).map_err(|error| self.read_error(error))?
        };
        Ok(FilterOutput { status, output })
    }

    fn read_error(&self, error: std::io::Error) -> IoError {
        if self.quiet && self.mode != rv_engine::ShellIoMode::Write {
            IoError(format!(
                "E485: Can't read file {}",
                self.output_path.display()
            ))
        } else {
            IoError(error.to_string())
        }
    }
}
pub fn prepare_shell_io_files(
    settings: ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: Option<&[u8]>,
    cwd: &Path,
    config: ShellIoConfig<'_>,
) -> Result<PreparedShellIo, IoError> {
    if !config.options.temporary {
        return Err(IoError("pipeは一時fileの準備を必要としません".into()));
    }
    // Native inserts these names without quoting. Keep the directory fixed
    // rather than inheriting a TMPDIR that can contain shell syntax.
    let directory = filter_temp_directory()?;
    prepare_shell_io_files_in(directory, settings, shellquote, script, input, cwd, config)
}
pub fn filter_temp_directory() -> Result<tempfile::TempDir, IoError> {
    tempfile::Builder::new()
        .prefix("rust-vim-filter-")
        .tempdir_in("/tmp")
        .map_err(|_| IoError("E483: Can't get temp file name".into()))
}
pub fn prepare_shell_io_files_in(
    directory: tempfile::TempDir,
    settings: ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: Option<&[u8]>,
    cwd: &Path,
    config: ShellIoConfig<'_>,
) -> Result<PreparedShellIo, IoError> {
    prepare_shell_io_files_with(
        directory,
        settings,
        shellquote,
        script,
        input.map(|input| move |file: &mut std::fs::File| file.write_all(input).map(|()| false)),
        cwd,
        config,
    )
    .map_err(|error| error.error)
}
pub(crate) fn prepare_shell_io_plan_in(
    directory: tempfile::TempDir,
    settings: ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: Option<&super::ShellInput>,
    cwd: &Path,
    config: ShellIoConfig<'_>,
) -> Result<PreparedShellIo, IoError> {
    let mut check = || false;
    prepare_shell_io_controlled_in(
        directory,
        settings,
        shellquote,
        script,
        input.map(|plan| ControlledInput {
            plan,
            check: &mut check,
        }),
        cwd,
        config,
    )
    .map_err(|error| {
        debug_assert!(!error.interrupted);
        error.error
    })
}
pub(crate) struct ControlledInput<'a> {
    pub plan: &'a super::ShellInput,
    pub check: &'a mut dyn FnMut() -> bool,
}
#[derive(Debug)]
pub(crate) struct InputPreparationError {
    pub error: IoError,
    pub interrupted: bool,
}
impl From<IoError> for InputPreparationError {
    fn from(error: IoError) -> Self {
        Self {
            error,
            interrupted: false,
        }
    }
}
pub(crate) fn prepare_shell_io_controlled_in(
    directory: tempfile::TempDir,
    settings: ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: Option<ControlledInput<'_>>,
    cwd: &Path,
    config: ShellIoConfig<'_>,
) -> Result<PreparedShellIo, InputPreparationError> {
    prepare_shell_io_files_with(
        directory,
        settings,
        shellquote,
        script,
        input.map(|input| move |file: &mut std::fs::File| input.plan.write_to(file, input.check)),
        cwd,
        config,
    )
}
pub(crate) fn interrupted_input_diagnostic(path: &Path) -> IoError {
    input_diagnostic(path, "Interrupted", true)
}
pub(crate) fn input_conversion_diagnostic(path: &Path, encoding: &rv_core::Encoding) -> IoError {
    if let rv_core::Encoding::Named(name) = encoding
        && !super::named::can_encode(name)
    {
        IoError(format!(
            "\"{}\" E213: Cannot convert (add ! to write without conversion)\nE482: Can't create file {}",
            path.display(),
            path.display()
        ))
    } else {
        input_diagnostic(
            path,
            "E513: write error, conversion failed (make 'fenc' empty to override)",
            false,
        )
    }
}
fn input_diagnostic(path: &Path, diagnostic: &str, interrupted: bool) -> IoError {
    let footer = if interrupted {
        "\n\n".to_owned()
    } else {
        format!("\nE482: Can't create file {}", path.display())
    };
    IoError(format!(
        "\"{}\" {diagnostic}\nWARNING: Original file may be lost or damaged\ndon't quit the editor until the file is successfully written!{footer}",
        path.display()
    ))
}
fn prepare_shell_io_files_with(
    directory: tempfile::TempDir,
    settings: ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: Option<impl FnOnce(&mut std::fs::File) -> std::io::Result<bool>>,
    cwd: &Path,
    config: ShellIoConfig<'_>,
) -> Result<PreparedShellIo, InputPreparationError> {
    let input_path = directory.path().join("input");
    let output_path = directory.path().join("output");
    if let Some(input) = input {
        let mut file = std::fs::File::create(&input_path).map_err(|_| {
            IoError(format!(
                "\"{}\" E212: Can't open file for writing\nE482: Can't create file {}",
                input_path.display(),
                input_path.display()
            ))
        })?;
        use std::os::fd::IntoRawFd;
        let outcome = input(&mut file);
        let write_failed = outcome.is_err();
        let interrupted = outcome.unwrap_or(false);
        let sync_failed = file.sync_all().is_err();
        let fd = file.into_raw_fd();
        // SAFETY: into_raw_fd transfers ownership; close is called exactly once.
        let close_failed = unsafe { libc::close(fd) } != 0;
        let diagnostic = if close_failed {
            Some("E512: Close failed")
        } else if sync_failed {
            Some("E667: Fsync failed")
        } else if write_failed {
            Some("E514: write error (file system full?)")
        } else if interrupted {
            Some("Interrupted")
        } else {
            None
        };
        if let Some(diagnostic) = diagnostic {
            return Err(InputPreparationError {
                error: input_diagnostic(&input_path, diagnostic, interrupted),
                interrupted,
            });
        }
    }
    let command = if settings.program.as_os_str().is_empty() {
        None
    } else {
        let mut command = prepare_shell_io_command_configured(
            settings,
            shellquote,
            script,
            &input_path,
            &output_path,
            cwd,
            config,
        )?;
        crate::shell::reset_child_signals(&mut command);
        Some(command)
    };
    let quiet = config.options.silence != rv_engine::ExSilence::Inherit;
    Ok(PreparedShellIo {
        _directory: directory,
        command,
        output_path,
        mode: config.mode,
        quiet,
    })
}

fn redirection(option: &OsStr, path: &Path) -> OsString {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let input = option.as_bytes();
    let mut at = 0;
    let mut formatted = false;
    while at + 1 < input.len() {
        if input[at] == b'%' {
            if input[at + 1] == b's' {
                formatted = true;
                break;
            }
            if input[at + 1] == b'%' {
                at += 1;
            }
        }
        at += 1;
    }
    if !formatted {
        let mut result = OsString::from(" ");
        result.push(option);
        result.push(" ");
        result.push(path);
        return result;
    }
    let mut result = Vec::new();
    at = 0;
    while at < input.len() {
        if input[at] == b'%' && at + 1 < input.len() {
            match input[at + 1] {
                b's' => {
                    result.extend_from_slice(path.as_os_str().as_bytes());
                    at += 2;
                    continue;
                }
                b'%' => {
                    result.push(b'%');
                    at += 2;
                    continue;
                }
                _ => {}
            }
        }
        result.push(input[at]);
        at += 1;
    }
    OsString::from_vec(result)
}

#[cfg(test)]
mod preparation_tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    fn prepare(input: &[u8]) -> PreparedShellIo {
        prepare_shell_io_files(
            ExpansionShell {
                program: Path::new("/bin/sh"),
                command_flag: OsStr::new("-c"),
                xquote: OsStr::new(""),
                xescape: OsStr::new(""),
            },
            OsStr::new(""),
            OsStr::new("cat"),
            Some(input),
            Path::new("/tmp"),
            ShellIoConfig {
                mode: rv_engine::ShellIoMode::Replace,
                options: &rv_engine::ShellIoOptions::default(),
            },
        )
        .unwrap()
    }
    #[test]
    fn prepared_input_is_reused_without_being_opened_for_writing_again() {
        let prepared = prepare(b"original bytes\n");
        let directory = prepared._directory.path().to_owned();
        let input = directory.join("input");
        std::fs::write(&input, b"prepared on disk\n").unwrap();
        std::fs::set_permissions(&input, std::fs::Permissions::from_mode(0o400)).unwrap();
        let output = prepared.run().unwrap();
        assert!(output.status.success());
        assert_eq!(output.output, b"prepared on disk\n");
        assert!(!directory.exists());
    }
    #[test]
    fn dropping_a_prepared_command_removes_its_input_without_running_it() {
        let prepared = prepare(b"unused bytes\n");
        let directory = prepared._directory.path().to_owned();
        assert!(directory.join("input").exists());
        assert!(!directory.join("output").exists());
        drop(prepared);
        assert!(!directory.exists());
    }
}

#[cfg(test)]
mod controlled_preparation_tests {
    use super::*;
    #[test]
    fn an_input_interrupt_closes_and_discards_the_directory_before_any_child() {
        let location = tempfile::tempdir().unwrap();
        let child = location.path().join("child");
        let directory = filter_temp_directory().unwrap();
        let path = directory.path().to_owned();
        let input = super::super::encode_shell_input(
            "A".repeat(8191).into(),
            super::super::FileOptions::default(),
            false,
        )
        .unwrap();
        let settings = ExpansionShell {
            program: Path::new("/bin/sh"),
            command_flag: OsStr::new("-c"),
            xquote: OsStr::new(""),
            xescape: OsStr::new(""),
        };
        let mut calls = 0;
        let mut check = || {
            calls += 1;
            true
        };
        let options = rv_engine::ShellIoOptions::default();
        let error = prepare_shell_io_controlled_in(
            directory,
            settings,
            OsStr::new(""),
            OsStr::new(&format!("touch {}; cat", child.display())),
            Some(ControlledInput {
                plan: &input,
                check: &mut check,
            }),
            location.path(),
            ShellIoConfig {
                mode: rv_engine::ShellIoMode::Replace,
                options: &options,
            },
        )
        .unwrap_err();
        assert!(error.interrupted);
        assert_eq!(calls, 1);
        assert!(
            error
                .error
                .0
                .starts_with(&format!("\"{}/input\" Interrupted\n", path.display()))
        );
        assert!(error.error.0.ends_with("successfully written!\n\n"));
        assert!(!error.error.0.contains("E482"));
        assert!(!child.exists());
        assert!(!path.exists());
    }
}
