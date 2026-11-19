use rust_vim::fileio::{ExpansionShell, ShellIoConfig, run_shell_io_command_configured};
use rv_engine::{ShellIoMode, ShellIoOptions};
use std::{ffi::OsStr, path::Path};
fn run(script: &str, body: Option<&[u8]>, mode: ShellIoMode) -> rust_vim::fileio::FilterOutput {
    run_shell_io_command_configured(
        ExpansionShell::from(Path::new("/bin/sh")),
        OsStr::new(""),
        OsStr::new(script),
        body,
        Path::new("/tmp"),
        ShellIoConfig {
            mode,
            options: &ShellIoOptions {
                temporary: false,
                ..Default::default()
            },
        },
    )
    .unwrap()
}
#[test]
fn pipe_children_have_two_pipes_and_stderr_is_not_merged() {
    let result = run(
        "test -p /dev/stdin && test -p /dev/stdout && printf OUT; printf ERR >&2",
        Some(b""),
        ShellIoMode::Replace,
    );
    assert!(result.status.success());
    assert_eq!(result.output, b"OUT");
}
#[test]
fn concurrent_pipe_input_and_output_do_not_deadlock() {
    let input = vec![b'x'; 1024 * 1024];
    let result = run("cat", Some(&input), ShellIoMode::Replace);
    assert!(result.status.success());
    assert_eq!(result.output, input);
}
#[test]
fn early_pipe_close_keeps_partial_output_and_exit_status() {
    let input = vec![b'x'; 1024 * 1024];
    let result = run("head -c 1; exit 7", Some(&input), ShellIoMode::Replace);
    assert_eq!(result.status.code(), Some(7));
    assert_eq!(result.output, b"x");
}
#[test]
fn a_pipe_read_preserves_bom_and_raw_bytes_but_removes_final_cr() {
    let buffer = rv_core::Buffer::new("base".into());
    let snapshot = buffer.snapshot();
    let result = rust_vim::shell::run_shell_io_snapshot_configured(
        ExpansionShell::from(Path::new("/bin/sh")),
        OsStr::new(""),
        OsStr::new("printf '\\357\\273\\277A\\377\\r\\n'"),
        rust_vim::shell::FilterInput {
            snapshot: &snapshot,
            lines: 0..1,
            options: Default::default(),
        },
        Path::new("/tmp"),
        ShellIoConfig {
            mode: ShellIoMode::Read,
            options: &ShellIoOptions {
                temporary: false,
                ..Default::default()
            },
        },
    )
    .unwrap();
    assert_eq!(result.output.unwrap().to_bytes(), b"\xef\xbb\xbfA\xff");
}
#[test]
fn a_transient_interrupted_terminal_read_keeps_the_child_running() {
    let mut interrupted = false;
    let mut read = |_, _| {
        if !interrupted {
            interrupted = true;
            Err(std::io::Error::from(std::io::ErrorKind::Interrupted))
        } else {
            Ok(rust_vim::input::RawRead::Timeout)
        }
    };
    let mut unread = |_: &[u8]| {};
    let options = ShellIoOptions {
        temporary: false,
        ..Default::default()
    };
    let result = rust_vim::fileio::run_shell_io_command_controlled(
        ExpansionShell::from(Path::new("/bin/sh")),
        OsStr::new(""),
        OsStr::new("sleep .15; printf OUT"),
        None,
        Path::new("/tmp"),
        ShellIoConfig {
            mode: ShellIoMode::Read,
            options: &options,
        },
        Some(rust_vim::fileio::PipeInput {
            read: &mut read,
            unread: &mut unread,
        }),
    )
    .unwrap();
    assert!(interrupted);
    assert!(result.status.success());
    assert_eq!(result.output, b"OUT");
}
#[test]
fn a_one_byte_reader_returns_unconsumed_typeahead() {
    let mut sent = false;
    let mut read = |_, _| {
        if sent {
            Ok(rust_vim::input::RawRead::Timeout)
        } else {
            sent = true;
            Ok(rust_vim::input::RawRead::Bytes(b"ABC".to_vec()))
        }
    };
    let mut returned = Vec::new();
    let mut unread = |bytes: &[u8]| returned.extend_from_slice(bytes);
    let options = ShellIoOptions {
        temporary: false,
        ..Default::default()
    };
    // Read exactly one byte from the pipe without prefetching into Python's buffer.
    let result = rust_vim::fileio::run_shell_io_command_controlled(ExpansionShell::from(Path::new("/bin/sh")), OsStr::new(""), OsStr::new("python3 -c 'import os,sys,time; data=os.read(0, 1);time.sleep(.003);sys.stdout.buffer.write(data)'"), None, Path::new("/tmp"), ShellIoConfig { mode: ShellIoMode::Read, options: &options }, Some(rust_vim::fileio::PipeInput { read: &mut read, unread: &mut unread })).unwrap();
    assert_eq!(result.output, b"A");
    assert_eq!(returned, b"BC");
}

#[test]
fn a_delayed_child_returns_input_still_queued_in_the_kernel() {
    let mut sent = false;
    let mut read = |_, _| {
        if sent {
            Ok(rust_vim::input::RawRead::Timeout)
        } else {
            sent = true;
            Ok(rust_vim::input::RawRead::Bytes(b"ABC".to_vec()))
        }
    };
    let mut returned = Vec::new();
    let mut unread = |bytes: &[u8]| returned.extend_from_slice(bytes);
    let options = ShellIoOptions {
        temporary: false,
        ..Default::default()
    };
    let result = rust_vim::fileio::run_shell_io_command_controlled(ExpansionShell::from(Path::new("/bin/sh")), OsStr::new(""), OsStr::new("python3 -c 'import os,sys,time; data=os.read(0, 1);time.sleep(.08);sys.stdout.buffer.write(data)'"), None, Path::new("/tmp"), ShellIoConfig { mode: ShellIoMode::Read, options: &options }, Some(rust_vim::fileio::PipeInput { read: &mut read, unread: &mut unread })).unwrap();
    assert_eq!(result.output, b"A");
    assert_eq!(returned, b"BC");
}

#[test]
fn shell_exec_failure_is_an_empty_child_result_with_status_122() {
    for shell in ["/nonexistent/rust-vim-shell", "/dev/null"] {
        for mode in [ShellIoMode::Read, ShellIoMode::Write, ShellIoMode::Replace] {
            let options = ShellIoOptions {
                temporary: false,
                ..Default::default()
            };
            let result = run_shell_io_command_configured(
                ExpansionShell::from(Path::new(shell)),
                OsStr::new(""),
                OsStr::new("cat"),
                (mode != ShellIoMode::Read).then_some(b"original\n".as_slice()),
                Path::new("/tmp"),
                ShellIoConfig {
                    mode,
                    options: &options,
                },
            )
            .unwrap();
            assert_eq!(result.status.code(), Some(122));
            assert!(result.output.is_empty());
        }
    }
}

#[test]
fn a_pipe_read_without_terminal_input_delivers_eof_before_output() {
    let result = run(
        "test -p /dev/stdin && timeout 2s sh -c 'cat >/dev/null && printf done'",
        None,
        ShellIoMode::Read,
    );
    assert!(result.status.success(), "child status: {}", result.status);
    assert_eq!(result.output, b"done");
}

#[test]
fn a_child_that_closes_stdout_can_still_read_stdin_to_eof() {
    let result = run("exec 1>&-; cat >/dev/null", None, ShellIoMode::Read);
    assert!(result.status.success());
    assert!(result.output.is_empty());
}
