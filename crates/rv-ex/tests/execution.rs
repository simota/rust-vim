#[path = "../../rv-engine/tests/support/filter_protocol.rs"]
mod filter_protocol;
use std::rc::Rc;

use rv_core::{FileMeta, FileOptions, IoError, Loaded, RecoveryInfo, SavedMeta};
use rv_engine::{Editor, Effect, Event, Key, Register, RegisterKind, RegisterName, RequestId};
use rv_ex::Executor;

fn editor() -> Editor {
    let mut editor = Editor::with_text("abc".into()).with_ex_handler(Rc::new(Executor));
    keys(&mut editor, "iX\x1b");
    editor
}
fn keys(editor: &mut Editor, input: &str) -> Vec<Effect> {
    let mut effects = Vec::new();
    for c in input.chars() {
        effects.extend(editor.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        })));
    }
    effects
}
fn request(effects: &[Effect], path: &str, force: bool) -> (RequestId, u64) {
    let [
        Effect::SaveFile {
            request,
            snapshot,
            path: actual,
            options,
        },
    ] = effects
    else {
        panic!("{effects:?}")
    };
    assert_eq!(actual.to_str(), Some(path));
    assert_eq!(snapshot.text(), "Xabc");
    assert_eq!(options.force, force);
    (*request, snapshot.version())
}
fn saved(request: RequestId, version: u64) -> Event {
    Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            version,
            meta: FileMeta {
                modified: None,
                len: 5,
            },
        }),
    }
}

#[test]
fn full_and_abbreviated_write_commands_keep_force_and_wait_before_quitting() {
    for (command, force, quit) in [
        ("w file", false, false),
        ("wri! file", true, false),
        ("write file", false, false),
        ("wq file", false, true),
        ("wq! file", true, true),
    ] {
        let mut editor = editor();
        let effects = keys(&mut editor, &format!(":{command}\r"));
        let (id, version) = request(&effects, "file", force);
        assert!(editor.is_modified());
        let result = editor.handle(saved(id, version));
        assert_eq!(result, if quit { vec![Effect::Quit] } else { vec![] });
        assert!(!editor.is_modified());
    }
}

#[test]
fn write_bar_quit_runs_after_success_but_not_after_failure() {
    for success in [false, true] {
        let mut editor = editor();
        let effects = keys(&mut editor, ":write file | quit\r");
        let (id, version) = request(&effects, "file", false);
        let event = if success {
            saved(id, version)
        } else {
            Event::FileSaved {
                request: id,
                result: Err(IoError("disk full".into())),
            }
        };
        assert_eq!(
            editor.handle(event),
            if success { vec![Effect::Quit] } else { vec![] }
        );
        assert_eq!(editor.is_modified(), !success);
    }
}

#[test]
fn save_commits_its_snapshot_but_cancels_the_ex_tail_after_leaving_its_view() {
    for command in ["write", "wq", "wall"] {
        for close_owner in [false, true] {
            let mut e = named_modified_editor();
            let owner = e.active_window_id();
            let save = keys(&mut e, &format!(":{command} | delete\r"));
            let (id, version) = request(&save, "source", false);
            let sibling = e
                .split_window(rv_engine::SplitDirection::Horizontal, None)
                .unwrap();
            if close_owner {
                e.focus_window(rv_engine::WindowFocus::Previous, None);
                e.close_window(false).unwrap();
            }
            assert_eq!(e.active_window_id(), sibling);
            assert!(e.handle(saved(id, version)).is_empty());
            assert_eq!(e.buffer().text(), "Xabc", "{command}, closed={close_owner}");
            assert!(!e.is_modified());
            assert_eq!(e.window(owner).is_none(), close_owner || command == "wq");
            assert!(!e.command_is_pending());
        }
    }
}

#[test]
fn an_unknown_later_command_does_not_undo_the_completed_write() {
    let mut editor = editor();
    let effects = keys(&mut editor, ":write file | unsupported\r");
    let (id, version) = request(&effects, "file", false);
    assert!(editor.handle(saved(id, version)).is_empty());
    assert!(!editor.is_modified());
    assert!(editor.message().is_some());
    assert_eq!(keys(&mut editor, ":quit\r"), vec![Effect::Quit]);
}

#[test]
fn quit_reports_invalid_counts_and_trailing_characters_before_discarding() {
    for (command, diagnostic) in [
        ("q! 1extra", "E488: Trailing characters: extra"),
        ("q! -1", "E488: Trailing characters: -1"),
        ("q! 0extra", "E939: Positive count required"),
        ("q! e\\\\|x", "E488: Trailing characters: e\\|x"),
        ("2q! 0", "E16: Invalid range"),
    ] {
        let mut e = editor();
        assert!(keys(&mut e, &format!(":{command} | set nu\r")).is_empty());
        assert_eq!(e.message(), Some(diagnostic), "{command}");
        assert!(e.is_modified());
        assert_eq!(e.option("nu"), Some(&rv_engine::OptionValue::Bool(false)));
    }
    let mut e = editor();
    assert_eq!(e.execute_ex("quit! \x16|x | set nu"), [Effect::Quit]);
}

#[test]
fn quit_reverse_ranges_use_window_addresses_and_distinguish_input_sources() {
    let mut e = editor();
    assert!(e.execute_script_ex("1,0quit! | set nu").is_empty());
    assert_eq!(
        e.message(),
        Some("E493: Backwards range given: 1,0quit! | set nu")
    );
    assert_eq!(e.execute_ex("silent 1,0quit!"), [Effect::Quit]);

    let mut e = editor();
    assert!(keys(&mut e, ":1,0quit! | set nu\r").is_empty());
    assert!(e.range_confirmation_lines().is_some());
    assert!(keys(&mut e, "n").is_empty());
    assert!(e.is_modified());
    assert_eq!(e.option("nu"), Some(&rv_engine::OptionValue::Bool(false)));
    assert!(keys(&mut e, ":1,0quit! | set nu\r").is_empty());
    assert_eq!(keys(&mut e, "y"), [Effect::Quit]);
}

#[test]
fn repeated_writes_keep_the_original_name_and_resume_the_final_quit() {
    let mut editor = editor();
    let effects = keys(&mut editor, ":write one | write two | quit\r");
    let (first, version) = request(&effects, "one", false);
    let effects = editor.handle(saved(first, version));
    let (second, version) = request(&effects, "two", false);
    assert_ne!(first, second);
    assert_eq!(editor.handle(saved(second, version)), vec![Effect::Quit]);
    assert_eq!(editor.file_state().unwrap().path.to_str(), Some("one"));
}

#[test]
fn escaped_filename_bytes_are_passed_to_the_file_api_without_trimming() {
    for (argument, path) in [
        (r"a\|b", "a|b"),
        ("name\\ ", "name "),
        (r"\%", "%"),
        (r"日\ 本", "日 本"),
    ] {
        let mut editor = editor();
        let effects = keys(&mut editor, &format!(":write {argument}\r"));
        request(&effects, path, false);
    }
}

#[test]
fn current_and_alternate_filename_expansion_preserve_the_requested_target() {
    let mut editor = editor();
    let effects = keys(&mut editor, ":write original\r");
    let (id, version) = request(&effects, "original", false);
    editor.handle(saved(id, version));
    let effects = keys(&mut editor, ":write %.copy\r");
    let (id, version) = request(&effects, "original.copy", false);
    editor.handle(saved(id, version));
    let effects = keys(&mut editor, ":write #\r");
    let (id, version) = request(&effects, "original.copy", false);
    editor.handle(saved(id, version));
    let effects = keys(&mut editor, ":write %\r");
    request(&effects, "original", false);
}

#[test]
fn invalid_arguments_and_unimplemented_file_forms_do_not_emit_a_save_or_quit() {
    // 実装済みになった同じ入力も、保存内容と完了状態まで検証する。
    let mut supported = editor();
    let effects = keys(&mut supported, ":1write file\r");
    let (id, version) = request(&effects, "file", false);
    assert!(supported.handle(saved(id, version)).is_empty());
    assert!(!supported.is_modified());
    let effects = keys(&mut supported, ":write !cat\r");
    let effects = filter_protocol::complete(&mut supported, effects);
    let [
        Effect::RunFilter {
            request,
            mode: rv_engine::ShellIoMode::Write,
            lines,
            snapshot,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(lines, &(0..1));
    assert_eq!(snapshot.text(), "Xabc");
    let sequence = supported.buffer().undo_sequence();
    assert!(
        supported
            .handle(Event::FilterDone {
                request: *request,
                result: Ok(rv_engine::FilterResult {
                    no_eol: false,
                    file_options: None,
                    status: {
                        use std::os::unix::process::ExitStatusExt;
                        std::process::ExitStatus::from_raw(0)
                    },
                    output: None
                })
            })
            .is_empty()
    );
    assert_eq!(supported.buffer().text(), "Xabc");
    assert_eq!(supported.buffer().undo_sequence(), sequence);
    assert!(!supported.is_modified());
    let mut dirty = editor();
    let sequence = dirty.buffer().undo_sequence();
    assert!(dirty.is_modified());
    let effects = keys(&mut dirty, ":write !cat\r");
    let effects = filter_protocol::complete(&mut dirty, effects);
    let [
        Effect::RunFilter {
            request,
            mode: rv_engine::ShellIoMode::Write,
            snapshot,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(snapshot.text(), "Xabc");
    assert!(
        dirty
            .handle(Event::FilterDone {
                request: *request,
                result: Ok(rv_engine::FilterResult {
                    no_eol: false,
                    file_options: None,
                    status: {
                        use std::os::unix::process::ExitStatusExt;
                        std::process::ExitStatus::from_raw(0)
                    },
                    output: None
                })
            })
            .is_empty()
    );
    assert_eq!(dirty.buffer().text(), "Xabc");
    assert_eq!(dirty.buffer().undo_sequence(), sequence);
    assert!(dirty.is_modified());
    for succeeds in [true, false] {
        let mut configured = editor();
        let sequence = configured.buffer().undo_sequence();
        assert!(configured.is_modified());
        let effects = keys(&mut configured, ":write ++enc=utf-8 file\r");
        let (id, version) = self::request(&effects, "file", false);
        let [
            Effect::SaveFile {
                options, snapshot, ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}")
        };
        assert_eq!(options.format.encoding, rv_core::Encoding::Utf8);
        assert_eq!(snapshot.text(), "Xabc");
        assert!(configured.is_modified());
        let event = if succeeds {
            saved(id, version)
        } else {
            Event::FileSaved {
                request: id,
                result: Err(IoError("failed".into())),
            }
        };
        assert!(configured.handle(event).is_empty());
        assert_eq!(configured.buffer().text(), "Xabc");
        assert_eq!(configured.buffer().undo_sequence(), sequence);
        assert_eq!(configured.is_modified(), !succeeds);
    }
    let mut appending = editor();
    let effects = keys(&mut appending, ":write >>file\r");
    let (id, version) = self::request(&effects, "file", false);
    assert!(matches!(
        effects.as_slice(),
        [Effect::SaveFile { options, .. }] if options.append
    ));
    assert!(appending.handle(saved(id, version)).is_empty());
    assert!(appending.is_modified());

    for command in ["quit! extra", "%quit!", "write >file", "write %:p"] {
        let mut editor = editor();
        assert!(
            keys(&mut editor, &format!(":{command}\r")).is_empty(),
            "{command}"
        );
        assert!(editor.message().is_some(), "{command}");
        assert!(editor.is_modified());
    }
}

#[test]
fn parser_errors_discard_the_generated_tail_and_comments_can_succeed() {
    for (command, expected) in [("unsupported", "Xabc"), ("\" comment", "QXabc")] {
        let mut editor = editor();
        editor.set_register(
            RegisterName::new('a').unwrap(),
            Register {
                text: format!(":{command}\riQ\x1b").into(),
                kind: RegisterKind::Charwise,
            },
        );
        keys(&mut editor, "@a");
        assert_eq!(editor.buffer().text(), expected);
    }
}

#[test]
fn macro_and_async_ex_continuation_do_not_replace_the_last_typed_command() {
    let mut editor = editor();
    keys(&mut editor, ":\" typed\r");
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: ":write file|quit\r".into(),
            kind: RegisterKind::Charwise,
        },
    );
    let effects = keys(&mut editor, "@a");
    let (id, version) = request(&effects, "file", false);
    assert_eq!(editor.handle(saved(id, version)), vec![Effect::Quit]);
    assert_eq!(
        editor
            .register(RegisterName::new(':').unwrap())
            .unwrap()
            .text
            .as_str(),
        "\" typed"
    );
}

#[test]
fn recover_uses_the_original_recovery_state_before_running_the_tail() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    let Effect::LoadFile { request, .. } = editor.open_file("file".into()).remove(0) else {
        panic!()
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            text: "abc".into(),
            options: FileOptions::default(),
            roundtrip_warning: false,
            meta: None,
            recovery: Some(RecoveryInfo {
                backup: "backup".into(),
                expected: FileMeta {
                    modified: None,
                    len: 3,
                },
            }),
        }),
    });
    let effects = keys(&mut editor, ":rec | quit\r");
    let [
        Effect::RecoverFile {
            request, version, ..
        },
    ] = effects.as_slice()
    else {
        panic!()
    };
    assert_eq!(editor.handle(saved(*request, *version)), vec![Effect::Quit]);
    assert!(editor.file_state().unwrap().recovery.is_none());
}

fn named_modified_editor() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    let effects = editor.open_file("source".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            readonly: false,
            recovery: None,
            text: "abc".into(),
            options: FileOptions::default(),
            roundtrip_warning: false,
            meta: Some(FileMeta {
                modified: None,
                len: 4,
            }),
        }),
    });
    keys(&mut editor, "iX\x1b");
    editor
}

#[test]
fn silent_buffer_switch_and_quit_preserve_refusals_and_allow_force() {
    for command in ["enew", "quit"] {
        let mut editor = named_modified_editor();
        assert!(
            editor
                .execute_ex(&format!("silent {command} | set number"))
                .is_empty()
        );
        assert_eq!(
            editor.message(),
            Some("E37: No write since last change (add ! to override)")
        );
        assert_eq!(
            editor.option("number"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
        assert!(
            editor
                .execute_ex(&format!("silent! {command} | set number"))
                .is_empty()
        );
        assert_eq!(editor.message(), None);
        assert_eq!(
            editor.option("number"),
            Some(&rv_engine::OptionValue::Bool(true))
        );
        let effects = editor.execute_ex(&format!("silent {command}!"));
        if command == "quit" {
            assert_eq!(effects, vec![Effect::Quit]);
        } else {
            assert!(effects.is_empty());
            assert!(editor.buffer().is_empty_buffer());
        }
    }
}

#[test]
fn silent_quit_waits_for_a_successful_autowrite() {
    let mut editor = named_modified_editor();
    let effects = editor.execute_ex("set awa | silent! quit | set number");
    let (id, _) = request(&effects, "source", false);
    assert!(
        editor
            .handle(Event::FileSaved {
                request: id,
                result: Err(rv_core::IoError("write failed".into())),
            })
            .is_empty()
    );
    assert!(editor.is_modified());
    assert_eq!(editor.message(), None);
    assert_eq!(
        editor.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
}
#[test]
fn silent_edit_loads_the_file_and_runs_its_line_address_without_a_report() {
    for modifier in ["silent", "silent!"] {
        let mut e = named_modified_editor();
        let effects = e.execute_ex(&format!("{modifier} edit! +2 next | set number"));
        let [Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. }] =
            effects.as_slice()
        else {
            panic!("{effects:?} {:?}", e.message());
        };
        e.handle(Event::FileLoaded {
            request: *request,
            result: Ok(Loaded {
                readonly: false,
                recovery: None,
                text: "first\nsecond".into(),
                options: FileOptions::default(),
                roundtrip_warning: false,
                meta: None,
            }),
        });
        assert_eq!(e.buffer().text(), "first\nsecond");
        assert_eq!(e.cursor().0, 1);
        assert_eq!(
            e.option("number"),
            Some(&rv_engine::OptionValue::Bool(true))
        );
        assert_eq!(e.message(), None);
    }
}

#[test]
fn silent_edit_refusal_only_continues_after_the_bang_modifier() {
    for (modifier, continues) in [("silent", false), ("silent!", true)] {
        let mut e = named_modified_editor();
        assert!(
            e.execute_ex(&format!("{modifier} edit next | set number"))
                .is_empty()
        );
        assert_eq!(e.buffer().text(), "Xabc");
        assert_eq!(
            e.option("number"),
            Some(&rv_engine::OptionValue::Bool(continues))
        );
        assert_eq!(
            e.message(),
            (!continues).then_some("E37: No write since last change (add ! to override)")
        );
    }
}

#[test]
fn silent_edit_load_failure_skips_the_file_suffix_and_only_bang_runs_the_tail() {
    for (modifier, continues) in [("silent", false), ("silent!", true)] {
        let mut e = named_modified_editor();
        let effects = e.execute_ex(&format!(
            r"{modifier} edit! +set\ number next | set ignorecase"
        ));
        let [Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. }] =
            effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        e.handle(Event::FileLoaded {
            request: *request,
            result: Err(rv_core::IoError("load failed".into())),
        });
        assert_eq!(e.buffer().text(), "Xabc");
        assert_eq!(
            e.option("number"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
        assert_eq!(
            e.option("ignorecase"),
            Some(&rv_engine::OptionValue::Bool(continues))
        );
        assert_eq!(e.message(), (!continues).then_some("load failed"));
    }
}

#[test]
fn refused_writes_keep_the_buffer_cursor_and_abort_the_command_tail() {
    for (prelude, command, diagnostic) in [
        (":enew!\r", "write", "E32: No file name"),
        (":enew!\riX\x1b:set ro\r", "wq!", "E32: No file name"),
        (
            ":set ro\r",
            "wq",
            "E45: 'readonly' option is set (add ! to override)",
        ),
        (
            "onext\x1bgg:set ro\r",
            "1write",
            "E45: 'readonly' option is set (add ! to override)",
        ),
        ("onext\x1bgg", "1wq", "E140: Use ! to write partial buffer"),
    ] {
        let mut editor = named_modified_editor();
        assert!(keys(&mut editor, prelude).is_empty(), "{prelude:?}");
        let cursor = editor.cursor();
        let snapshot = editor.buffer().snapshot();
        let name = editor.ex_filename('%').map(std::path::Path::to_path_buf);
        let modified = editor.is_modified();
        assert!(keys(&mut editor, &format!(":{command} | set number\r")).is_empty());
        assert_eq!(editor.message(), Some(diagnostic), "{command}");
        assert!(editor.message_keeps_text_cursor(), "{command}");
        assert_eq!(editor.cursor(), cursor);
        assert_eq!(editor.buffer().version(), snapshot.version());
        assert_eq!(editor.ex_filename('%'), name.as_deref());
        assert_eq!(editor.is_modified(), modified);
        assert_eq!(
            editor.option("number"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
    }
}

#[test]
fn autowriteall_quits_only_after_the_current_file_has_been_saved() {
    let mut e = named_modified_editor();
    let save = keys(&mut e, ":set awa | quit\r");
    let (id, version) = request(&save, "source", false);
    assert!(e.is_modified());
    assert_eq!(e.handle(saved(id, version)), vec![Effect::Quit]);
    assert!(!e.is_modified());

    let mut e = named_modified_editor();
    keys(&mut e, ":set awa\r");
    assert_eq!(keys(&mut e, ":quit!\r"), vec![Effect::Quit]);
    assert!(e.is_modified());

    let mut e = named_modified_editor();
    assert!(keys(&mut e, ":set awa ro | edit next\r").is_empty());
    assert_eq!(
        e.message(),
        Some("E37: No write since last change (add ! to override)")
    );
    assert!(e.message_keeps_text_cursor());
    assert!(e.is_modified());
}

#[test]
fn autowriteall_chains_an_edit_load_and_its_plus_command_without_reparsing_the_target() {
    let mut e = named_modified_editor();
    let save = keys(&mut e, ":set awa | edit ++ff=dos +2 next | set noawa\r");
    let (id, version) = request(&save, "source", false);
    let load = e.handle(saved(id, version));
    let [
        Effect::LoadFileConfigured {
            request,
            path,
            options,
        },
    ] = load.as_slice()
    else {
        panic!("{load:?}");
    };
    assert_eq!(path.to_str(), Some("next"));
    assert_eq!(options.format, Some(rv_core::FileFormat::Dos));
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            readonly: false,
            recovery: None,
            text: "first\nsecond".into(),
            options: FileOptions::default(),
            roundtrip_warning: false,
            meta: Some(FileMeta {
                modified: None,
                len: 13,
            }),
        }),
    });
    assert_eq!(e.buffer().text(), "first\nsecond");
    assert_eq!(e.cursor().0, 1);
    assert_eq!(
        e.option("autowriteall"),
        Some(&rv_engine::OptionValue::Bool(false))
    );
}

#[test]
fn autowrite_does_not_run_the_deferred_command_in_another_view_of_the_same_buffer() {
    for command in ["edit next", "enew", "!cat source"] {
        let mut e = named_modified_editor();
        let save = keys(&mut e, &format!(":set awa | {command} | set noawa\r"));
        let (id, version) = request(&save, "source", false);
        let split = e
            .split_window(rv_engine::SplitDirection::Horizontal, None)
            .unwrap();
        let effects = e.handle(saved(id, version));
        assert!(effects.is_empty(), "{command}: {effects:?}");
        assert_eq!(e.active_window_id(), split);
        assert_eq!(e.ex_filename('%'), Some(std::path::Path::new("source")));
        assert!(!e.is_modified());
        assert_eq!(e.option("awa"), Some(&rv_engine::OptionValue::Bool(true)));
        assert!(!e.command_is_pending());
    }
}

#[test]
fn autowriteall_opens_an_empty_buffer_only_after_saving() {
    let mut e = named_modified_editor();
    let save = keys(&mut e, ":set awa | enew | set noawa\r");
    let (id, version) = request(&save, "source", false);
    assert!(e.handle(saved(id, version)).is_empty());
    assert!(e.buffer().is_empty_buffer());
    assert!(e.ex_filename('%').is_none());
    assert_eq!(e.option("awa"), Some(&rv_engine::OptionValue::Bool(false)));
}

#[test]
fn autowrite_waits_to_run_a_shell_command_and_leaves_filters_unsaved() {
    for option in ["aw", "awa"] {
        let mut e = named_modified_editor();
        let save = keys(&mut e, &format!(":set {option} | !cat source\r"));
        let (id, version) = request(&save, "source", false);
        let run = e.handle(saved(id, version));
        assert!(
            matches!(run.as_slice(), [Effect::RunShell { command, .. }] if command == "cat source")
        );

        let mut e = named_modified_editor();
        keys(&mut e, &format!(":set {option}\r"));
        let effects = keys(&mut e, ":1!cat\r");
        assert!(
            effects
                .iter()
                .all(|effect| !matches!(effect, Effect::SaveFile { .. }))
        );
        assert!(e.is_modified());
    }
}

#[test]
fn autowriteall_does_not_resume_an_edit_after_failure_or_interrupt() {
    for interrupt in [false, true] {
        let mut e = named_modified_editor();
        let save = keys(&mut e, ":set awa | edit next | set noawa\r");
        let (id, version) = request(&save, "source", false);
        let completion = if interrupt {
            e.handle(Event::Interrupt);
            saved(id, version)
        } else {
            Event::FileSaved {
                request: id,
                result: Err(IoError("E212: Can't open file for writing".into())),
            }
        };
        assert!(e.handle(completion).is_empty());
        assert_eq!(
            e.ex_filename('%').and_then(|path| path.to_str()),
            Some("source")
        );
        assert_eq!(e.option("awa"), Some(&rv_engine::OptionValue::Bool(true)));
        assert_eq!(e.is_modified(), !interrupt);
        assert_eq!(
            e.ex_filename('#').and_then(|path| path.to_str()),
            if interrupt { None } else { Some("next") },
        );
        if !interrupt {
            assert_eq!(
                e.history_output().unwrap().raw_lines(),
                &[
                    "E212: Can't open file for writing",
                    "E37: No write since last change (add ! to override)",
                ]
            );
        }
    }
}

#[test]
fn autowrite_passes_a_save_error_to_the_shell_before_running_it() {
    let error = "E212: Can't open file for writing";
    for warn in ["warn", "nowarn"] {
        let mut editor = named_modified_editor();
        let save = keys(&mut editor, &format!(":set aw {warn} | !cat source\r"));
        let (request, _) = request(&save, "source", false);
        let effects = editor.handle(Event::FileSaved {
            request,
            result: Err(IoError(error.into())),
        });
        let [
            Effect::RunShell {
                command,
                save_error,
                warn_modified,
                ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}");
        };
        assert_eq!(command, "cat source");
        assert_eq!(save_error.as_deref(), Some(error));
        assert_eq!(*warn_modified, warn == "warn");
        assert!(editor.is_modified());
    }
}

#[test]
fn unsaved_file_commands_report_e37_without_moving_the_cursor_or_running_the_tail() {
    for command in ["quit", "edit", "edit next", "edit ++ff=dos next", "enew"] {
        let mut e = named_modified_editor();
        let cursor = e.cursor();
        let effects = keys(&mut e, &format!(":{command} | set number\r"));
        assert!(effects.is_empty(), "{command}: {effects:?}");
        assert_eq!(
            e.message(),
            Some("E37: No write since last change (add ! to override)")
        );
        assert!(e.message_keeps_text_cursor());
        assert_eq!(e.cursor(), cursor);
        assert_eq!(e.buffer().text(), "Xabc");
        assert!(e.is_modified());
        assert_eq!(
            e.ex_filename('%').and_then(|path| path.to_str()),
            Some("source")
        );
        assert_eq!(
            e.option("number"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
    }
}
