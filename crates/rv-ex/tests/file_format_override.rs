#[path = "../../rv-engine/tests/support/filter_protocol.rs"]
mod filter_protocol;
use rv_core::FileFormat;
use rv_engine::{Editor, Effect};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::with_text("A\nB".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
#[test]
fn read_and_edit_own_the_temporary_file_format() {
    for verb in ["read", "edit"] {
        let mut e = editor();
        let effects = e.execute_ex(&format!("{verb} ++ff=dos other"));
        assert!(
            matches!(&effects[..], [Effect::LoadFileConfigured { options, .. }] if options.format == Some(FileFormat::Dos)),
            "{effects:?}"
        );
    }
}
#[test]
fn write_changes_the_request_format_without_changing_the_buffer_format() {
    let mut e = editor();
    let effects = e.execute_ex("write ++fileformat=mac output");
    assert!(
        matches!(&effects[..], [Effect::SaveFile { options, .. }] if options.format.format == FileFormat::Mac),
        "{effects:?}"
    );
    assert!(e.file_state().is_none());
}

#[test]
fn empty_file_format_overrides_restore_the_default_selection() {
    for command in [
        "edit ++ff= other",
        "edit ++ff=mac ++fileformat= other",
        "read ++fileformat= other",
        "read ++ff=mac ++ff= other",
    ] {
        let mut e = editor();
        let effects = e.execute_ex(command);
        assert!(
            matches!(effects.as_slice(), [Effect::LoadFile { .. }]),
            "{command}: {effects:?} {:?}",
            e.message()
        );
    }
    for command in [
        "write ++fileformat= output",
        "write ++fileformat=mac ++ff= output",
        "wq ++ff=dos ++fileformat= output",
    ] {
        let mut e = editor();
        let effects = e.execute_ex(command);
        assert!(
            matches!(&effects[..], [Effect::SaveFile { options, .. }] if options.format.format == FileFormat::Unix),
            "{command}: {effects:?} {:?}",
            e.message()
        );
    }
    for verb in ["read", "write"] {
        let mut e = editor();
        let effects = e.execute_ex(&format!("{verb} ++ff=mac ++ff= !cat"));
        let effects = filter_protocol::complete(&mut e, effects);
        assert!(
            matches!(&effects[..], [Effect::RunFilter { shell_io, .. }] if shell_io.file_options.format.is_none()),
            "{verb}: {effects:?} {:?}",
            e.message()
        );
    }
}

#[test]
fn file_format_override_can_follow_an_empty_value() {
    let mut e = editor();
    let effects = e.execute_ex("edit ++ff= ++fileformat=dos other");
    assert!(
        matches!(&effects[..], [Effect::LoadFileConfigured { options, .. }] if options.format == Some(FileFormat::Dos)),
        "{effects:?} {:?}",
        e.message()
    );
}
#[test]
fn shell_requests_own_format_and_filter_script_keeps_its_prefix() {
    for command in [
        "read ++ff=dos !cat",
        "read! ++ff=dos cat",
        "write ++ff=dos !cat",
    ] {
        let mut e = editor();
        let effects = e.execute_ex(command);
        let effects = filter_protocol::complete(&mut e, effects);
        assert!(
            matches!(&effects[..], [Effect::RunFilter { shell_io, .. }] if shell_io.file_options.format == Some(FileFormat::Dos)),
            "{effects:?}"
        );
    }
    let mut e = editor();
    let effects = e.execute_ex("%!++ff=dos cat");
    let effects = filter_protocol::complete(&mut e, effects);
    assert!(
        matches!(&effects[..], [Effect::RunFilter { command, shell_io, .. }] if command == "++ff=dos cat" && shell_io.file_options.format.is_none()),
        "{effects:?}"
    );
}

#[test]
fn a_resolved_filename_retains_the_override_and_a_save_keeps_buffer_options() {
    use rv_engine::{Event, ResolvedFilename};
    let mut e = editor();
    let effects = e.execute_ex("write origin");
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = &effects[..]
    else {
        panic!("{effects:?}")
    };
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
    let effects = e.execute_ex("write ++ff=dos ++fileformat=mac %:.copy");
    let [Effect::ModifyFilename { request, .. }] = &effects[..] else {
        panic!("{effects:?}")
    };
    let effects = e.handle(Event::FilenameResolved {
        request: *request,
        result: Ok(ResolvedFilename {
            value: "origin".into(),
            absolute: "/tmp/origin".into(),
        }),
    });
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
    assert_eq!(options.format.format, FileFormat::Mac);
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
    assert_eq!(e.file_state().unwrap().options.format, FileFormat::Unix);
}
#[test]
fn invalid_file_formats_do_not_submit_file_or_shell_effects() {
    for command in [
        "read ++ff=other source",
        "edit ++ff=dosx source",
        "write ++ff=dos ++ff=UNIX !cat",
    ] {
        let mut e = editor();
        assert!(e.execute_ex(command).is_empty());
        assert!(e.message().is_some());
        assert_eq!(e.buffer().text(), "A\nB");
    }
}

#[test]
fn a_read_override_does_not_leak_into_the_bar_continuation() {
    let mut e = editor();
    let effects = e.execute_ex("read ++ff=dos source | write output");
    let [
        Effect::LoadFileConfigured {
            request, options, ..
        },
    ] = &effects[..]
    else {
        panic!("{effects:?}")
    };
    assert_eq!(options.format, Some(FileFormat::Dos));
    let effects = e.handle(rv_engine::Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            recovery: None,
            text: "X".into(),
            options: rv_core::FileOptions {
                format: FileFormat::Dos,
                ..Default::default()
            },
            roundtrip_warning: false,
            meta: Some(rv_core::FileMeta {
                modified: None,
                len: 3,
            }),
        }),
    });
    assert!(
        matches!(&effects[..], [Effect::SaveFile { options, .. }] if options.format.format == FileFormat::Unix),
        "{effects:?}"
    );
}

#[test]
fn a_missing_read_source_stops_the_bar_continuation() {
    let mut e = editor();
    let effects = e.execute_ex("read ++ff=dos source | write output");
    let [Effect::LoadFileConfigured { request, .. }] = &effects[..] else {
        panic!("{effects:?}")
    };
    let effects = e.handle(rv_engine::Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            recovery: None,
            text: "X".into(),
            options: rv_core::FileOptions {
                format: FileFormat::Dos,
                ..Default::default()
            },
            roundtrip_warning: false,
            meta: None,
        }),
    });
    assert!(effects.is_empty());
    assert_eq!(e.buffer().text(), "A\nB");
    assert_eq!(e.message(), Some("E484: Can't open file source"));
}
