use super::{ExpansionShell, prepare_shell_command};
use rv_core::IoError;
use std::{
    ffi::{OsStr, OsString},
    io::Write,
    path::Path,
    process::{Command, ExitStatus},
};

#[derive(Debug)]
pub struct FilterOutput {
    pub status: ExitStatus,
    pub output: Vec<u8>,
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
    command.push(script);
    command.push(if fish { "; end" } else { ")" });
    if mode != rv_engine::ShellIoMode::Read {
        command.push(" < ");
        command.push(input);
    }
    if mode != rv_engine::ShellIoMode::Write {
        command.push(redirection(&config.options.redirect, output));
    }
    prepare_shell_command(settings, shellquote, &command, cwd)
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
            settings,
            shellquote,
            script,
            input,
            cwd,
            config.mode != rv_engine::ShellIoMode::Write,
            terminal,
        );
    }
    let mode = config.mode;
    let execute = || -> std::io::Result<FilterOutput> {
        // Native inserts these names without quoting. Keep the directory fixed
        // rather than inheriting a TMPDIR that can contain shell syntax.
        let directory = tempfile::Builder::new()
            .prefix("rust-vim-filter-")
            .tempdir_in("/tmp")?;
        let input_path = directory.path().join("input");
        let output_path = directory.path().join("output");
        if let Some(input) = input {
            let mut file = std::fs::File::create(&input_path)?;
            file.write_all(input)?;
        }
        let mut command = prepare_shell_io_command_configured(
            settings,
            shellquote,
            script,
            &input_path,
            &output_path,
            cwd,
            config,
        )
        .map_err(|error| std::io::Error::other(error.0))?;
        crate::shell::reset_child_signals(&mut command);
        let status = command.status()?;
        let output = if mode == rv_engine::ShellIoMode::Write {
            Vec::new()
        } else {
            std::fs::read(&output_path)?
        };
        Ok(FilterOutput { status, output })
    };
    execute().map_err(|error| IoError(error.to_string()))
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
