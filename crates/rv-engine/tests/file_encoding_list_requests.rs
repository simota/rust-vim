use rv_engine::{Editor, Effect, Encoding, FileIoOptions, OptionValue, ShellIoMode};
use std::ffi::OsStr;

#[test]
fn a_nondefault_encoding_list_is_owned_by_the_load_request() {
    let mut editor = Editor::default();
    editor
        .set_option("fencs", OptionValue::Str("latin1,utf8".into()))
        .unwrap();
    let effects = editor.open_file("body".into());
    let [Effect::LoadFileConfigured { options, .. }] = &effects[..] else {
        panic!("nondefault candidates absent: {effects:?}")
    };
    assert_eq!(
        options.encodings.as_deref(),
        Some([Encoding::Latin1, Encoding::Utf8].as_slice())
    );
    editor
        .set_option("fencs", OptionValue::Str("cp932".into()))
        .unwrap();
    assert_eq!(
        options.encodings.as_deref(),
        Some([Encoding::Latin1, Encoding::Utf8].as_slice())
    );
}

#[test]
fn tempfile_read_and_filter_requests_keep_the_encoding_list_in_their_payload() {
    for mode in [ShellIoMode::Read, ShellIoMode::Replace] {
        let mut editor = Editor::with_text("base".into());
        editor
            .set_option("fencs", OptionValue::Str("latin1,utf8".into()))
            .unwrap();
        let effects = editor
            .execute_shell_io_os_configured(
                OsStr::new("cat"),
                0..1,
                mode,
                None,
                FileIoOptions::default(),
            )
            .unwrap();
        let effect = match &effects[..] {
            [Effect::PrepareFilter { filter, .. }] => filter.as_ref(),
            [effect] => effect,
            _ => panic!("{effects:?}"),
        };
        let Effect::RunFilter { shell_io, .. } = effect else {
            panic!("{effect:?}")
        };
        assert_eq!(
            shell_io.file_options.encodings.as_deref(),
            Some([Encoding::Latin1, Encoding::Utf8].as_slice())
        );
        editor
            .set_option("fencs", OptionValue::Str("cp932".into()))
            .unwrap();
        assert_eq!(
            shell_io.file_options.encodings.as_deref(),
            Some([Encoding::Latin1, Encoding::Utf8].as_slice())
        );
    }
}

#[test]
fn a_direct_filter_request_also_owns_the_encoding_candidates() {
    let mut editor = Editor::with_text("base".into());
    editor
        .set_option("fencs", OptionValue::Str("latin1,utf8".into()))
        .unwrap();
    let effects = editor.execute_filter_os(OsStr::new("cat"), 0..1).unwrap();
    let [Effect::PrepareFilter { filter, .. }] = &effects[..] else {
        panic!("{effects:?}")
    };
    let Effect::RunFilter { shell_io, .. } = filter.as_ref() else {
        panic!("{filter:?}")
    };
    assert_eq!(
        shell_io.file_options.encodings.as_deref(),
        Some([Encoding::Latin1, Encoding::Utf8].as_slice())
    );
}

#[test]
fn an_empty_list_uses_the_buffer_encoding_for_reads_and_global_encoding_for_new_edits() {
    use rv_engine::{FileCommand, OptionTarget};
    for read in [false, true] {
        let mut editor = Editor::with_text("base".into());
        editor
            .set_option("fencs", OptionValue::Str("".into()))
            .unwrap();
        editor
            .set_option_with_target(
                "fenc",
                OptionValue::Str("cp932".into()),
                OptionTarget::Local,
            )
            .unwrap();
        editor
            .set_option_with_target(
                "fenc",
                OptionValue::Str("latin1".into()),
                OptionTarget::Global,
            )
            .unwrap();
        let command = if read {
            FileCommand::Read {
                path: Some("body".into()),
                after: 1,
            }
        } else {
            FileCommand::Edit {
                path: Some("body".into()),
                force: true,
            }
        };
        let effects = editor.execute_file_command(command).unwrap();
        let [Effect::LoadFileConfigured { options, .. }] = &effects[..] else {
            panic!("{effects:?}")
        };
        assert_eq!(
            options.encodings.as_deref(),
            Some(
                [if read {
                    Encoding::Cp932
                } else {
                    Encoding::Latin1
                }]
                .as_slice()
            ),
            "read={read}"
        );
    }
}

#[test]
fn a_reload_with_a_leading_dot_keeps_the_existing_buffer_encoding() {
    use rv_engine::{Event, FileCommand, OptionTarget};
    let mut editor = Editor::default();
    let effects = editor.open_file("body".into());
    let [Effect::LoadFile { request, .. }] = effects[..] else {
        panic!("{effects:?}")
    };
    let loaded = rv_core::Loaded {
        text: "日本".into(),
        options: rv_core::FileOptions {
            encoding: Encoding::Cp932,
            ..Default::default()
        },
        readonly: false,
        recovery: None,
        meta: None,
        roundtrip_warning: false,
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded),
    });
    editor
        .set_option("fencs", OptionValue::Str("".into()))
        .unwrap();
    editor
        .set_option_with_target(
            "fenc",
            OptionValue::Str("latin1".into()),
            OptionTarget::Global,
        )
        .unwrap();
    let effects = editor
        .execute_file_command(FileCommand::Edit {
            path: Some("./body".into()),
            force: true,
        })
        .unwrap();
    let [Effect::LoadFileConfigured { ref options, .. }] = effects[..] else {
        panic!("{effects:?}")
    };
    assert_eq!(
        options.encodings.as_deref(),
        Some([Encoding::Cp932].as_slice())
    );
}
