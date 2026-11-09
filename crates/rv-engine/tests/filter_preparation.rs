use rv_engine::{Editor, Effect, OptionValue};
#[test]
fn readonly_filter_prepares_input_before_requesting_the_warning() {
    let mut editor = Editor::with_text("abcdef\nnext\nlast".into());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    let effects = editor.execute_filter_os("cat".as_ref(), 0..1).unwrap();
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::WarnReadonly { .. })),
        "{effects:?}"
    );
    assert_eq!(editor.buffer().undo_sequence(), 0);
    assert_eq!(editor.message(), None);
}

use rv_core::{FileOptions, Loaded, Pos};
use rv_engine::{Event, FileIoOptions, FilterResult, RequestId, ShellIoMode};
use std::os::unix::process::ExitStatusExt;
fn editor() -> Editor {
    let mut e = Editor::with_text("abcdef\nnext\nlast".into());
    e.set_option("ro", OptionValue::Bool(true)).unwrap();
    e
}
fn request(effects: &[Effect]) -> RequestId {
    let [Effect::PrepareFilter { request, .. }] = effects else {
        panic!("{effects:?}")
    };
    *request
}
fn prepared(e: &mut Editor, request: RequestId) -> RequestId {
    let effects = e.handle(Event::FilterPrepared {
        request,
        result: Ok(()),
    });
    let [Effect::WarnReadonly { request }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    *request
}
fn other_file(e: &mut Editor) {
    let effects = e.open_file("other".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            readonly: false,
            text: "other text".into(),
            options: FileOptions::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
}
fn bad_result() -> Result<FilterResult, rv_core::IoError> {
    Ok(FilterResult {
        no_eol: false,
        status: std::process::ExitStatus::from_raw(0),
        output: Some("bad".into()),
        file_options: None,
    })
}
#[test]
fn failed_preparation_leaves_no_undo_or_consumed_warning_and_can_be_retried() {
    for (mode, lines) in [(ShellIoMode::Replace, 0..1), (ShellIoMode::Read, 0..0)] {
        let mut e = editor();
        let effects = e
            .execute_shell_io_os("cat".as_ref(), lines.clone(), mode, None)
            .unwrap();
        let id = request(&effects);
        let effects = e.handle(Event::FilterPrepared {
            request: id,
            result: Err(rv_engine::FilterPreparationError {
                error: rv_core::IoError("E482: Can't create file input".into()),
                input_attempted: true,
            }),
        });
        assert!(!effects.iter().any(|effect| matches!(
            effect,
            Effect::WarnReadonly { .. } | Effect::RunFilter { .. }
        )));
        assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
        assert_eq!(e.buffer().undo_sequence(), 0);
        assert!(!e.is_modified());
        assert!(!e.command_is_pending());
        if mode == ShellIoMode::Replace {
            assert_eq!(e.buffer().mark(']'), Some(Pos { line: 0, byte: 0 }));
        }
        assert!(
            e.handle(Event::FilterPrepared {
                request: id,
                result: Ok(())
            })
            .is_empty()
        );
        let again = e
            .execute_shell_io_os("cat".as_ref(), lines, mode, None)
            .unwrap();
        let next = request(&again);
        assert_ne!(next, id);
        prepared(&mut e, next);
        assert_eq!(e.buffer().undo_sequence(), 0);
    }
}
#[test]
fn out_of_order_results_and_duplicate_preparations_cannot_apply_the_filter() {
    let mut e = editor();
    let effects = e.execute_filter_os("cat".as_ref(), 0..1).unwrap();
    let id = request(&effects);
    assert!(
        e.handle(Event::FilterDone {
            request: id,
            result: bad_result()
        })
        .is_empty()
    );
    assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
    assert_eq!(e.buffer().undo_sequence(), 0);
    assert!(
        e.handle(Event::FilterPrepared {
            request: RequestId(id.0 + 100),
            result: Ok(())
        })
        .is_empty()
    );
    let warning = prepared(&mut e, id);
    assert!(
        e.handle(Event::FilterPrepared {
            request: id,
            result: Ok(())
        })
        .is_empty()
    );
    assert!(
        e.handle(Event::FilterDone {
            request: id,
            result: bad_result()
        })
        .is_empty()
    );
    assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
    assert_eq!(e.buffer().undo_sequence(), 0);
    let effects = e.handle(Event::ReadonlyWarningDone {
        request: warning,
        interrupted: true,
    });
    assert!(matches!(effects.as_slice(), [Effect::RunFilter { request, .. }] if *request==id));
    assert_eq!(e.buffer().undo_sequence(), 1);
}
#[test]
fn a_stale_preparation_cancels_without_warning_or_undo() {
    let mut e = editor();
    let effects = e.execute_filter_os("cat".as_ref(), 0..1).unwrap();
    let id = request(&effects);
    other_file(&mut e);
    let effects = e.handle(Event::FilterPrepared {
        request: id,
        result: Ok(()),
    });
    assert!(!effects.iter().any(|effect| matches!(
        effect,
        Effect::WarnReadonly { .. } | Effect::RunFilter { .. }
    )));
    assert_eq!(e.buffer().text(), "other text");
    assert_eq!(e.buffer().undo_sequence(), 0);
    assert!(!e.command_is_pending());
}
#[test]
fn a_stale_warning_releases_the_prepared_filter_without_running_it() {
    let mut e = editor();
    let effects = e.execute_filter_os("cat".as_ref(), 0..1).unwrap();
    let id = request(&effects);
    let warning = prepared(&mut e, id);
    other_file(&mut e);
    let effects = e.handle(Event::ReadonlyWarningDone {
        request: warning,
        interrupted: false,
    });
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::RunFilter { .. }))
    );
    assert_eq!(e.buffer().text(), "other text");
    assert_eq!(e.buffer().undo_sequence(), 0);
    assert!(!e.command_is_pending());
}
#[test]
fn read_options_survive_both_preparation_and_warning() {
    let mut e = editor();
    let effects = e
        .execute_shell_io_os_configured(
            "printf X".as_ref(),
            0..0,
            ShellIoMode::Read,
            None,
            FileIoOptions {
                binary: Some(true),
                read_edit: true,
                ..Default::default()
            },
        )
        .unwrap();
    let id = request(&effects);
    let [Effect::PrepareFilter { filter, .. }] = effects.as_slice() else {
        unreachable!()
    };
    assert!(
        matches!(filter.as_ref(), Effect::RunFilter { shell_io, .. } if shell_io.file_options.binary==Some(true) && shell_io.file_options.read_edit)
    );
    let warning = prepared(&mut e, id);
    let effects = e.handle(Event::ReadonlyWarningDone {
        request: warning,
        interrupted: false,
    });
    assert!(
        matches!(effects.as_slice(), [Effect::RunFilter { shell_io, .. }] if shell_io.file_options.binary==Some(true) && shell_io.file_options.read_edit)
    );
    assert_eq!(e.buffer().undo_sequence(), 1);
}

#[test]
fn interrupt_during_preparation_cancels_the_request_before_any_warning_or_undo() {
    let mut e = editor();
    let effects = e.execute_filter_os("cat".as_ref(), 0..1).unwrap();
    let id = request(&effects);
    e.handle(Event::Key(rv_engine::Key::Char('\x03')));
    assert!(!e.command_is_pending());
    assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
    assert_eq!(e.buffer().undo_sequence(), 0);
    assert!(
        e.handle(Event::FilterPrepared {
            request: id,
            result: Ok(())
        })
        .is_empty()
    );
    let effects = e.execute_filter_os("cat".as_ref(), 0..1).unwrap();
    let next = request(&effects);
    prepared(&mut e, next);
}

#[test]
fn turning_readonly_off_during_preparation_still_reserves_the_empty_read_undo() {
    let mut e = editor();
    let effects = e
        .execute_shell_io_os("true".as_ref(), 0..0, ShellIoMode::Read, None)
        .unwrap();
    let id = request(&effects);
    e.set_option("ro", OptionValue::Bool(false)).unwrap();
    let effects = e.handle(Event::FilterPrepared {
        request: id,
        result: Ok(()),
    });
    assert!(matches!(effects.as_slice(), [Effect::RunFilter { request, .. }] if *request == id));
    assert_eq!(e.buffer().undo_sequence(), 1);
    assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
    e.handle(Event::FilterDone {
        request: id,
        result: Ok(FilterResult {
            no_eol: false,
            status: std::process::ExitStatus::from_raw(0),
            output: None,
            file_options: None,
        }),
    });
    assert_eq!(e.buffer().undo_sequence(), 1);
    assert!(!e.command_is_pending());
}
