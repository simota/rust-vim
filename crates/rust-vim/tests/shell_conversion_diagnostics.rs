use rust_vim::{
    fileio::{ExpansionShell, ShellIoConfig},
    shell::{FilterInput, run_shell_io_snapshot_configured},
};

#[test]
fn unrepresentable_tempfile_input_reports_conversion_and_creation_failures_without_running_shell() {
    for mode in [
        rv_engine::ShellIoMode::Write,
        rv_engine::ShellIoMode::Replace,
    ] {
        let directory = tempfile::tempdir().unwrap();
        let marker = directory.path().join("invoked");
        let snapshot = rv_core::Buffer::new("AあB".into()).snapshot();
        let options = rv_engine::ShellIoOptions {
            temporary: true,
            file_options: rv_engine::FileIoOptions {
                encoding: Some(rv_core::Encoding::Named("ascii".into())),
                ..Default::default()
            },
            ..Default::default()
        };
        let command = format!("touch {}", marker.display());
        let error = run_shell_io_snapshot_configured(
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
                mode,
                options: &options,
            },
        )
        .unwrap_err();
        let (path, diagnostic) = error.0.strip_prefix('"').unwrap().split_once('"').unwrap();
        assert_eq!(
            diagnostic,
            format!(
                " E513: write error, conversion failed (make 'fenc' empty to override)\nWARNING: Original file may be lost or damaged\ndon't quit the editor until the file is successfully written!\nE482: Can't create file {path}"
            )
        );
        assert!(!marker.exists());
        assert_eq!(snapshot.byte_text().to_bytes(), "AあB".as_bytes());
    }
}
