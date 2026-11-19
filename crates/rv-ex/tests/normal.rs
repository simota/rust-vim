use rv_engine::{Editor, Effect, Event, Key, Mode};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::with_text("abc\ndef\nghi".into()).with_ex_handler(Rc::new(rv_ex::Executor))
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
fn silent_normal_pastes_without_reporting_and_restores_reporting() {
    for command in ["silent normal! 3p", "sil norm! 3p", "silent! normal! 3p"] {
        let mut e = editor();
        run(&mut e, "normal! Gyy");
        run(&mut e, command);
        assert_eq!(
            e.buffer().text(),
            "abc\ndef\nghi\nghi\nghi\nghi",
            "{command}"
        );
        assert_eq!(e.message(), None, "{command}");
        run(&mut e, "normal! 3p");
        assert_eq!(e.message(), Some("3 more lines"), "{command}");
    }
}

#[test]
fn silent_normal_edits_readonly_without_a_warning_effect() {
    for (command, expected) in [
        ("silent normal! yyp", "abc\nabc\ndef\nghi"),
        ("silent normal! dd", "def\nghi"),
        ("silent normal! J", "abc def\nghi"),
        ("silent normal! gUU", "ABC\ndef\nghi"),
        ("silent normal! iX", "Xabc\ndef\nghi"),
        ("silent! normal! x", "bc\ndef\nghi"),
        ("silent 1,2normal! I>", ">abc\n>def\nghi"),
    ] {
        let mut e = editor();
        run(&mut e, "set readonly");
        run(&mut e, command);
        assert_eq!(e.buffer().text(), expected, "{command}");
        assert_eq!(e.message(), None, "{command}");
        assert!(e.readonly());
    }
}

#[test]
fn silent_normal_records_the_warning_and_undo_does_not_rearm_it() {
    let mut e = editor();
    run(&mut e, "set readonly");
    run(&mut e, "silent normal! yyp");
    assert!(e.handle(Event::Key(Key::Char('u'))).is_empty());
    assert_eq!(e.buffer().text(), "abc\ndef\nghi");
    assert!(e.handle(Event::Key(Key::Char('p'))).is_empty());
    assert_eq!(e.buffer().text(), "abc\nabc\ndef\nghi");
    assert!(e.handle(Event::Key(Key::Char('u'))).is_empty());
    run(&mut e, "set readonly");
    assert!(matches!(
        e.handle(Event::Key(Key::Char('p'))).as_slice(),
        [Effect::WarnReadonly { .. }]
    ));
}

#[test]
fn silent_normal_without_an_edit_keeps_the_next_warning_active() {
    let mut e = editor();
    run(&mut e, "set readonly");
    run(&mut e, "silent normal! j");
    assert!(matches!(
        e.handle(Event::Key(Key::Char('i'))).as_slice(),
        [Effect::WarnReadonly { .. }]
    ));
}

#[test]
fn silent_normal_keeps_errors_unless_the_modifier_has_a_bang() {
    let mut e = editor();
    run(&mut e, "silent normal! p");
    assert_eq!(e.message(), Some("E353: Nothing in register \""));
    run(&mut e, "silent! normal! p");
    assert_eq!(e.message(), None);
    assert_eq!(e.buffer().text(), "abc\ndef\nghi");
    run(&mut e, "silent! normal! px");
    assert_eq!(e.buffer().text(), "bc\ndef\nghi");
    assert_eq!(e.message(), None);
    run(&mut e, "silent! normal!");
    assert_eq!(e.message(), None);
}

#[test]
fn silent_print_moves_to_the_printed_line_and_is_local_to_the_command() {
    let mut e = editor();
    run(&mut e, "silent 2print|set report?");
    assert_eq!(e.cursor(), (1, 0));
    assert_eq!(e.message(), Some("  report=2"));
}

#[test]
fn silent_bang_hides_errors_and_respects_each_commands_continuation() {
    for (command, expected) in [
        ("silent! something_unknown|normal! x", "abc\ndef\nghi"),
        ("silent! print 0|normal! x", "bc\ndef\nghi"),
    ] {
        let mut e = editor();
        run(&mut e, command);
        assert_eq!(e.buffer().text(), expected, "{command}");
        assert_eq!(e.message(), None, "{command}");
    }
}
#[test]
fn normal_uses_current_column_and_aborts_incomplete_insert_and_operator() {
    for (command, text, cursor) in [
        ("normal x", "abc\ndf\nghi", (1, 1)),
        ("normal! iX", "abc\ndXef\nghi", (1, 1)),
        ("normal d", "abc\ndef\nghi", (1, 1)),
    ] {
        let mut e = editor();
        e.set_cursor(rv_core::Pos { line: 1, byte: 1 });
        run(&mut e, command);
        assert_eq!(e.buffer().text(), text, "{command}: {:?}", e.message());
        assert_eq!(e.cursor(), cursor);
        assert_eq!(e.mode(), Mode::Normal);
    }
}
#[test]
fn ranged_normal_keeps_the_original_iteration_count_and_one_undo_block() {
    for (command, expected) in [
        ("1,3normal dd", ""),
        ("1,3normal oX", "abc\nX\nX\nX\ndef\nghi"),
        ("%normal xx", "c\nf\ni"),
    ] {
        let mut e = editor();
        run(&mut e, command);
        assert_eq!(e.buffer().text(), expected, "{command}");
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), "abc\ndef\nghi");
        e.handle(Event::Key(Key::Char('\x12')));
        assert_eq!(e.buffer().text(), expected);
    }
}
#[test]
fn normal_retains_a_completed_visual_mode() {
    let mut e = editor();
    run(&mut e, "normal v");
    assert!(matches!(e.mode(), Mode::Visual { .. }));
}
#[test]
fn unfinished_normal_does_not_consume_the_next_typed_key() {
    let mut e = editor();
    run(&mut e, "normal d");
    e.handle(Event::Key(Key::Char('x')));
    assert_eq!(e.buffer().text(), "bc\ndef\nghi");
}

#[test]
fn normal_completion_precedes_already_queued_typed_keys() {
    use rv_engine::QueuedKey;
    let mut e = editor();
    let keys = ":normal d\rx"
        .chars()
        .map(|c| QueuedKey::typed(if c == '\r' { Key::Enter } else { Key::Char(c) }))
        .collect();
    let mut effects = e.handle(Event::Input(keys));
    while effects.contains(&Effect::ContinueInput) {
        effects = e.handle(Event::ContinueInput);
    }
    assert_eq!(e.buffer().text(), "bc\ndef\nghi");
}

#[test]
fn normal_waits_for_a_save_before_resuming_the_body_and_completing_undo() {
    use rv_core::{FileMeta, FileOptions, Loaded, SavedMeta};
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let Effect::LoadFile { request, .. } = e.open_file("named".into())[0] else {
        panic!()
    };
    e.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            text: "abc".into(),
            options: FileOptions::default(),
            meta: Some(FileMeta {
                modified: None,
                len: 4,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    let mut effects = e.execute_ex("normal! :w\rxx");
    while effects == [Effect::ContinueInput] {
        effects = e.handle(Event::ContinueInput);
    }
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    let (request, version) = (*request, snapshot.version());
    assert_eq!(e.buffer().text(), "abc");
    let mut effects = e.handle(Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            meta: FileMeta {
                modified: None,
                len: 4,
            },
            version,
        }),
    });
    while effects.contains(&Effect::ContinueInput) {
        effects = e.handle(Event::ContinueInput);
    }
    assert_eq!(e.buffer().text(), "c");
    assert!(e.queued_keys().next().is_none());
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.buffer().text(), "abc");
}

#[test]
fn invalid_normal_ranges_do_not_schedule_or_edit() {
    let mut e = editor();
    for lines in [1..1, 2..99] {
        assert!(e.execute_normal("x", Some(lines), true, "").is_err());
    }
    assert!(e.queued_keys().next().is_none());
    assert_eq!(e.buffer().text(), "abc\ndef\nghi");
}

#[test]
fn ranged_normal_yields_and_a_typed_interrupt_preserves_one_undo() {
    let original = std::iter::repeat_n("a", 1000)
        .collect::<Vec<_>>()
        .join("\n");
    let mut e = Editor::with_text(original.clone()).with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = e.execute_ex("%normal iX");
    assert_eq!(effects, [Effect::ContinueInput]);
    e.handle(Event::ContinueInput);
    let partial = e.buffer().text().matches('X').count();
    assert!(partial > 0 && partial < 1000);
    e.handle(Event::Key(Key::Char('\x03')));
    assert!(e.queued_keys().next().is_none());
    assert_eq!(e.mode(), Mode::Normal);
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.buffer().text(), original);
}

#[test]
fn implicit_insert_escape_waits_for_counted_replay_before_advancing_rows() {
    let mut e = editor();
    run(&mut e, "%normal 3iX");
    assert_eq!(e.buffer().text(), "XXXabc\nXXXdef\nXXXghi");
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.buffer().text(), "abc\ndef\nghi");
    e.handle(Event::Key(Key::Char('\x12')));
    assert_eq!(e.buffer().text(), "XXXabc\nXXXdef\nXXXghi");
}
