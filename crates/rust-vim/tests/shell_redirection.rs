use rust_vim::fileio::{ExpansionShell, ShellIoConfig, prepare_shell_io_command_configured};
use rv_engine::{ShellIoMode, ShellIoOptions};
use std::{ffi::OsStr, path::Path};
#[test]
fn redirection_uses_native_placeholder_and_literal_percent_rules() {
    let shell = ExpansionShell::from(Path::new("/bin/sh"));
    for (redirect, expected) in [
        (">%s 2>&1", "(cat) < /tmp/input>/tmp/output 2>&1"),
        (">", "(cat) < /tmp/input > /tmp/output"),
        ("> %s", "(cat) < /tmp/input> /tmp/output"),
        (">%s %% 2>&1", "(cat) < /tmp/input>/tmp/output % 2>&1"),
        (">%%s", "(cat) < /tmp/input >%%s /tmp/output"),
    ] {
        let options = ShellIoOptions {
            redirect: redirect.into(),
            ..Default::default()
        };
        let command = prepare_shell_io_command_configured(
            shell,
            OsStr::new(""),
            OsStr::new("cat"),
            Path::new("/tmp/input"),
            Path::new("/tmp/output"),
            Path::new("/tmp"),
            ShellIoConfig {
                mode: ShellIoMode::Replace,
                options: &options,
            },
        )
        .unwrap();
        assert_eq!(
            command.get_args().last(),
            Some(OsStr::new(expected)),
            "{redirect}"
        );
    }
}

#[test]
fn shellquote_wraps_the_script_inside_temporary_file_redirection() {
    for (mode, script, expected) in [
        (ShellIoMode::Read, "", "('')>/tmp/output 2>&1"),
        (ShellIoMode::Write, "cat", "('cat') < /tmp/input"),
    ] {
        let command = prepare_shell_io_command_configured(
            ExpansionShell::from(Path::new("/bin/sh")),
            OsStr::new("'"),
            OsStr::new(script),
            Path::new("/tmp/input"),
            Path::new("/tmp/output"),
            Path::new("/tmp"),
            ShellIoConfig {
                mode,
                options: &ShellIoOptions::default(),
            },
        )
        .unwrap();
        assert_eq!(
            command.get_args().last(),
            Some(OsStr::new(expected)),
            "{mode:?}"
        );
    }
}

#[test]
fn a_pipe_command_has_no_grouping_or_redirection() {
    let options = ShellIoOptions {
        temporary: false,
        ..Default::default()
    };
    let command = prepare_shell_io_command_configured(
        ExpansionShell::from(Path::new("/bin/sh")),
        OsStr::new(""),
        OsStr::new("cat | tr a-z A-Z"),
        Path::new("/tmp/input"),
        Path::new("/tmp/output"),
        Path::new("/tmp"),
        ShellIoConfig {
            mode: ShellIoMode::Replace,
            options: &options,
        },
    )
    .unwrap();
    assert_eq!(
        command.get_args().last(),
        Some(OsStr::new("cat | tr a-z A-Z"))
    );
}
#[test]
fn fish_grouping_uses_the_native_raw_shell_name_before_argv_unquoting() {
    let options = ShellIoOptions::default();
    let command = prepare_shell_io_command_configured(
        ExpansionShell::from(Path::new("\"/path/fish\"")),
        OsStr::new(""),
        OsStr::new("cat"),
        Path::new("/tmp/input"),
        Path::new("/tmp/output"),
        Path::new("/tmp"),
        ShellIoConfig {
            mode: ShellIoMode::Read,
            options: &options,
        },
    )
    .unwrap();
    assert_eq!(
        command.get_args().last(),
        Some(OsStr::new("(cat)>/tmp/output 2>&1"))
    );
}
