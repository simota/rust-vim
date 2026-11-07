use rust_vim::fileio::{ExpansionShell, prepare_filter_command, run_filter_command};
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};
fn settings() -> ExpansionShell<'static> {
    ExpansionShell {
        program: Path::new("/bin/sh"),
        command_flag: OsStr::new("-c"),
        xquote: OsStr::new(""),
        xescape: OsStr::new(""),
    }
}
#[test]
fn filter_redirections_wrap_the_whole_command_before_shell_quotes() {
    let command = prepare_filter_command(
        settings(),
        OsStr::new(""),
        OsStr::new("cat | tr a-z A-Z; printf tail"),
        Path::new("/tmp/input"),
        Path::new("/tmp/output"),
        Path::new("/tmp"),
    )
    .unwrap();
    assert_eq!(
        command
            .get_args()
            .map(|arg| arg.as_bytes())
            .collect::<Vec<_>>(),
        [
            b"-c".as_slice(),
            b"(cat | tr a-z A-Z; printf tail) < /tmp/input>/tmp/output 2>&1"
        ]
    );
    let command = prepare_filter_command(
        settings(),
        OsStr::new("'"),
        OsStr::new("cat"),
        Path::new("/tmp/input"),
        Path::new("/tmp/output"),
        Path::new("/tmp"),
    )
    .unwrap();
    assert_eq!(
        command.get_args().last(),
        Some(OsStr::new("'(cat) < /tmp/input>/tmp/output 2>&1'"))
    );
}
#[test]
fn fish_filter_uses_native_begin_end_grouping() {
    let mut shell = settings();
    shell.program = Path::new("/path/fish");
    let command = prepare_filter_command(
        shell,
        OsStr::new(""),
        OsStr::new("cat"),
        Path::new("/tmp/input"),
        Path::new("/tmp/output"),
        Path::new("/tmp"),
    )
    .unwrap();
    assert_eq!(
        command.get_args().last(),
        Some(OsStr::new("begin; cat; end < /tmp/input>/tmp/output 2>&1"))
    );
}
#[test]
fn filter_runner_preserves_input_and_merged_output_bytes() {
    let input = b"one\0two\xff\n";
    let result = run_filter_command(
        settings(),
        OsStr::new(""),
        OsStr::new("cat; printf err >&2"),
        input,
        Path::new("/tmp"),
    )
    .unwrap();
    assert!(result.status.success());
    assert_eq!(result.output, [input.as_slice(), b"err"].concat());
}
#[test]
fn filter_runner_returns_partial_output_on_failure_and_honours_cwd() {
    let root = tempfile::tempdir().unwrap();
    let result = run_filter_command(
        settings(),
        OsStr::new(""),
        OsStr::new("cat > received; printf out; printf err >&2; exit 7"),
        b"payload",
        root.path(),
    )
    .unwrap();
    assert_eq!(result.status.code(), Some(7));
    assert_eq!(result.output, b"outerr");
    assert_eq!(
        std::fs::read(root.path().join("received")).unwrap(),
        b"payload"
    );
}
#[test]
fn filter_input_and_output_are_regular_files() {
    let result=run_filter_command(settings(),OsStr::new(""),OsStr::new("test -f /dev/stdin && test -f /dev/stdout && test -f /dev/stderr && test ! -t 0 && test ! -t 1 && test ! -t 2"),b"input",Path::new("/tmp")).unwrap();
    assert!(result.status.success());
    assert!(result.output.is_empty());
}
#[test]
fn filter_spawn_failure_is_an_error() {
    let mut shell = settings();
    shell.program = Path::new("/nonexistent/rust-vim-filter");
    assert!(
        run_filter_command(
            shell,
            OsStr::new(""),
            OsStr::new("cat"),
            b"input",
            Path::new("/tmp")
        )
        .is_err()
    );
}

#[test]
fn filter_that_never_creates_output_is_a_read_error() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let wrapper = root.path().join("shell");
    std::fs::write(&wrapper, b"#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut shell = settings();
    shell.program = &wrapper;
    assert!(
        run_filter_command(
            shell,
            OsStr::new(""),
            OsStr::new("cat"),
            b"input",
            root.path()
        )
        .is_err()
    );
}
#[test]
fn filter_temporary_files_are_removed_after_reading_output() {
    let result = run_filter_command(
        settings(),
        OsStr::new(""),
        OsStr::new("readlink /proc/self/fd/0; readlink /proc/self/fd/1"),
        b"input",
        Path::new("/tmp"),
    )
    .unwrap();
    assert!(result.status.success());
    let paths = String::from_utf8(result.output).unwrap();
    let paths: Vec<_> = paths.lines().map(Path::new).collect();
    assert_eq!(paths.len(), 2);
    assert!(
        paths
            .iter()
            .all(|path| !path.exists() && !path.parent().unwrap().exists())
    );
}
