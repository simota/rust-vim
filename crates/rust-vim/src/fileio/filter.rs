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
    let shell = prepare_shell_command(settings, OsStr::new(""), OsStr::new(""), cwd)?;
    let fish = Path::new(shell.get_program()).file_name() == Some(OsStr::new("fish"));
    let mut command = OsString::from(if fish { "begin; " } else { "(" });
    command.push(script);
    command.push(if fish { "; end" } else { ")" });
    command.push(" < ");
    command.push(input);
    command.push(">");
    command.push(output);
    command.push(" 2>&1");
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
    let execute = || -> std::io::Result<FilterOutput> {
        // Native inserts these names without quoting. Keep the directory fixed
        // rather than inheriting a TMPDIR that can contain shell syntax.
        let directory = tempfile::Builder::new()
            .prefix("rust-vim-filter-")
            .tempdir_in("/tmp")?;
        let input_path = directory.path().join("input");
        let output_path = directory.path().join("output");
        let mut file = std::fs::File::create(&input_path)?;
        file.write_all(input)?;
        drop(file);
        let mut command =
            prepare_filter_command(settings, shellquote, script, &input_path, &output_path, cwd)
                .map_err(|error| std::io::Error::other(error.0))?;
        crate::shell::reset_child_signals(&mut command);
        let status = command.status()?;
        let output = std::fs::read(&output_path)?;
        Ok(FilterOutput { status, output })
    };
    execute().map_err(|error| IoError(error.to_string()))
}
