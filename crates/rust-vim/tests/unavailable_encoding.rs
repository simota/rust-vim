use rust_vim::fileio::{decode_configured, load_file_configured_state, save_file};
use rv_core::{Encoding, FileOptions, WriteOptions};
use rv_engine::{BadCharBehavior, FileIoOptions};

fn request(name: &str) -> FileIoOptions {
    FileIoOptions {
        encoding: Some(Encoding::Named(name.into())),
        ..Default::default()
    }
}

#[test]
fn unavailable_decoder_falls_back_to_internal_utf8_with_bad_policy() {
    for (bad, expected, warning) in [
        (BadCharBehavior::Replace(b'?'), b"A?B".as_slice(), true),
        (BadCharBehavior::Drop, b"AB", true),
        (BadCharBehavior::Keep, b"A\x80B", false),
    ] {
        let decoded = decode_configured(
            b"A\x80B\n",
            FileIoOptions {
                bad_char: Some(bad),
                ..request("not-a-codec")
            },
        );
        assert_eq!(decoded.options.encoding, Encoding::Internal);
        assert_eq!(decoded.text.to_bytes(), expected);
        assert_eq!(decoded.roundtrip_warning, warning);
    }
}

#[test]
fn unavailable_decoder_binary_retains_raw_bytes_and_disables_bom_detection() {
    let decoded = decode_configured(
        b"\xef\xbb\xbfA\x80B\n",
        FileIoOptions {
            binary: Some(true),
            ..request("not-a-codec")
        },
    );
    assert_eq!(decoded.options.encoding, Encoding::Internal);
    assert_eq!(decoded.text.to_bytes(), b"\xef\xbb\xbfA\x80B");
    assert!(!decoded.options.bom);
    assert!(!decoded.roundtrip_warning);
}

#[test]
fn missing_file_retains_the_requested_arbitrary_name() {
    let dir = tempfile::tempdir().unwrap();
    let (loaded, empty) = load_file_configured_state(
        &dir.path().join("missing"),
        request("arbitrary-private-encoding-1234567890"),
    )
    .unwrap();
    assert!(empty);
    assert!(loaded.meta.is_none());
    assert_eq!(
        loaded.options.encoding.name(),
        "arbitrary-private-encoding-1234567890"
    );
}

#[test]
fn available_named_converter_is_used_instead_of_unavailable_fallback() {
    let decoded = decode_configured(b"\xf0\xd2\xc9\xd7\xc5\xd4\n", request("koi8-r"));
    assert_eq!(decoded.text.as_str(), "Привет");
    assert_eq!(decoded.options.encoding.name(), "koi8-r");
    assert!(!decoded.roundtrip_warning);
}

#[test]
fn unavailable_write_requires_force_and_forced_bytes_suppress_bom() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("output");
    std::fs::write(&path, b"sentinel").unwrap();
    let snapshot = rv_core::Buffer::new("A\u{80}B".into()).snapshot();
    let mut options = WriteOptions {
        append: false,
        binary: false,
        format: FileOptions {
            encoding: Encoding::Named("not-a-codec".into()),
            bom: true,
            ..Default::default()
        },
        expected: None,
        force: false,
        roundtrip_warning: false,
    };
    let error = save_file(&path, &snapshot, &options).unwrap_err();
    assert!(error.0.contains("E213"), "{error:?}");
    assert_eq!(std::fs::read(&path).unwrap(), b"sentinel");
    options.force = true;
    save_file(&path, &snapshot, &options).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"A\xc2\x80B\n");
}

#[test]
fn ucs_bom_request_selects_the_detected_codec_even_in_an_existing_bom_context() {
    for (bytes, name) in [
        (b"\xef\xbb\xbfA\n".as_slice(), "utf-8"),
        (b"\xff\xfeA\0\n\0", "utf-16le"),
        (b"\xfe\xff\0A\0\n", "utf-16"),
        (b"\xff\xfe\0\0A\0\0\0\n\0\0\0", "ucs-4le"),
        (b"\0\0\xfe\xff\0\0\0A\0\0\0\n", "ucs-4"),
    ] {
        let decoded = decode_configured(
            bytes,
            FileIoOptions {
                keep_bom: true,
                ..request("ucs-bom")
            },
        );
        assert_eq!(decoded.text.as_str(), "A");
        assert_eq!(decoded.options.encoding.name(), name);
        assert!(decoded.options.bom);
    }
}

#[test]
fn empty_tempfile_shell_write_still_checks_encoding_and_pipe_bypasses_it() {
    use rust_vim::{
        fileio::{ExpansionShell, ShellIoConfig},
        shell::{FilterInput, run_shell_io_snapshot_configured},
    };
    let dir = tempfile::tempdir().unwrap();
    let snapshot = rv_core::Buffer::new(String::new()).snapshot();
    for temporary in [true, false] {
        let path = dir
            .path()
            .join(if temporary { "temporary" } else { "pipe" });
        let options = rv_engine::ShellIoOptions {
            temporary,
            file_options: request("not-a-codec"),
            ..Default::default()
        };
        let script = format!("cat >{}", path.display());
        let result = run_shell_io_snapshot_configured(
            ExpansionShell::from(std::path::Path::new("/bin/sh")),
            std::ffi::OsStr::new(""),
            std::ffi::OsStr::new(&script),
            FilterInput {
                snapshot: &snapshot,
                lines: 0..1,
                options: Default::default(),
            },
            dir.path(),
            ShellIoConfig {
                mode: rv_engine::ShellIoMode::Write,
                options: &options,
            },
        );
        if temporary {
            let error = result.unwrap_err();
            assert!(error.0.contains("E213: Cannot convert"), "{error:?}");
            assert!(error.0.contains("\nE482: Can't create file "), "{error:?}");
            assert_eq!(error.0.lines().count(), 2);
            assert!(!path.exists());
        } else {
            assert!(result.unwrap().status.success());
            assert_eq!(std::fs::read(&path).unwrap(), b"\n");
        }
    }
}
