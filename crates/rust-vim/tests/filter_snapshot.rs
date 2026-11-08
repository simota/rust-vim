use rust_vim::{
    fileio::ExpansionShell,
    shell::{FilterInput, run_filter_snapshot},
};
use std::{ffi::OsStr, path::Path};
fn shell() -> ExpansionShell<'static> {
    ExpansionShell {
        program: Path::new("/bin/sh"),
        command_flag: OsStr::new("-c"),
        xquote: OsStr::new(""),
        xescape: OsStr::new(""),
    }
}
#[test]
fn filter_snapshot_selects_range_and_writes_default_final_newline() {
    let buffer = rv_core::Buffer::new("first\nsecond\nthird".into());
    let snapshot = buffer.snapshot();
    let result = run_filter_snapshot(
        shell(),
        OsStr::new(""),
        OsStr::new("cat"),
        FilterInput {
            snapshot: &snapshot,
            lines: 1..2,
            options: rv_core::FileOptions {
                endofline: false,
                ..Default::default()
            },
        },
        Path::new("/tmp"),
    )
    .unwrap();
    assert!(result.status.success());
    assert_eq!(result.output.unwrap().to_bytes(), b"second");
}
#[test]
fn filter_snapshot_distinguishes_empty_stream_and_empty_line() {
    let buffer = rv_core::Buffer::new("text".into());
    let snapshot = buffer.snapshot();
    for (command, expected) in [("true", None), ("printf '\\n'", Some(""))] {
        let result = run_filter_snapshot(
            shell(),
            OsStr::new(""),
            OsStr::new(command),
            FilterInput {
                snapshot: &snapshot,
                lines: 0..1,
                options: Default::default(),
            },
            Path::new("/tmp"),
        )
        .unwrap();
        assert_eq!(result.output.as_ref().map(|text| text.as_str()), expected);
    }
}
#[test]
fn filter_snapshot_writes_raw_input_then_decodes_nonzero_output() {
    let directory = tempfile::tempdir().unwrap();
    let snapshot =
        rv_core::Buffer::with_empty_buffer(rv_core::ByteText::from_bytes(b"A\xff\0"), false)
            .snapshot();
    let result = run_filter_snapshot(
        shell(),
        OsStr::new(""),
        OsStr::new("tee received; exit 7"),
        FilterInput {
            snapshot: &snapshot,
            lines: 0..1,
            options: Default::default(),
        },
        directory.path(),
    )
    .unwrap();
    assert_eq!(result.status.code(), Some(7));
    assert_eq!(result.output.unwrap().to_bytes(), "Aÿ\0".as_bytes());
    assert_eq!(
        std::fs::read(directory.path().join("received")).unwrap(),
        b"A\xff\0\n"
    );
}
