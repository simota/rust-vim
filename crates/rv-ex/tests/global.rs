use rv_engine::{Editor, Effect, Event, Key};
use std::rc::Rc;
fn editor(text: &str) -> Editor {
    Editor::with_text(text.into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn run(e: &mut Editor, command: &str) {
    let mut effects = e.execute_ex(command);
    while !effects.is_empty() {
        let mut next = Vec::new();
        for effect in effects {
            match effect {
                Effect::ContinueInput => next.extend(e.handle(Event::ContinueInput)),
                other => panic!("{other:?}"),
            }
        }
        effects = next;
    }
}
#[test]
fn global_selects_before_editing_and_groups_the_entire_command() {
    for command in ["g/x/d", "v/y/d", "g!/y/d"] {
        let mut e = editor("x1\ny\nx2\nx3");
        run(&mut e, command);
        assert_eq!(e.buffer().text(), "y", "{command}: {:?}", e.message());
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), "x1\ny\nx2\nx3");
        e.handle(Event::Key(Key::Char('\x12')));
        assert_eq!(e.buffer().text(), "y");
    }
}

#[test]
fn silent_global_edits_as_one_undo_and_hides_the_report() {
    for command in ["silent g/x/d", "silent! v/y/d"] {
        let mut e = editor("x1\ny\nx2\nx3");
        run(&mut e, "set report=0");
        run(&mut e, command);
        assert_eq!(e.buffer().text(), "y", "{command}: {:?}", e.message());
        assert_eq!(e.message(), None);
        assert!(!e.command_needs_response());
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), "x1\ny\nx2\nx3");
    }
}

#[test]
fn silent_global_hides_implicit_and_nested_print_but_updates_the_cursor() {
    for command in ["silent g/x/", "silent g/x/g/x/p", "silent! g/x/print"] {
        let mut e = editor("x1\ny\n  x2\nz");
        run(&mut e, command);
        assert_eq!(e.cursor(), (2, 2), "{command}: {:?}", e.message());
        assert_eq!(e.message(), None);
        assert!(e.history_output().is_none());
    }
}
#[test]
fn global_marks_survive_insertions_moves_and_disappear_with_deleted_lines() {
    for (command, expected) in [
        ("g/x/t$", "x1\ny\nx2\nx3\nx1\nx2\nx3"),
        ("g/x/m0", "x3\nx2\nx1\ny"),
        ("g/x/.,+1d", ""),
        ("g/x/normal! oX", "x1\nX\ny\nx2\nX\nx3\nX"),
        ("g/x/s/x/X/ | s/X/Z/", "Z1\ny\nZ2\nZ3"),
        ("1,3g/x/d", "y\nx3"),
    ] {
        let mut e = editor("x1\ny\nx2\nx3");
        run(&mut e, command);
        assert_eq!(e.buffer().text(), expected, "{command}: {:?}", e.message());
    }
}
#[test]
fn nested_global_filters_only_the_current_line_and_errors_stop_the_outer_pass() {
    let mut e = editor("x1\nx2\ny\nx3");
    run(&mut e, "g/x/v/2/d");
    assert_eq!(e.buffer().text(), "x2\ny");
    let mut e = editor("x1\nx2\ny\nx3");
    run(&mut e, "g/x/s/x/Z/ | nosuch");
    assert_eq!(e.buffer().text(), "Z1\nx2\ny\nx3");
    assert!(e.message().is_some());
    let mut e = editor("x1\nx2\ny\nx3");
    run(&mut e, "g/x/1g/x/d");
    assert_eq!(e.buffer().text(), "x1\nx2\ny\nx3");
    assert!(e.message().is_some());
}
#[test]
fn global_empty_command_prints_and_reuses_previous_search() {
    let mut e = editor("x1\ny\nx2");
    run(&mut e, "g/x/");
    assert_eq!(e.cursor(), (2, 0));
    assert_eq!(e.message(), Some("x2"));
    run(&mut e, "g//d");
    assert_eq!(e.buffer().text(), "y");
}
#[test]
fn global_yields_and_interrupt_preserves_a_single_undo() {
    let text = std::iter::repeat_n("x", 1000)
        .collect::<Vec<_>>()
        .join("\n");
    let mut e = editor(&text);
    assert_eq!(e.execute_ex("g/x/normal! A!"), [Effect::ContinueInput]);
    let effects = e.handle(Event::ContinueInput);
    assert!(effects.contains(&Effect::ContinueInput));
    let partially_edited = e.buffer().text();
    assert!(partially_edited.contains('!') && partially_edited.matches('!').count() < 1000);
    e.handle(Event::Key(Key::Char('\x03')));
    e.handle(Event::ContinueInput);
    assert_eq!(e.buffer().text(), partially_edited);
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.buffer().text(), text);
}

#[test]
fn vglobal_rejects_bang_and_substitute_notfound_is_not_an_error_inside_global() {
    let mut e = editor("x1\ny\nx2\nx3");
    run(&mut e, "v!/y/d");
    assert_eq!(e.buffer().text(), "x1\ny\nx2\nx3");
    assert!(e.message().is_some());
    run(&mut e, "g/x/s/1/Z/");
    assert_eq!(e.buffer().text(), "xZ\ny\nx2\nx3");
    assert_eq!(e.cursor(), (3, 0));
}

#[test]
fn global_waits_for_each_save_and_resumes_before_queued_typed_input() {
    use rv_core::{FileMeta, SavedMeta};
    use rv_engine::QueuedKey;
    let mut e = editor("x1\ny\nx2");
    let keys = ":g/x/write! output\rx"
        .chars()
        .map(|c| QueuedKey::typed(if c == '\r' { Key::Enter } else { Key::Char(c) }))
        .collect();
    let mut effects = e.handle(Event::Input(keys));
    let mut saved = 0;
    while !effects.is_empty() {
        let mut next = Vec::new();
        for effect in effects {
            match effect {
                Effect::ContinueInput => next.extend(e.handle(Event::ContinueInput)),
                Effect::SaveFile {
                    request, snapshot, ..
                } => {
                    saved += 1;
                    assert_eq!(e.buffer().text(), "x1\ny\nx2");
                    next.extend(e.handle(Event::FileSaved {
                        request,
                        result: Ok(SavedMeta {
                            report: None,
                            new_file: false,
                            meta: FileMeta {
                                modified: None,
                                len: 8,
                            },
                            version: snapshot.version(),
                        }),
                    }));
                }
                other => panic!("{other:?}"),
            }
        }
        effects = next;
    }
    assert_eq!(saved, 2);
    assert_eq!(e.buffer().text(), "x1\ny\n2");
    assert!(!e.global_is_active());
}
#[test]
fn global_stops_on_failed_io_and_a_late_response_after_interrupt_cannot_resume_it() {
    use rv_core::IoError;
    for interrupt in [false, true] {
        let mut e = editor("x1\ny\nx2");
        let mut effects = e.execute_ex("g/x/write! output");
        while effects == [Effect::ContinueInput] {
            effects = e.handle(Event::ContinueInput);
        }
        let [Effect::SaveFile { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        let request = *request;
        if interrupt {
            e.handle(Event::Key(Key::Char('\x03')));
        }
        let mut effects = e.handle(Event::FileSaved {
            request,
            result: Err(IoError("disk full".into())),
        });
        while effects.contains(&Effect::ContinueInput) {
            effects = e.handle(Event::ContinueInput);
        }
        assert!(!e.global_is_active());
        assert_eq!(e.buffer().text(), "x1\ny\nx2");
        assert!(e.queued_keys().next().is_none());
    }
}

#[test]
fn global_default_print_can_precede_a_bar_and_a_repeated_substitution() {
    let mut e = editor("x1\ny\nx2\nx3");
    run(&mut e, "s/x/X/");
    run(&mut e, "g/y/ | s");
    assert_eq!(e.buffer().text(), "X1\nX\nx2\nx3");
    run(&mut e, "g/x/p | s/x/Z/");
    assert_eq!(e.buffer().text(), "X1\nX\nZ2\nZ3");
}

#[test]
fn control_r_in_the_ex_command_line_waits_for_a_register_instead_of_executing_return() {
    use rv_engine::QueuedKey;
    let mut e = editor("x1\ny\nx2\nx3");
    run(&mut e, "normal! A!\x1b:g/x/normal! u\x12\r");
    assert_eq!(e.buffer().text(), "x1!\ny\nx2\nx3");
    let keys = ":normal! \x12a\r"
        .chars()
        .map(|c| QueuedKey::typed(if c == '\r' { Key::Enter } else { Key::Char(c) }))
        .collect();
    e.set_register(
        rv_engine::RegisterName::new('a').unwrap(),
        rv_engine::Register {
            text: "xx".into(),
            kind: rv_engine::RegisterKind::Charwise,
        },
    );
    let mut effects = e.handle(Event::Input(keys));
    while effects.contains(&Effect::ContinueInput) {
        effects = e.handle(Event::ContinueInput);
    }
    assert_eq!(e.buffer().text(), "x\ny\nx2\nx3");
}

#[test]
fn moving_an_unprocessed_line_consumes_its_global_flag_and_empty_buffer_keeps_the_last_flag() {
    let mut e = editor("  x1!\ny\n x2\n x3");
    run(&mut e, "g/x/+1m0");
    assert_eq!(e.buffer().text(), " x3\ny\n  x1!\n x2");
    let mut e = editor("  x1!\ny\n x2\n x3");
    run(&mut e, "g/x/normal! Vjd");
    assert_eq!(e.buffer().text(), "");
    assert!(matches!(e.mode(), rv_engine::Mode::Visual { .. }));
}
#[test]
fn global_substitution_applies_its_final_beginline_after_later_normal_commands() {
    let mut e = editor("  x1!\ny\n x2\n x3");
    run(&mut e, "g/x/s/./X/ | g/X/normal! A!");
    assert_eq!(e.buffer().text(), "X x1!!\ny\nXx2!\nXx3!");
    assert_eq!(e.cursor(), (3, 0));
}
#[test]
fn explicit_script_escape_executes_an_ex_line_but_implicit_normal_completion_cancels_it() {
    let mut e = editor("x1\ny\nx2\nx3");
    run(&mut e, "normal! :set ic");
    assert_eq!(
        e.option("ignorecase"),
        Some(&rv_engine::OptionValue::Bool(false))
    );
    run(&mut e, "normal! :set ic\x1b");
    assert_eq!(
        e.option("ignorecase"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
}

#[test]
fn lowercase_in_a_completed_empty_visual_selection_does_not_undo_global() {
    let mut e = editor("x1\ny\nx2\nx3");
    run(&mut e, "g/x/normal! Vjd");
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.buffer().text(), "");
    assert_eq!(e.mode(), rv_engine::Mode::Normal);
}

#[test]
fn visual_lowercase_preserves_line_separators_and_native_unicode_case_values() {
    let mut e = editor("ABC\nÜÉΣİ");
    run(&mut e, "normal! Vju");
    assert_eq!(e.buffer().text(), "abc\nüéσi");
    assert_eq!(e.mode(), rv_engine::Mode::Normal);
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.buffer().text(), "ABC\nÜÉΣİ");
}

#[test]
fn visual_lowercase_is_a_repeatable_change() {
    let mut e = editor("ABC\nDEF\nGHI");
    run(&mut e, "normal! Vuj.");
    assert_eq!(e.buffer().text(), "abc\ndef\nGHI");
}

#[test]
fn visual_lowercase_preserves_raw_bytes_and_native_ascii_alias_overwrite() {
    for value in 0u8..128 {
        let original = vec![b'A', 0xc0 + (value >> 6), 0x80 + (value & 63), b'B'];
        let mut e = editor("");
        let Effect::LoadFile { request, .. } = e.open_file("raw".into())[0] else {
            panic!()
        };
        e.handle(Event::FileLoaded {
            request,
            result: Ok(rv_core::Loaded {
                readonly: false,
                text: rv_core::ByteText::from_bytes(&original),
                options: rv_core::FileOptions::default(),
                meta: None,
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        run(&mut e, "normal! Vu");
        let expected = if value.is_ascii_uppercase() {
            vec![b'a', value.to_ascii_lowercase(), 0x80 + (value & 63), b'B']
        } else {
            vec![b'a', original[1], original[2], b'b']
        };
        assert_eq!(
            e.buffer().byte_text(0..e.buffer().len_bytes()).to_bytes(),
            expected,
            "{value}"
        );
    }
}

#[test]
fn editing_after_global_print_does_not_turn_the_next_undo_into_a_scroll_response() {
    for command in [
        "normal! :s/x/X/\r:g/y/ | s\r",
        "normal! ggA!\x1b:g/x/p | s/x/Z/\r",
        "normal! ggA!\x1b:g/x/print | normal! A!\r",
    ] {
        let original = "x1\ny\nx2\nx3";
        let mut e = editor(original);
        run(&mut e, command);
        assert_ne!(e.buffer().text(), original);
        assert!(e.history_output().is_none(), "{command:?}");
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), original, "{command:?}");
    }
}

#[test]
fn new_global_patterns_use_the_magic_option() {
    let mut e = editor("origin\na1b\na2b\na.b\na3b\na.b\nend");
    run(&mut e, "set nomagic");
    assert_eq!(e.message(), None);
    run(&mut e, "g/a.b/d");
    assert_eq!(e.buffer().text(), "origin\na1b\na2b\na3b\nend");
}

#[test]
fn empty_global_patterns_keep_the_previous_magic_mode() {
    let mut e = editor("origin\na1b\na.b\na2b\na.b\nend");
    run(&mut e, "set nomagic | /a.b/");
    run(&mut e, "set magic | g//d");
    assert_eq!(e.buffer().text(), "origin\na1b\na2b\nend");
}
