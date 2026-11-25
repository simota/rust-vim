use rv_core::{Encoding, FileFormat, FileOptions, Loaded};
use rv_engine::{
    Editor, Effect, Event, FileCommand, FileIoOptions, Key, OptionTarget, OptionValue,
};

fn loaded_editor() -> Editor {
    let mut editor = Editor::default();
    let effects = editor
        .execute_file_command(FileCommand::Edit {
            path: Some("base".into()),
            force: true,
        })
        .unwrap();
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. } => {
                Some(*request)
            }
            _ => None,
        })
        .unwrap();
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            recovery: None,
            text: "café".into(),
            options: FileOptions::default(),
            meta: None,
            roundtrip_warning: false,
        }),
    });
    assert!(!editor.is_modified());
    editor
}

#[test]
fn fileencoding_setting_canonicalizes_and_returns_to_the_saved_metadata_without_an_undo_edit() {
    let mut editor = loaded_editor();
    let version = editor.buffer().version();
    editor
        .set_option("fenc", OptionValue::Str("ISO88591".into()))
        .unwrap();
    assert_eq!(editor.file_options().encoding, Encoding::Latin1);
    assert_eq!(
        editor.option("fileencoding"),
        Some(&OptionValue::Str("latin1".into()))
    );
    assert!(editor.is_modified());
    editor
        .set_option("fenc", OptionValue::Str("UTF8".into()))
        .unwrap();
    assert_eq!(editor.file_options().encoding, Encoding::Utf8);
    assert!(!editor.is_modified());
    assert_eq!(editor.buffer().version(), version);
}

#[test]
fn fileformat_setting_changes_only_metadata_and_resetting_it_clears_the_metadata_difference() {
    let mut editor = loaded_editor();
    let version = editor.buffer().version();
    editor
        .set_option("ff", OptionValue::Str("dos".into()))
        .unwrap();
    assert_eq!(editor.file_options().format, FileFormat::Dos);
    assert!(editor.is_modified());
    editor
        .set_option("ff", OptionValue::Str("unix".into()))
        .unwrap();
    assert_eq!(editor.file_options().format, FileFormat::Unix);
    assert!(!editor.is_modified());
    assert_eq!(editor.buffer().version(), version);
}

#[test]
fn global_and_local_fileencoding_targets_keep_current_io_and_future_defaults_separate() {
    let mut editor = loaded_editor();
    editor
        .set_option_with_target(
            "fenc",
            OptionValue::Str("latin1".into()),
            OptionTarget::Global,
        )
        .unwrap();
    assert_eq!(editor.file_options().encoding, Encoding::Utf8);
    assert!(!editor.is_modified());
    editor
        .set_option_with_target(
            "fenc",
            OptionValue::Str("euc-jp".into()),
            OptionTarget::Local,
        )
        .unwrap();
    assert_eq!(editor.file_options().encoding, Encoding::EucJp);
    assert_eq!(
        editor.global_option("fenc"),
        Some(&OptionValue::Str("latin1".into()))
    );
    assert!(editor.is_modified());
}

#[test]
fn empty_fileformat_keeps_its_option_identity_and_uses_dos_serialization() {
    let mut editor = loaded_editor();
    editor
        .set_option("ff", OptionValue::Str("".into()))
        .unwrap();
    assert_eq!(editor.file_options().format, FileFormat::Empty);
    assert!(editor.file_options().format.is_dos());
    assert_eq!(editor.option("ff"), Some(&OptionValue::Str("".into())));
    assert!(editor.is_modified());
}

#[test]
fn save_completion_keeps_newer_metadata_and_only_checkpoints_the_snapshot() {
    for (option, saved_value, current_value) in [("ff", "dos", "mac"), ("fenc", "latin1", "euc-jp")]
    {
        let mut editor = loaded_editor();
        editor
            .set_option(option, OptionValue::Str(saved_value.into()))
            .unwrap();
        let effects = editor
            .execute_file_command(FileCommand::Write {
                path: None,
                force: false,
                quit: false,
            })
            .unwrap();
        let (request, version) = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::SaveFile {
                    request, snapshot, ..
                } => Some((*request, snapshot.version())),
                _ => None,
            })
            .unwrap();
        editor
            .set_option(option, OptionValue::Str(current_value.into()))
            .unwrap();
        editor.handle(Event::FileSaved {
            request,
            result: Ok(rv_core::SavedMeta {
                report: None,
                new_file: false,
                meta: rv_core::FileMeta {
                    modified: None,
                    len: 7,
                },
                version,
            }),
        });
        let expected = if option == "ff" {
            FileOptions {
                format: FileFormat::Mac,
                ..FileOptions::default()
            }
        } else {
            FileOptions {
                encoding: Encoding::EucJp,
                ..FileOptions::default()
            }
        };
        assert_eq!(editor.file_options(), expected);
        assert_eq!(
            editor.option(option),
            Some(&OptionValue::Str(current_value.into()))
        );
        assert!(editor.is_modified());
        editor
            .set_option(option, OptionValue::Str(saved_value.into()))
            .unwrap();
        assert!(!editor.is_modified());
    }
}

#[test]
fn unnamed_empty_encoding_preserves_utf8_io_and_tracks_the_logical_option() {
    let mut editor = Editor::default();
    assert_eq!(editor.option("fenc"), Some(&OptionValue::Str("".into())));
    assert_eq!(editor.file_options().encoding, Encoding::Utf8);
    assert!(!editor.is_modified());
    editor
        .set_option("fenc", OptionValue::Str("utf-8".into()))
        .unwrap();
    assert_eq!(editor.file_options().encoding, Encoding::Utf8);
    assert!(editor.is_modified());
    editor
        .set_option("fenc", OptionValue::Str("".into()))
        .unwrap();
    assert_eq!(editor.file_options().encoding, Encoding::Internal);
    assert!(!editor.is_modified());
}

#[test]
fn fileencoding_preserves_unknown_native_bytes_while_canonicalizing_ascii() {
    use std::os::unix::ffi::OsStringExt;
    let mut editor = loaded_editor();
    editor
        .set_option(
            "fenc",
            OptionValue::Str(std::ffi::OsString::from_vec(b"UTF8_\xff".to_vec())),
        )
        .unwrap();
    assert_eq!(
        editor.option("fenc"),
        Some(&OptionValue::Str(std::ffi::OsString::from_vec(
            b"utf8-\xff".to_vec()
        )))
    );
    assert_eq!(editor.file_options().encoding.name_bytes(), b"utf8-\xff");
    assert!(editor.is_modified());
    editor
        .set_option("fenc", OptionValue::Str("UTF8".into()))
        .unwrap();
    assert!(!editor.is_modified());
}

#[test]
fn endofline_changes_io_and_modified_state_without_changing_text_history() {
    let mut editor = loaded_editor();
    let version = editor.buffer().version();
    let text = editor.buffer().text();
    assert_eq!(editor.option("eol"), Some(&OptionValue::Bool(true)));
    editor.set_option("eol", OptionValue::Bool(false)).unwrap();
    assert!(!editor.file_options().endofline);
    assert!(editor.is_modified());
    assert_eq!(editor.buffer().version(), version);
    assert_eq!(editor.buffer().text(), text);
    editor
        .set_option("endofline", OptionValue::Bool(true))
        .unwrap();
    assert!(editor.file_options().endofline);
    assert!(!editor.is_modified());
}

#[test]
fn global_endofline_does_not_change_loaded_or_new_empty_buffer_metadata() {
    let mut editor = loaded_editor();
    editor
        .set_option_with_target("eol", OptionValue::Bool(false), OptionTarget::Global)
        .unwrap();
    assert_eq!(editor.global_option("eol"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.option("eol"), Some(&OptionValue::Bool(true)));
    assert!(editor.file_options().endofline);
    assert!(!editor.is_modified());
    editor.execute_empty_file(true).unwrap();
    assert_eq!(editor.option("eol"), Some(&OptionValue::Bool(true)));
    assert!(editor.file_options().endofline);
    assert!(!editor.is_modified());
}

#[test]
fn a_save_checkpoints_endofline_from_the_request_and_keeps_a_newer_setting() {
    let mut editor = loaded_editor();
    editor.set_option("eol", OptionValue::Bool(false)).unwrap();
    let effects = editor
        .execute_file_command(FileCommand::Write {
            path: None,
            force: false,
            quit: false,
        })
        .unwrap();
    let (request, version) = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::SaveFile {
                request,
                snapshot,
                options,
                ..
            } => {
                assert!(!options.format.endofline);
                Some((*request, snapshot.version()))
            }
            _ => None,
        })
        .unwrap();
    editor.set_option("eol", OptionValue::Bool(true)).unwrap();
    editor.handle(Event::FileSaved {
        request,
        result: Ok(rv_core::SavedMeta {
            report: None,
            new_file: false,
            meta: rv_core::FileMeta {
                modified: None,
                len: 7,
            },
            version,
        }),
    });
    assert!(editor.file_options().endofline);
    assert_eq!(editor.option("eol"), Some(&OptionValue::Bool(true)));
    assert!(editor.is_modified());
    editor.set_option("eol", OptionValue::Bool(false)).unwrap();
    assert!(!editor.is_modified());
}

#[test]
fn write_report_describes_the_serialized_range_and_format() {
    let mut editor = loaded_editor();
    editor.set_option("eol", OptionValue::Bool(false)).unwrap();
    editor.handle(Event::Key(Key::Char('o')));
    editor.handle(Event::Key(Key::Char('x')));
    editor.handle(Event::Key(Key::Escape));
    let effects = editor
        .execute_file_command_configured(
            FileCommand::WriteRange {
                path: Some("out".into()),
                force: false,
                quit: false,
                lines: 0..1,
            },
            FileIoOptions {
                format: Some(FileFormat::Dos),
                ..FileIoOptions::default()
            },
        )
        .unwrap();
    let [
        Effect::SaveFile {
            request,
            snapshot,
            options,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("expected a save request");
    };
    assert_eq!(options.format.format, FileFormat::Dos);
    assert!(options.format.endofline);
    editor.handle(Event::FileSaved {
        request: *request,
        result: Ok(rv_core::SavedMeta {
            report: None,
            new_file: true,
            meta: rv_core::FileMeta {
                modified: None,
                len: 7,
            },
            version: snapshot.version(),
        }),
    });
    assert_eq!(editor.message(), Some("\"out\" [New][dos] 1L, 7B written"));
    assert_eq!(editor.file_options().format, FileFormat::Unix);
    assert!(!editor.file_options().endofline);
}

#[test]
fn loading_a_file_adopts_endofline_without_inheriting_a_global_default() {
    for terminated in [false, true] {
        let mut editor = Editor::default();
        editor
            .set_option_with_target("eol", OptionValue::Bool(!terminated), OptionTarget::Global)
            .unwrap();
        let effects = editor
            .execute_file_command(FileCommand::Edit {
                path: Some("body".into()),
                force: true,
            })
            .unwrap();
        let request = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. } => {
                    Some(*request)
                }
                _ => None,
            })
            .unwrap();
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(Loaded {
                readonly: false,
                recovery: None,
                text: "AB".into(),
                options: FileOptions {
                    endofline: terminated,
                    ..FileOptions::default()
                },
                meta: None,
                roundtrip_warning: false,
            }),
        });
        assert_eq!(editor.option("eol"), Some(&OptionValue::Bool(terminated)));
        assert_eq!(
            editor.global_option("eol"),
            Some(&OptionValue::Bool(!terminated))
        );
        assert_eq!(editor.file_options().endofline, terminated);
        assert!(!editor.is_modified());
    }
}
