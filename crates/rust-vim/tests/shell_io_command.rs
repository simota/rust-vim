use rust_vim::fileio::{ExpansionShell, prepare_shell_io_command, run_shell_io_command};
use rv_engine::ShellIoMode;
use std::{ffi::OsStr, path::Path};
fn settings() -> ExpansionShell<'static> {
    ExpansionShell {
        program: Path::new("/bin/sh"),
        command_flag: OsStr::new("-c"),
        xquote: OsStr::new(""),
        xescape: OsStr::new(""),
    }
}
#[test]
fn read_and_write_redirect_only_the_requested_streams() {
    for (mode, expected) in [
        (ShellIoMode::Read, "(cat)>/tmp/output 2>&1"),
        (ShellIoMode::Write, "(cat) < /tmp/input"),
        (ShellIoMode::Replace, "(cat) < /tmp/input>/tmp/output 2>&1"),
    ] {
        let command = prepare_shell_io_command(
            settings(),
            OsStr::new(""),
            OsStr::new("cat"),
            Path::new("/tmp/input"),
            Path::new("/tmp/output"),
            Path::new("/tmp"),
            mode,
        )
        .unwrap();
        assert_eq!(command.get_args().last(), Some(OsStr::new(expected)));
    }
}
#[test]
fn read_merges_output_and_write_sends_input_without_creating_output_file() {
    let result = run_shell_io_command(
        settings(),
        OsStr::new(""),
        OsStr::new("printf out; printf err >&2; exit 7"),
        None,
        Path::new("/tmp"),
        ShellIoMode::Read,
    )
    .unwrap();
    assert_eq!(result.status.code(), Some(7));
    assert_eq!(result.output, b"outerr");
    let directory = tempfile::tempdir().unwrap();
    let result = run_shell_io_command(
        settings(),
        OsStr::new(""),
        OsStr::new("cat > received"),
        Some(b"range\xff\n"),
        directory.path(),
        ShellIoMode::Write,
    )
    .unwrap();
    assert!(result.status.success());
    assert_eq!(result.output, b"");
    assert_eq!(
        std::fs::read(directory.path().join("received")).unwrap(),
        b"range\xff\n"
    );
}
