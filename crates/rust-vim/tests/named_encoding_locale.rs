use rust_vim::fileio::decode_configured;
use rv_core::Encoding;
use rv_engine::FileIoOptions;
#[test]
fn codec_names_use_environment_locale_without_changing_global_locale() {
    if let Ok(locale) = std::env::var("RV_NAMED_CODEC_LOCALE_CHILD") {
        // SAFETY: A null value only queries the process locale; copy it before converting.
        let before =
            unsafe { std::ffi::CStr::from_ptr(libc::setlocale(libc::LC_CTYPE, std::ptr::null())) }
                .to_bytes()
                .to_vec();
        // SAFETY: A null handle queries this thread's existing selection.
        let thread_before = unsafe { libc::uselocale(std::ptr::null_mut()) };
        let decoded = decode_configured(
            "AあB\n".as_bytes(),
            FileIoOptions {
                encoding: Some(Encoding::Named("ÿ".into())),
                ..Default::default()
            },
        );
        let expected = if locale == "C" {
            b"A???B".as_slice()
        } else {
            "AあB".as_bytes()
        };
        assert_eq!(decoded.text.to_bytes(), expected);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("saved");
        let snapshot = rv_core::Buffer::new("AÿB".into()).snapshot();
        rust_vim::fileio::save_file(
            &path,
            &snapshot,
            &rv_core::WriteOptions {
                append: false,
                binary: false,
                format: rv_core::FileOptions {
                    encoding: Encoding::Named("ascii//translit".into()),
                    ..Default::default()
                },
                expected: None,
                force: true,
                roundtrip_warning: false,
            },
        )
        .unwrap();
        let expected = if locale == "C" { b"A?B\n" } else { b"AyB\n" };
        assert_eq!(std::fs::read(path).unwrap(), expected);
        // SAFETY: As above, this is a read-only query in this isolated child process.
        let after =
            unsafe { std::ffi::CStr::from_ptr(libc::setlocale(libc::LC_CTYPE, std::ptr::null())) }
                .to_bytes()
                .to_vec();
        assert_eq!(before, after);
        // SAFETY: This is the same read-only thread selection query.
        assert_eq!(thread_before, unsafe {
            libc::uselocale(std::ptr::null_mut())
        });
        return;
    }
    for locale in ["C", "C.UTF-8"] {
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "codec_names_use_environment_locale_without_changing_global_locale",
                "--nocapture",
            ])
            .env("LC_ALL", locale)
            .env("RV_NAMED_CODEC_LOCALE_CHILD", locale)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{locale}: {}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
}
