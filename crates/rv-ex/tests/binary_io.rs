#[path = "../../rv-engine/tests/support/filter_protocol.rs"]
mod filter_protocol;
use rv_engine::{Editor, Effect, Event, FileFormat, OptionValue};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::with_text("base".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}

#[test]
fn binary_aliases_belong_to_read_but_write_is_transient() {
    for (flag, value) in [
        ("bin", true),
        ("binary", true),
        ("nobin", false),
        ("nobinary", false),
    ] {
        let mut e = editor();
        let effects = e.execute_ex(&format!("read ++{flag} missing"));
        let [
            Effect::LoadFileConfigured {
                request, options, ..
            },
        ] = &effects[..]
        else {
            panic!("{effects:?}")
        };
        assert_eq!(options.binary, Some(value));
        e.handle(Event::FileReadInitialized {
            request: *request,
            format: FileFormat::Unix,
        });
        assert_eq!(e.option("binary"), Some(&OptionValue::Bool(value)));
        assert_eq!(e.global_option("bin"), Some(&OptionValue::Bool(false)));
        e.handle(Event::FileLoaded {
            request: *request,
            result: Err(rv_core::IoError("missing".into())),
        });
        let effects = e.execute_ex(&format!("write ++{flag} copy"));
        assert!(matches!(&effects[..],[Effect::SaveFile{options,..}] if options.binary==value));
    }
}

#[test]
fn inherited_binary_is_snapshotted_without_becoming_an_override() {
    let mut e = editor();
    e.set_option_with_target(
        "binary",
        OptionValue::Bool(true),
        rv_engine::OptionTarget::Local,
    )
    .unwrap();
    let effects = e.execute_ex("read source");
    let [Effect::LoadFileConfigured { options, .. }] = &effects[..] else {
        panic!("{effects:?}")
    };
    assert_eq!(options.binary, None);
    assert!(options.is_binary());
}

#[test]
fn setlocal_and_setglobal_binary_have_distinct_owners() {
    let mut e = editor();
    e.execute_ex("setlocal bin");
    assert!(e.binary());
    assert_eq!(e.global_option("bin"), Some(&OptionValue::Bool(false)));
    e.execute_ex("setglobal bin");
    e.execute_ex("setlocal nobin");
    assert!(!e.binary());
    assert_eq!(e.global_option("bin"), Some(&OptionValue::Bool(true)));
}

#[test]
fn binary_range_write_uses_last_read_line_even_with_endofline_set() {
    let mut e = Editor::with_text("base\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = e.execute_ex("1read source");
    let [Effect::LoadFile { request, .. }] = &effects[..] else {
        panic!("{effects:?}")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: "tail".into(),
            options: rv_core::FileOptions {
                endofline: false,
                ..Default::default()
            },
            recovery: None,
            roundtrip_warning: false,
            meta: Some(rv_core::FileMeta {
                modified: None,
                len: 4,
            }),
        }),
    });
    assert_eq!(e.buffer().text(), "base\ntail\nlast");
    assert!(e.file_options().endofline);
    let effects = e.execute_ex("2write ++bin copy");
    let [
        Effect::SaveFile {
            request,
            snapshot,
            options,
            ..
        },
    ] = &effects[..]
    else {
        panic!("{effects:?}")
    };
    assert_eq!(snapshot.text(), "tail");
    assert!(!options.format.endofline);
    e.handle(Event::FileWriteInitialized { request: *request });
    e.handle(Event::FileSaved {
        request: *request,
        result: Ok(rv_core::SavedMeta {
            report: None,
            new_file: false,
            version: snapshot.version(),
            meta: rv_core::FileMeta {
                modified: None,
                len: 4,
            },
        }),
    });
    let effects = e.execute_ex("2write! ++bin copy");
    assert!(matches!(&effects[..], [Effect::SaveFile { options, .. }] if options.format.endofline));
    assert!(!e.binary());
}

#[test]
fn read_without_final_newline_does_not_change_nonbinary_range_write() {
    let mut e = editor();
    let effects = e.execute_ex("read source");
    let [Effect::LoadFile { request, .. }] = &effects[..] else {
        panic!()
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: "tail".into(),
            options: rv_core::FileOptions {
                endofline: false,
                ..Default::default()
            },
            recovery: None,
            roundtrip_warning: false,
            meta: Some(rv_core::FileMeta {
                modified: None,
                len: 4,
            }),
        }),
    });
    let effects = e.execute_ex("write copy");
    assert!(matches!(&effects[..], [Effect::SaveFile { options, .. }] if options.format.endofline));
}

#[test]
fn stale_save_initialization_cannot_clear_a_subsequent_read_marker() {
    fn read(e: &mut Editor) {
        let effects = e.execute_ex("1read source");
        let [Effect::LoadFile { request, .. }] = &effects[..] else {
            panic!()
        };
        e.handle(Event::FileLoaded {
            request: *request,
            result: Ok(rv_core::Loaded {
                readonly: false,
                text: "tail".into(),
                options: rv_core::FileOptions {
                    endofline: false,
                    ..Default::default()
                },
                recovery: None,
                roundtrip_warning: false,
                meta: Some(rv_core::FileMeta {
                    modified: None,
                    len: 4,
                }),
            }),
        });
    }
    let mut e = Editor::with_text("base\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    read(&mut e);
    let effects = e.execute_ex("2write ++bin copy");
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = &effects[..]
    else {
        panic!()
    };
    e.handle(Event::FileWriteInitialized { request: *request });
    e.handle(Event::FileSaved {
        request: *request,
        result: Ok(rv_core::SavedMeta {
            report: None,
            new_file: false,
            version: snapshot.version(),
            meta: rv_core::FileMeta {
                modified: None,
                len: 4,
            },
        }),
    });
    read(&mut e);
    e.handle(Event::FileWriteInitialized { request: *request });
    let effects = e.execute_ex("2write! ++bin second");
    assert!(
        matches!(&effects[..], [Effect::SaveFile { options, .. }] if !options.format.endofline)
    );
}

#[test]
fn binary_prefix_abbreviations_leave_filename_bar_and_comment_syntax() {
    for (flag, binary) in [
        ("bin", true),
        ("bina", true),
        ("binar", true),
        ("binary", true),
        ("nobin", false),
        ("nobina", false),
        ("nobinar", false),
        ("nobinary", false),
    ] {
        let mut e = editor();
        let effects = e.execute_ex(&format!("read ++{flag}42"));
        assert!(
            matches!(&effects[..], [Effect::LoadFileConfigured { path, options, .. }]
            if path == std::path::Path::new("42") && options.binary == Some(binary)),
            "{flag}: {effects:?}"
        );
        let command = format!("read ++{flag}|setlocal nobin");
        let (parsed, rest) = rv_ex::parse_next(&command).unwrap().unwrap();
        assert_eq!(parsed.arguments, format!("++{flag}"));
        assert_eq!(rest, "setlocal nobin");
        let command = format!("read ++{flag}\"comment");
        let (parsed, rest) = rv_ex::parse_next(&command).unwrap().unwrap();
        assert_eq!(parsed.arguments, format!("++{flag}"));
        assert_eq!(rest, "");
    }
}

#[test]
fn binary_prefix_keeps_shell_pipeline_after_attached_bang() {
    for flag in [
        "bin", "bina", "binar", "binary", "nobin", "nobina", "nobinar", "nobinary",
    ] {
        let mut e = editor();
        let effects = e.execute_ex(&format!("read ++{flag}!cat source | cat"));
        let effects = filter_protocol::complete(&mut e, effects);
        assert!(
            matches!(&effects[..], [Effect::RunFilter { command, shell_io, .. }]
            if command == "cat source | cat" && shell_io.file_options.binary == Some(!flag.starts_with("no"))),
            "{flag}: {effects:?}"
        );
    }
}

#[test]
fn tempfile_input_consumes_read_marker_even_when_shell_start_fails() {
    for temporary in [true, false] {
        for binary in [true, false] {
            let mut e =
                Editor::with_text("base\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
            let effects = e.execute_ex("1read source");
            let [Effect::LoadFile { request, .. }] = &effects[..] else {
                panic!()
            };
            e.handle(Event::FileLoaded {
                request: *request,
                result: Ok(rv_core::Loaded {
                    readonly: false,
                    text: "tail".into(),
                    options: rv_core::FileOptions {
                        endofline: false,
                        ..Default::default()
                    },
                    recovery: None,
                    roundtrip_warning: false,
                    meta: Some(rv_core::FileMeta {
                        modified: None,
                        len: 4,
                    }),
                }),
            });
            e.execute_ex(if temporary { "set stmp" } else { "set nostmp" });
            e.execute_ex(if binary {
                "setlocal bin"
            } else {
                "setlocal nobin"
            });
            let effects = e.execute_ex("2write !cat");
            let effects = filter_protocol::complete(&mut e, effects);
            let [
                Effect::RunFilter {
                    request, shell_io, ..
                },
            ] = &effects[..]
            else {
                panic!("{effects:?}")
            };
            assert!(shell_io.no_eol_at_end);
            e.handle(Event::FilterDone {
                request: *request,
                result: Err(rv_core::IoError("cannot spawn shell".into())),
            });
            assert_eq!(e.buffer().text(), "base\ntail\nlast");
            let effects = e.execute_ex("2write ++bin copy");
            assert!(
                matches!(&effects[..], [Effect::SaveFile { options, .. }] if options.format.endofline == temporary),
                "temporary={temporary}, binary={binary}: {effects:?}"
            );
            assert_eq!(e.binary(), binary);
        }
    }
}
