use rust_vim::{
    fileio::{ExpansionShell, ShellIoConfig},
    shell::{FilterInput, run_shell_io_snapshot_configured},
};
use rv_core::{Buffer, ByteText, Encoding, FileOptions};
use rv_engine::{FileIoOptions, ShellIoMode, ShellIoOptions};
use std::{ffi::OsStr, path::Path};

#[test]
fn latin1_tempfile_input_converts_native_units_and_retains_conversion_remainder() {
    for (body, expected) in [
        ("日本😀".as_bytes(), b"\xbf\xbf\xbf".as_slice()),
        (b"A\xffB", b"A\xffB"),
        (b"A\xc0\x80B", b"A\0B"),
        (b"A\xf8\x88\x80\x80\x80B", b"A\xbfB"),
        (b"A\xe3\x81", b"\xe3\x81\xbf"),
        (b"A\0B", b"A\0B"),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(body), false).snapshot();
        let options = ShellIoOptions {
            file_options: FileIoOptions {
                encoding: Some(Encoding::Latin1),
                ..Default::default()
            },
            ..Default::default()
        };
        let result = run_shell_io_snapshot_configured(
            ExpansionShell {
                program: Path::new("/bin/sh"),
                command_flag: OsStr::new("-c"),
                xquote: OsStr::new(""),
                xescape: OsStr::new(""),
            },
            OsStr::new(""),
            OsStr::new("cat >received"),
            FilterInput {
                snapshot: &snapshot,
                lines: 0..1,
                options: FileOptions {
                    endofline: false,
                    ..Default::default()
                },
            },
            directory.path(),
            ShellIoConfig {
                mode: ShellIoMode::Write,
                options: &options,
            },
        )
        .unwrap();
        assert!(result.status.success());
        assert_eq!(
            std::fs::read(directory.path().join("received")).unwrap(),
            expected,
            "{body:?}"
        );
    }
}

#[test]
fn ordinary_file_latin1_encoding_still_rejects_unrepresentable_characters() {
    assert!(
        rust_vim::fileio::encode_output(
            "日本😀",
            FileOptions {
                encoding: Encoding::Latin1,
                ..Default::default()
            },
            false
        )
        .is_err()
    );
}
