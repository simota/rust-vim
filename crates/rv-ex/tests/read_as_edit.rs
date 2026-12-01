#[path = "../../rv-engine/tests/support/filter_protocol.rs"]
mod filter_protocol;
use rv_core::{Encoding, FileFormat, FileMeta, FileOptions, IoError, Loaded};
use rv_engine::{Editor, Effect, Event};
use std::rc::Rc;

fn loaded(text: &str, options: FileOptions) -> Loaded {
    Loaded {
        readonly: false,
        text: text.into(),
        options,
        recovery: None,
        roundtrip_warning: false,
        meta: Some(FileMeta {
            modified: None,
            len: 17,
        }),
    }
}
fn options() -> FileOptions {
    FileOptions {
        encoding: Encoding::Latin1,
        format: FileFormat::Mac,
        endofline: false,
        bom: false,
    }
}
fn editor(named: bool) -> Editor {
    let mut e = Editor::with_text("base".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    if named {
        let [Effect::LoadFile { request, .. }] = &e.open_file("current".into())[..] else {
            panic!()
        };
        e.handle(Event::FileLoaded {
            request: *request,
            result: Ok(loaded("base", FileOptions::default())),
        });
    }
    e
}

#[test]
fn read_as_edit_adopts_settings_without_replacing_file_identity() {
    for named in [false, true] {
        let mut e = editor(named);
        let effects = e.execute_ex("read ++edit source");
        let [
            Effect::LoadFileConfigured {
                request,
                options: overrides,
                ..
            },
        ] = &effects[..]
        else {
            panic!("{effects:?}")
        };
        assert!(overrides.read_edit);
        let mut value = loaded("ÿ", options());
        value.meta.as_mut().unwrap().len = 999;
        value.roundtrip_warning = true;
        e.handle(Event::FileLoadedConfigured {
            request: *request,
            result: Ok(value),
            empty_buffer: false,
        });
        assert_eq!(e.buffer().text(), "base\nÿ");
        assert_eq!(e.file_options(), options());
        if named {
            let state = e.file_state().unwrap();
            assert_eq!(state.path, std::path::Path::new("current"));
            assert_eq!(state.meta.as_ref().unwrap().len, 17);
            assert!(!state.roundtrip_warning);
        } else {
            assert!(e.file_state().is_none());
        }
        let effects = e.execute_ex("write! copy");
        assert!(
            matches!(&effects[..], [Effect::SaveFile {options: write, ..}] if write.format == options()),
            "{effects:?}"
        );
    }
}

#[test]
fn failed_and_late_read_responses_do_not_adopt_settings() {
    let mut e = editor(true);
    let effects = e.execute_ex("read ++edit missing");
    let [Effect::LoadFileConfigured { request, .. }] = &effects[..] else {
        panic!()
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Err(IoError("missing".into())),
    });
    e.handle(Event::FileLoadedConfigured {
        request: *request,
        result: Ok(loaded("late", options())),
        empty_buffer: false,
    });
    assert_eq!(e.file_options(), FileOptions::default());
    assert_eq!(e.buffer().text(), "base");
}

#[test]
fn empty_read_adopts_settings_and_attached_filename_obeys_bar_syntax() {
    let mut e = editor(false);
    let effects = e.execute_ex("read ++editsource | write! copy");
    let [Effect::LoadFileConfigured { request, path, .. }] = &effects[..] else {
        panic!("{effects:?}")
    };
    assert_eq!(path, std::path::Path::new("source"));
    let effects = e.handle(Event::FileLoadedConfigured {
        request: *request,
        result: Ok(loaded("", options())),
        empty_buffer: true,
    });
    assert_eq!(e.buffer().text(), "base");
    assert!(
        matches!(&effects[..], [Effect::SaveFile {options: write, ..}] if write.format == options()),
        "{effects:?}"
    );
}

#[test]
fn normal_read_preserves_the_initial_empty_line() {
    for flag in ["", " ++edit"] {
        let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = e.execute_ex(&format!("read{flag} source"));
        let request = match &effects[..] {
            [Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. }] => {
                *request
            }
            _ => panic!("{effects:?}"),
        };
        e.handle(Event::FileLoadedConfigured {
            request,
            result: Ok(loaded("x\ny", options())),
            empty_buffer: false,
        });
        assert_eq!(e.buffer().text(), "\nx\ny");
        assert_eq!(e.cursor().0, 1);
    }
}

#[test]
fn shell_read_adopts_only_requested_tempfile_metadata() {
    use std::os::unix::process::ExitStatusExt;
    for temporary in [false, true] {
        for flag in ["", " ++edit"] {
            let mut e = editor(false);
            e.execute_ex(if temporary { "set stmp" } else { "set nostmp" });
            let effects = e.execute_ex(&format!("read{flag} !cat"));
            let effects = filter_protocol::complete(&mut e, effects);
            let [Effect::RunFilter { request, .. }] = &effects[..] else {
                panic!("{effects:?}")
            };
            e.handle(Event::FilterDone {
                request: *request,
                result: Ok(rv_engine::FilterResult {
                    no_eol: false,
                    status: std::process::ExitStatus::from_raw(0),
                    output: None,
                    file_options: Some(options()),
                }),
            });
            assert_eq!(
                e.file_options(),
                if temporary && !flag.is_empty() {
                    options()
                } else {
                    FileOptions::default()
                }
            );
            assert_eq!(e.buffer().text(), "base");
        }
    }
}

#[test]
fn leaving_a_pending_read_does_not_apply_late_file_options_to_its_buffer() {
    let mut e = editor(true);
    e.execute_ex("split");
    let effects = e.execute_ex("read ++edit ++ff=dos source");
    let [Effect::LoadFileConfigured { request, .. }] = &effects[..] else {
        panic!("{effects:?}");
    };
    e.focus_window(rv_engine::WindowFocus::Previous, None);
    e.handle(Event::FileReadInitialized {
        request: *request,
        format: FileFormat::Dos,
    });
    e.handle(Event::FileLoadedConfigured {
        request: *request,
        result: Ok(loaded("new", options())),
        empty_buffer: false,
    });
    assert_eq!(e.file_options(), FileOptions::default());
    assert_eq!(e.buffer().text(), "base");
}

#[test]
fn a_read_started_before_an_edit_cannot_adopt_options_or_insert_text() {
    let mut e = editor(true);
    let effects = e.execute_ex("read ++edit ++ff=dos source | set number");
    let [Effect::LoadFileConfigured { request, .. }] = &effects[..] else {
        panic!("{effects:?}");
    };
    e.shift_lines_ex(0, 0, false, 1).unwrap();
    let edited = e.buffer().text();
    e.handle(Event::FileReadInitialized {
        request: *request,
        format: FileFormat::Dos,
    });
    assert_eq!(e.file_options(), FileOptions::default());
    e.handle(Event::FileLoadedConfigured {
        request: *request,
        result: Ok(loaded("new", options())),
        empty_buffer: false,
    });
    assert_eq!(e.buffer().text(), edited);
    assert!(e.is_modified());
    assert_eq!(
        e.option("number"),
        Some(&rv_engine::OptionValue::Bool(false))
    );
    assert!(!e.command_is_pending());
}

#[test]
fn read_edit_preserves_a_format_change_on_either_side_of_initialization() {
    for change_first in [true, false] {
        let mut e = editor(true);
        let effects = e.execute_ex("read ++edit ++ff=dos source");
        let [Effect::LoadFileConfigured { request, .. }] = &effects[..] else {
            panic!("{effects:?}");
        };
        let set_mac = |e: &mut Editor| {
            e.set_option("fileformat", rv_engine::OptionValue::Str("mac".into()))
                .unwrap();
        };
        if change_first {
            set_mac(&mut e);
        }
        e.handle(Event::FileReadInitialized {
            request: *request,
            format: FileFormat::Dos,
        });
        if !change_first {
            assert_eq!(e.file_options().format, FileFormat::Dos);
            set_mac(&mut e);
        }
        e.handle(Event::FileLoadedConfigured {
            request: *request,
            result: Ok(loaded("new", options())),
            empty_buffer: false,
        });
        assert_eq!(e.file_options().format, FileFormat::Mac);
        assert_eq!(e.buffer().text(), "base");
    }
}

#[test]
fn pre_open_format_changes_are_owned_by_the_pending_read() {
    let mut e = editor(true);
    let effects = e.execute_ex("read ++edit source");
    let [Effect::LoadFileConfigured { request, .. }] = &effects[..] else {
        panic!()
    };
    e.handle(Event::FileLoadedConfigured {
        request: *request,
        result: Ok(loaded("", options())),
        empty_buffer: true,
    });
    let effects = e.execute_ex("read ++edit ++ff=dos missing");
    let [Effect::LoadFileConfigured { request, .. }] = &effects[..] else {
        panic!()
    };
    e.handle(Event::FileReadInitialized {
        request: *request,
        format: FileFormat::Dos,
    });
    e.handle(Event::FileLoaded {
        request: *request,
        result: Err(IoError("missing".into())),
    });
    e.handle(Event::FileReadInitialized {
        request: *request,
        format: FileFormat::Unix,
    });
    assert_eq!(
        e.file_options(),
        FileOptions {
            format: FileFormat::Dos,
            ..options()
        }
    );
    assert_eq!(
        e.file_state().unwrap().path,
        std::path::Path::new("current")
    );
    let effects = e.execute_ex("read source");
    let [Effect::LoadFile { request, .. }] = &effects[..] else {
        panic!()
    };
    e.handle(Event::FileReadInitialized {
        request: *request,
        format: FileFormat::Unix,
    });
    assert_eq!(e.file_options().format, FileFormat::Dos);
}

#[test]
fn undo_of_read_keeps_adopted_metadata_and_restores_the_saved_modified_state() {
    for named in [false, true] {
        for text in ["ASCII", ""] {
            let mut e = if named {
                editor(true)
            } else {
                Editor::default().with_ex_handler(Rc::new(rv_ex::Executor))
            };
            let original = e.buffer().text().to_owned();
            let effects = e.execute_ex("read ++edit source");
            let [Effect::LoadFileConfigured { request, .. }] = &effects[..] else {
                panic!("{effects:?}")
            };
            let adopted = FileOptions {
                format: FileFormat::Dos,
                ..FileOptions::default()
            };
            e.handle(Event::FileLoadedConfigured {
                request: *request,
                result: Ok(loaded(text, adopted.clone())),
                empty_buffer: text.is_empty(),
            });
            assert_eq!(
                e.is_modified(),
                !text.is_empty(),
                "named={named}, text={text:?}"
            );
            e.execute_ex("undo");
            assert_eq!(e.buffer().text(), original);
            assert_eq!(e.file_options(), adopted);
            assert!(!e.is_modified(), "named={named}, text={text:?}");
        }
    }
}

#[test]
fn shell_read_adoption_checkpoints_metadata_even_when_output_is_empty() {
    use std::os::unix::process::ExitStatusExt;
    for empty in [false, true] {
        let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = e.execute_ex("read ++edit !cat");
        let effects = filter_protocol::complete(&mut e, effects);
        let [Effect::RunFilter { request, .. }] = &effects[..] else {
            panic!("{effects:?}")
        };
        let adopted = FileOptions {
            format: FileFormat::Dos,
            ..FileOptions::default()
        };
        e.handle(Event::FilterDone {
            request: *request,
            result: Ok(rv_engine::FilterResult {
                no_eol: false,
                status: std::process::ExitStatus::from_raw(0),
                output: (!empty).then(|| "ASCII".into()),
                file_options: Some(adopted.clone()),
            }),
        });
        assert_eq!(e.is_modified(), !empty);
        e.execute_ex("undo");
        assert_eq!(e.buffer().text(), "");
        assert_eq!(e.file_options(), adopted);
        assert!(!e.is_modified());
    }
}
