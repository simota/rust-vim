use rust_vim::{
    fileio::{ExpansionShell, ShellIoConfig},
    shell::{FilterInput, run_shell_io_snapshot_configured},
};
use rv_core::{Buffer, Encoding, FileOptions};
use rv_engine::{FileIoOptions, ShellIoMode, ShellIoOptions};
use std::{ffi::OsStr, path::Path};

#[test]
fn tempfile_read_detects_bom_only_when_buffer_has_no_bom_or_read_edit_resets_it() {
    let snapshot = Buffer::new("base".into()).snapshot();
    for mode in [ShellIoMode::Read, ShellIoMode::Replace] {
        for bom in [false, true] {
            for read_edit in [false, true] {
                if mode == ShellIoMode::Replace && read_edit {
                    continue;
                }
                for encoding in [None, Some(Encoding::Utf8), Some(Encoding::Internal)] {
                    let adopt = mode == ShellIoMode::Read && read_edit;
                    let options = ShellIoOptions {
                        file_options: FileIoOptions {
                            encoding: encoding.clone(),
                            read_edit,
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
                        OsStr::new("printf '\\357\\273\\277body\\n'"),
                        FilterInput {
                            snapshot: &snapshot,
                            lines: 0..1,
                            options: FileOptions {
                                bom,
                                ..Default::default()
                            },
                        },
                        Path::new("/tmp"),
                        ShellIoConfig {
                            mode,
                            options: &options,
                        },
                    )
                    .unwrap();
                    assert!(result.status.success());
                    let expected = if bom && !adopt {
                        "\u{feff}body"
                    } else {
                        "body"
                    };
                    assert_eq!(
                        result.output.unwrap().as_str(),
                        expected,
                        "{mode:?} {bom} {read_edit} {encoding:?}"
                    );
                    assert_eq!(result.file_options.map(|o| o.bom), adopt.then_some(true));
                }
            }
        }
    }
}

#[test]
fn automatic_empty_tempfile_reads_adopt_default_endofline() {
    let dir = tempfile::tempdir().unwrap();
    let snapshot = Buffer::new("base".into()).snapshot();
    for source in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xff\xfe",
        b"\xfe\xff",
        b"\xff\xfe\0\0",
        b"\0\0\xfe\xff",
        b"\xff",
        b"\xef\xbb\xbf\xff",
    ] {
        std::fs::write(dir.path().join("body"), source).unwrap();
        let options = ShellIoOptions {
            file_options: FileIoOptions {
                encodings: Some(
                    vec![Encoding::Named("ucs-bom".into()), Encoding::Utf8].into_boxed_slice(),
                ),
                bad_char: Some(rv_engine::BadCharBehavior::Drop),
                read_edit: true,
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
            OsStr::new("cat body"),
            FilterInput {
                snapshot: &snapshot,
                lines: 0..1,
                options: FileOptions::default(),
            },
            dir.path(),
            ShellIoConfig {
                mode: ShellIoMode::Read,
                options: &options,
            },
        )
        .unwrap();
        assert!(
            result.status.success() && result.output.is_none(),
            "{source:?}"
        );
        assert!(result.file_options.unwrap().endofline, "{source:?}");
        assert_eq!(std::fs::read(dir.path().join("body")).unwrap(), source);
    }
}
