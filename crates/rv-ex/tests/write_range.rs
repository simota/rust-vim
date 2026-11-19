use rv_core::{FileMeta, FileOptions, Loaded, SavedMeta};
use rv_engine::{Editor, Effect, Event, Key};
use std::rc::Rc;
fn editor() -> Editor {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = e.open_file("file".into());
    let Effect::LoadFile { request, .. } = effects[0] else {
        panic!()
    };
    e.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            text: "a\nb\nc".into(),
            options: FileOptions {
                endofline: false,
                ..FileOptions::default()
            },
            meta: Some(FileMeta {
                modified: None,
                len: 5,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    for k in [Key::Char('i'), Key::Char('X'), Key::Escape] {
        e.handle(Event::Key(k));
    }
    e
}
#[test]
fn partial_save_keeps_dirty_and_updates_metadata_after_forced_overwrite() {
    let mut e = editor();
    assert!(e.execute_ex("2w").is_empty());
    assert!(e.message().is_some());
    let effects = e.execute_ex("2w! | q");
    let [
        Effect::SaveFile {
            request,
            snapshot,
            options,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(snapshot.text(), "b");
    assert_eq!(snapshot.version(), e.buffer().version());
    assert!(options.format.endofline);
    let result = e.handle(Event::FileSaved {
        request: *request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            version: snapshot.version(),
            meta: FileMeta {
                modified: None,
                len: 2,
            },
        }),
    });
    assert!(result.is_empty());
    assert!(e.is_modified());
    assert_eq!(e.file_state().unwrap().meta.as_ref().unwrap().len, 2);
    assert!(!e.file_state().unwrap().options.endofline);
}
#[test]
fn explicit_whole_range_clears_dirty_and_partial_final_line_keeps_missing_lf() {
    for (command, text, eol, dirty) in [
        ("1,$w", "Xa\nb\nc", false, false),
        ("3w copy", "c", false, true),
        ("1,2w copy", "Xa\nb", true, true),
    ] {
        let mut e = editor();
        let effects = e.execute_ex(command);
        let [
            Effect::SaveFile {
                request,
                snapshot,
                options,
                ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}")
        };
        assert_eq!(snapshot.text(), text);
        assert_eq!(options.format.endofline, eol);
        e.handle(Event::FileSaved {
            request: *request,
            result: Ok(SavedMeta {
                report: None,
                new_file: false,
                version: snapshot.version(),
                meta: FileMeta {
                    modified: None,
                    len: 9,
                },
            }),
        });
        assert_eq!(e.is_modified(), dirty);
    }
}

#[test]
fn writing_sets_operation_marks_to_the_selected_line_range() {
    let mut e = editor();
    assert!(!e.execute_ex("2,3w copy").is_empty());
    assert_eq!(e.mark('['), Some(rv_core::Pos { line: 1, byte: 0 }));
    assert_eq!(e.mark(']'), Some(rv_core::Pos { line: 2, byte: 0 }));
}

#[test]
fn partial_write_quit_waits_for_matching_success_and_preserves_dirty_state() {
    for failure in [0, 1, 2] {
        let mut e = editor();
        let effects = e.execute_ex("2wq! %");
        let [
            Effect::SaveFile {
                request, snapshot, ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}")
        };
        assert_eq!(snapshot.text(), "b");
        let version = snapshot.version();
        let result = if failure == 1 {
            Err(rv_core::IoError("disk full".into()))
        } else {
            Ok(SavedMeta {
                report: None,
                new_file: false,
                version: version + u64::from(failure == 2),
                meta: FileMeta {
                    modified: None,
                    len: 2,
                },
            })
        };
        let completion = e.handle(Event::FileSaved {
            request: *request,
            result,
        });
        assert_eq!(
            completion,
            if failure == 0 {
                vec![Effect::Quit]
            } else {
                vec![]
            }
        );
        assert!(e.is_modified());
        assert_eq!(
            e.file_state().unwrap().meta.as_ref().unwrap().len,
            if failure == 0 { 2 } else { 5 }
        );
        assert!(
            e.handle(Event::FileSaved {
                request: *request,
                result: Ok(SavedMeta {
                    report: None,
                    new_file: false,
                    version,
                    meta: FileMeta {
                        modified: None,
                        len: 2
                    }
                })
            })
            .is_empty()
        );
    }
}

#[test]
fn write_quit_to_another_file_requires_force_to_discard_changes() {
    for (force, command) in [
        (false, "2wq copy"),
        (true, "2wq! copy"),
        (false, "wq copy"),
        (true, "wq! copy"),
    ] {
        let mut e = editor();
        let effects = e.execute_ex(command);
        let [
            Effect::SaveFile {
                request, snapshot, ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}")
        };
        let result = e.handle(Event::FileSaved {
            request: *request,
            result: Ok(SavedMeta {
                report: None,
                new_file: false,
                version: snapshot.version(),
                meta: FileMeta {
                    modified: None,
                    len: 2,
                },
            }),
        });
        assert_eq!(result, if force { vec![Effect::Quit] } else { vec![] });
        assert!(e.is_modified());
        assert_eq!(e.file_state().unwrap().meta.as_ref().unwrap().len, 5);
    }
}

#[test]
fn append_to_current_file_keeps_modified_and_updates_metadata() {
    for (command, text) in [("w >>", "Xa\nb\nc"), ("2w >>file", "b")] {
        let mut e = editor();
        let effects = e.execute_ex(command);
        let [
            Effect::SaveFile {
                request,
                snapshot,
                path,
                ..
            },
        ] = effects.as_slice()
        else {
            panic!("{command}: {effects:?} {:?}", e.message());
        };
        assert_eq!(path, std::path::Path::new("file"));
        assert_eq!(snapshot.text(), text);
        e.handle(Event::FileSaved {
            request: *request,
            result: Ok(SavedMeta {
                report: Some(rv_core::WriteReport {
                    bytes: text.len() as u64,
                    conversion: rv_core::WriteConversion::Unchanged,
                }),
                version: snapshot.version(),
                new_file: false,
                meta: FileMeta {
                    len: 20,
                    modified: None,
                },
            }),
        });
        assert!(e.is_modified());
        assert_eq!(e.file_state().unwrap().meta.as_ref().unwrap().len, 20);
        assert!(e.message().unwrap().ends_with("appended"));
    }
}

#[test]
fn append_accepts_write_overrides_and_wq_treats_arrows_as_filename() {
    for (command, path, format, append) in [
        ("w ++ff=dos >> out", "out", rv_core::FileFormat::Dos, true),
        ("wq >> out", ">> out", rv_core::FileFormat::Unix, false),
        (r"w \>\>out", ">>out", rv_core::FileFormat::Unix, false),
    ] {
        let mut e = editor();
        let effects = e.execute_ex(command);
        let [
            Effect::SaveFile {
                path: actual,
                options,
                ..
            },
        ] = effects.as_slice()
        else {
            panic!("{command}: {effects:?} {:?}", e.message());
        };
        assert_eq!(actual, std::path::Path::new(path));
        assert_eq!(options.format.format, format);
        assert_eq!(options.append, append);
    }
}

#[test]
fn append_to_a_raw_filename_does_not_name_an_unnamed_buffer() {
    use std::os::unix::ffi::OsStrExt;

    let mut e = Editor::with_text("text".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = e.execute_ex_text(&rv_core::ByteText::from_bytes(b"w! >> out\xff"));
    let [Effect::SaveFile { path, options, .. }] = effects.as_slice() else {
        panic!("{effects:?}: {:?}", e.message());
    };
    assert_eq!(path.as_os_str().as_bytes(), b"out\xff");
    assert!(options.append && options.force);
    assert!(e.ex_filename('%').is_none());
    assert_eq!(
        e.ex_filename('#').unwrap().as_os_str().as_bytes(),
        b"out\xff"
    );
}
