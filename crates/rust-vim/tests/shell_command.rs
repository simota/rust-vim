use rust_vim::fileio::{ExpansionShell, prepare_shell_command};
use std::{
    ffi::{OsStr, OsString},
    io::{Read, Write},
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::Path,
    process::Stdio,
};
fn shell<'a>(
    program: &'a str,
    flag: &'a str,
    quote: &'a str,
    escape: &'a str,
) -> ExpansionShell<'a> {
    ExpansionShell {
        program: Path::new(program),
        command_flag: OsStr::new(flag),
        xquote: OsStr::new(quote),
        xescape: OsStr::new(escape),
    }
}
fn argv(command: &std::process::Command) -> Vec<Vec<u8>> {
    std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(|s| s.as_bytes().to_vec())
        .collect()
}
#[test]
fn external_shell_uses_native_shell_words_and_flag_splitting() {
    let command = prepare_shell_command(
        shell("\"/path with space/sh\" -e", " -c  -x", "", ""),
        OsStr::new(""),
        OsStr::new("printf '%s' x | cat"),
        Path::new("/tmp"),
    )
    .unwrap();
    assert_eq!(
        argv(&command),
        [
            b"/path with space/sh".to_vec(),
            b"-e".to_vec(),
            b"".to_vec(),
            b"-c".to_vec(),
            b"-x".to_vec(),
            b"printf '%s' x | cat".to_vec()
        ]
    );
    assert_eq!(command.get_current_dir(), Some(Path::new("/tmp")));
}
#[test]
fn shellquote_is_inside_shellxquote_and_shellxescape() {
    let command = prepare_shell_command(
        shell("sh", "-c", "(", "'x"),
        OsStr::new("'"),
        OsStr::new("echo x"),
        Path::new("/tmp"),
    )
    .unwrap();
    assert_eq!(
        command.get_args().last().unwrap(),
        OsStr::new("(^'echo ^x^')")
    );
    let command = prepare_shell_command(
        shell("sh", "-c", "\"(", "'x"),
        OsStr::new("'"),
        OsStr::new("echo x"),
        Path::new("/tmp"),
    )
    .unwrap();
    assert_eq!(
        command.get_args().last().unwrap(),
        OsStr::new("\"('echo x')\"")
    );
}
#[test]
fn external_shell_preserves_raw_command_and_option_bytes() {
    let program = OsString::from_vec(b"/tmp/sh-\xff \"a \xfe\"".to_vec());
    let script = OsString::from_vec(b"echo \xfd".to_vec());
    let settings = ExpansionShell {
        program: Path::new(&program),
        command_flag: OsStr::from_bytes(b"-\xfc"),
        xquote: OsStr::new(""),
        xescape: OsStr::new(""),
    };
    let command =
        prepare_shell_command(settings, OsStr::new(""), &script, Path::new("/tmp")).unwrap();
    assert_eq!(
        argv(&command),
        [
            b"/tmp/sh-\xff".to_vec(),
            b"a \xfe".to_vec(),
            b"-\xfc".to_vec(),
            b"echo \xfd".to_vec()
        ]
    );
}
#[test]
fn empty_shell_is_rejected_but_nonempty_whitespace_uses_the_combined_argv() {
    let error = prepare_shell_command(
        shell("", "/bin/sh -c", "", ""),
        OsStr::new(""),
        OsStr::new("echo x"),
        Path::new("/tmp"),
    )
    .unwrap_err();
    assert_eq!(error.0, "E91: 'shell' option is empty");
    let command = prepare_shell_command(
        shell(" \t", "", "", ""),
        OsStr::new(""),
        OsStr::new("echo x"),
        Path::new("/tmp"),
    )
    .unwrap();
    assert_eq!(argv(&command), [b"echo x".to_vec()]);
}
#[test]
fn external_shell_command_keeps_stdin_available_for_the_caller() {
    let mut command = prepare_shell_command(
        shell("/bin/sh", "-c", "", ""),
        OsStr::new(""),
        OsStr::new("read line; printf 'out:%s' \"$line\"; printf err >&2; exit 7"),
        Path::new("/tmp"),
    )
    .unwrap();
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"hello\n").unwrap();
    let result = child.wait_with_output().unwrap();
    assert_eq!(result.stdout, b"out:hello");
    assert_eq!(result.stderr, b"err");
    assert_eq!(result.status.code(), Some(7));
}
#[test]
fn caller_supplied_streams_work_with_the_prepared_shell() {
    let mut command = prepare_shell_command(
        shell("/bin/sh", "-c", "", ""),
        OsStr::new(""),
        OsStr::new("printf ready; cat"),
        Path::new("/tmp"),
    )
    .unwrap();
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut output = String::new();
    child.stdin.take().unwrap().write_all(b"payload").unwrap();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut output)
        .unwrap();
    assert!(child.wait().unwrap().success());
    assert_eq!(output, "readypayload");
}
#[test]
fn shellxescape_ignores_an_illegal_utf8_entry_but_matches_its_valid_character() {
    let script = OsStr::from_bytes(b"echo \xff");
    for (escape, expected) in [
        (OsStr::from_bytes(b"\xff"), b"(echo \xff)".as_slice()),
        (OsStr::new("ÿ"), b"(echo ^\xff)".as_slice()),
    ] {
        let settings = ExpansionShell {
            program: Path::new("sh"),
            command_flag: OsStr::new("-c"),
            xquote: OsStr::new("("),
            xescape: escape,
        };
        let command =
            prepare_shell_command(settings, OsStr::new(""), script, Path::new("/tmp")).unwrap();
        assert_eq!(command.get_args().last().unwrap().as_bytes(), expected);
    }
}
