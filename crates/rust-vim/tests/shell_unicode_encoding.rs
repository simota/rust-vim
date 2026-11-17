use rust_vim::{
    fileio::{ExpansionShell, ShellIoConfig},
    shell::{FilterInput, run_shell_io_snapshot_configured},
};

fn shell_bytes(name: &str, text: &[u8]) -> Vec<u8> {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("received");
    let snapshot =
        rv_core::Buffer::with_empty_buffer(rv_core::ByteText::from_bytes(text), false).snapshot();
    let options = rv_engine::ShellIoOptions {
        temporary: true,
        file_options: rv_engine::FileIoOptions {
            encoding: Some(rv_core::Encoding::Named(name.into())),
            ..Default::default()
        },
        ..Default::default()
    };
    let command = format!("cat > {}", path.display());
    let result = run_shell_io_snapshot_configured(
        ExpansionShell::from(std::path::Path::new("/bin/sh")),
        std::ffi::OsStr::new(""),
        std::ffi::OsStr::new(&command),
        FilterInput {
            snapshot: &snapshot,
            lines: 0..1,
            options: Default::default(),
        },
        directory.path(),
        ShellIoConfig {
            mode: rv_engine::ShellIoMode::Write,
            options: &options,
        },
    )
    .unwrap();
    assert!(result.status.success());
    assert_eq!(snapshot.byte_text().to_bytes(), text);
    std::fs::read(path).unwrap()
}

#[test]
fn ucs2_shell_input_keeps_the_low_word_in_each_endian() {
    for (name, expected) in [
        ("ucs-2", b"\0A\xf6\0\0B\0\n".as_slice()),
        ("ucs-2le", b"A\0\0\xf6B\0\n\0"),
    ] {
        assert_eq!(shell_bytes(name, "A😀B".as_bytes()), expected);
    }
}

#[test]
fn utf16_shell_input_wraps_extended_native_values_into_surrogate_pairs() {
    for (name, input, expected) in [
        (
            "utf-16",
            b"A\xf4\x90\x80\x80B".as_slice(),
            b"\0A\xd8\0\xdc\0\0B\0\n".as_slice(),
        ),
        ("utf-16le", b"A\xf4\x90\x80\x80B", b"A\0\0\xd8\0\xdcB\0\n\0"),
        (
            "utf-16",
            b"A\xfd\xbf\xbf\xbf\xbf\xbfB",
            b"\0A\xdb\xbf\xdf\xff\0B\0\n",
        ),
        (
            "utf-16le",
            b"A\xfd\xbf\xbf\xbf\xbf\xbfB",
            b"A\0\xbf\xdb\xff\xdfB\0\n\0",
        ),
    ] {
        assert_eq!(shell_bytes(name, input), expected);
    }
}
