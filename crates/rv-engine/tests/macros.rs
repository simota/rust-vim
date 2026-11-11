use rv_engine::{Editor, Event, Key, KeySource, QueuedKey, Register, RegisterKind, RegisterName};
fn keys(text: &str) -> Vec<QueuedKey> {
    text.chars()
        .map(|c| {
            QueuedKey::typed(match c {
                '\x1b' => Key::Escape,
                '\r' | '\n' => Key::Enter,
                '\x7f' => Key::Backspace,
                c => Key::Char(c),
            })
        })
        .collect()
}
fn input(editor: &mut Editor, text: &str) {
    editor.handle(Event::Input(keys(text)));
}
fn register(editor: &Editor, name: char) -> Option<Register> {
    editor
        .register(RegisterName::new(name).unwrap())
        .map(|r| r.into_owned())
}
fn prepare(editor: &mut Editor, name: char, text: &str, kind: RegisterKind) {
    assert!(editor.set_register(
        RegisterName::new(name).unwrap(),
        Register {
            text: text.into(),
            kind
        }
    ));
}
#[test]
fn a_single_typed_batch_records_raw_keys_and_replays_the_register() {
    let mut e = Editor::with_text("abcdef".into());
    input(&mut e, "qaiXY\x1bq@a");
    assert_eq!(e.buffer().text(), "XXYYabcdef");
    assert_eq!(
        register(&e, 'a'),
        Some(Register {
            text: "iXY\x1b".into(),
            kind: RegisterKind::Charwise
        })
    );
    assert_eq!(e.input_context().unwrap().source, KeySource::Macro);
}
#[test]
fn recording_saves_the_count_and_dot_instead_of_their_expansions() {
    let mut e = Editor::with_text("abcdef".into());
    input(&mut e, "qa3iXY\x1b.q");
    assert_eq!(register(&e, 'a').unwrap().text.as_str(), "3iXY\x1b.");
    assert_eq!(e.buffer().text(), "XYXYXXYXYXYYabcdef");
}
#[test]
fn counted_and_last_register_execution_share_one_undo_group_per_typed_command() {
    let mut e = Editor::with_text("abcdef".into());
    input(&mut e, "qaxq2@a");
    assert_eq!(e.buffer().text(), "def");
    input(&mut e, "u");
    assert_eq!(e.buffer().text(), "bcdef");
    input(&mut e, "@@");
    assert_eq!(e.buffer().text(), "cdef");
}
#[test]
fn recording_an_execution_keeps_its_invocation_and_preserves_unnamed_alias() {
    let mut e = Editor::with_text("abcdef".into());
    input(&mut e, "qaxqqb@aq");
    assert_eq!(register(&e, 'b').unwrap().text.as_str(), "@a");
    assert_eq!(register(&e, '"').unwrap().text.as_str(), "b");
    assert_eq!(register(&e, '0'), None);
}
#[test]
fn recording_empty_macros_and_numbered_registers_is_valid() {
    let mut e = Editor::with_text("abcdef".into());
    input(&mut e, "qaq@aq0xq");
    assert_eq!(register(&e, 'a').unwrap().text.as_str(), "");
    assert_eq!(register(&e, '0').unwrap().text.as_str(), "x");
    assert_eq!(register(&e, '"').unwrap().text.as_str(), "a");
}
#[test]
fn uppercase_recording_appends_to_the_last_row_and_keeps_the_original_kind() {
    for (kind, initial, expected) in [
        (RegisterKind::Charwise, "hl", "hlx"),
        (RegisterKind::Linewise, "j\nl\n", "j\nlx\n"),
        (RegisterKind::Blockwise { width: 2 }, "j\nl", "j\nlx"),
    ] {
        let mut e = Editor::with_text("abcdef".into());
        prepare(&mut e, 'a', initial, kind);
        input(&mut e, "qAxq");
        assert_eq!(
            register(&e, 'a'),
            Some(Register {
                text: expected.into(),
                kind
            })
        );
    }
}
#[test]
fn recording_preserves_raw_backspace_escape_and_carriage_return() {
    let mut e = Editor::with_text("abcdef".into());
    input(&mut e, "qaix\x7fY\rZ\x1bq@a");
    assert_eq!(
        register(&e, 'a').unwrap().text.as_str(),
        "ix\u{80}kbY\rZ\x1b"
    );
    assert_eq!(e.buffer().text(), "Y\nY\nZZabcdef");
}
#[test]
fn recursive_macros_stop_at_failed_motion_and_keep_later_typed_keys() {
    for (prefix, body, column) in [("", "l@a", 5), ("ll", "h@a", 0)] {
        let mut e = Editor::with_text("abcdef".into());
        prepare(&mut e, 'a', body, RegisterKind::Charwise);
        input(&mut e, &format!("{prefix}@a"));
        assert_eq!(e.cursor(), (0, column));
        assert_eq!(e.queued_keys().count(), 0);
        input(&mut e, "iQ\x1b");
        assert!(e.buffer().text().contains('Q'));
    }
}
#[test]
fn failed_motion_flushes_the_body_and_repetitions_but_partial_left_right_succeeds() {
    for (body, expected) in [
        ("hiQ\x1b", "abc"),
        ("9liQ\x1b", "abQc"),
        ("9wiQ\x1b", "abQc"),
        ("9eiQ\x1b", "abc"),
        ("\x1biQ\x1b", "Qabc"),
    ] {
        let mut e = Editor::with_text("abc".into());
        prepare(&mut e, 'a', body, RegisterKind::Charwise);
        input(&mut e, "@a");
        assert_eq!(e.buffer().text(), expected, "{body:?}");
    }
}
#[test]
fn linewise_macros_execute_their_final_newline_in_normal_mode() {
    for (body, kind, byte) in [
        ("x\n", RegisterKind::Linewise, 0),
        ("x\r", RegisterKind::Charwise, 2),
    ] {
        let mut e = Editor::with_text("abc\n  second".into());
        prepare(&mut e, 'a', body, kind);
        input(&mut e, "@a");
        assert_eq!(e.buffer().text(), "bc\n  second");
        assert_eq!(e.cursor(), (1, byte), "{body:?}");
    }
}

#[test]
fn recorded_keys_exclude_generated_inputs_of_every_source() {
    for source in [KeySource::Mapped, KeySource::Macro, KeySource::Script] {
        let mut e = Editor::with_text("abc".into());
        input(&mut e, "qa");
        assert_eq!(e.recording_register(), Some('a'));
        let expanded = keys("iQ\x1b")
            .into_iter()
            .map(|key| QueuedKey { source, ..key })
            .collect();
        e.handle(Event::Input(expanded));
        input(&mut e, "q");
        assert_eq!(e.recording_register(), None);
        assert_eq!(register(&e, 'a').unwrap().text.as_str(), "");
        assert_eq!(e.buffer().text(), "Qabc");
    }
}
#[test]
fn a_macro_q_does_not_start_recording_or_consume_a_register_argument() {
    let mut e = Editor::with_text("abc".into());
    prepare(&mut e, 'a', "qaiQ\x1b", RegisterKind::Charwise);
    input(&mut e, "@a");
    assert_eq!(e.buffer().text(), "aiQbc");
    assert_eq!(e.recording_register(), None);
}
#[test]
fn a_loading_pause_does_not_lose_raw_recording_or_batch_boundaries() {
    use rv_core::{FileOptions, Loaded};
    use rv_engine::Effect;
    for already_recording in [false, true] {
        let mut e = Editor::default();
        if already_recording {
            input(&mut e, "qa");
        }
        let [Effect::LoadFile { request, .. }] =
            e.open_file("load".into()).as_slice().to_owned()[..]
        else {
            panic!()
        };
        input(
            &mut e,
            if already_recording {
                "iX\x1bq"
            } else {
                "qaiX\x1bq"
            },
        );
        e.handle(Event::FileLoaded {
            request,
            result: Ok(Loaded {
                readonly: false,
                text: "abc".into(),
                options: FileOptions::default(),
                roundtrip_warning: false,
                meta: None,
                recovery: None,
            }),
        });
        assert_eq!(e.buffer().text(), "Xabc");
        assert_eq!(register(&e, 'a').unwrap().text.as_str(), "iX\x1b");
    }
}
#[test]
fn failure_discards_remaining_repetitions_and_preserves_following_typed_keys() {
    let mut e = Editor::with_text("abc".into());
    prepare(&mut e, 'a', "liQ\x1b", RegisterKind::Charwise);
    input(&mut e, "$3@aiT\x1b");
    assert_eq!(e.buffer().text(), "abTc");
    assert_eq!(e.queued_keys().count(), 0);
}
#[test]
fn clipboard_macros_wait_for_the_value_and_resume_before_later_typed_input() {
    use rv_engine::{Clipboard, Effect};
    let mut e = Editor::with_text("abcdef".into());
    let effects = e.handle(Event::Input(keys("2@+iT\x1b")));
    let [
        Effect::ReadClipboard {
            request,
            clipboard: Clipboard::Clipboard,
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    e.handle(Event::ClipboardRead {
        request: *request,
        result: Ok(Register {
            text: "x".into(),
            kind: RegisterKind::Charwise,
        }),
    });
    assert_eq!(e.buffer().text(), "Tcdef");
    input(&mut e, "u");
    assert_eq!(e.buffer().text(), "cdef");
    input(&mut e, "u");
    assert_eq!(e.buffer().text(), "abcdef");
}

#[test]
fn unknown_normal_keys_abort_the_remaining_macro() {
    let mut e = Editor::with_text("日本語\nひらがな".into());
    input(&mut e, "q0yyq@0@@\x1b");
    assert_eq!(e.cursor(), (0, 0));
}

#[test]
fn executing_deleted_text_through_the_unnamed_register_uses_substitute() {
    let mut e = Editor::with_text("abc\n  second\nlast".into());
    input(&mut e, "q\"wdiwq@\"\x1b");
    assert_eq!(e.buffer().text(), "abc\n econd\nlast");
    assert_eq!(register(&e, '.').unwrap().text.as_str(), "econd");
}

#[test]
fn prepared_unicode_looks_like_a_key_code_but_remains_literal_text() {
    let mut e = Editor::with_text("abc".into());
    prepare(&mut e, 'a', "ix\u{80}kbY\x1b", RegisterKind::Charwise);
    input(&mut e, "@a");
    assert_eq!(e.buffer().text(), "x\u{80}kbYabc");
}
#[test]
fn recorded_backspace_survives_numbered_register_rotation() {
    let mut e = Editor::with_text("abc\ndef".into());
    input(&mut e, "q1ix\x7fY\x1bqdd@2");
    assert_eq!(e.buffer().text(), "Ydef");
}

#[test]
fn missing_put_sources_abort_replay_while_empty_and_blackhole_puts_continue() {
    for (body, expected) in [
        ("piQ\x1b", "abc"),
        ("\".piQ\x1b", "abc"),
        ("\"_piQ\x1b", "Qabc"),
    ] {
        let mut e = Editor::with_text("abc".into());
        prepare(&mut e, 'a', body, RegisterKind::Charwise);
        input(&mut e, "@a");
        assert_eq!(e.buffer().text(), expected, "{body:?}");
    }
    let mut e = Editor::default();
    prepare(&mut e, 'a', "xiQ\x1b", RegisterKind::Charwise);
    input(&mut e, "@a");
    assert_eq!(e.buffer().text(), "Q");
}

#[test]
fn newline_in_a_prepared_macro_executes_the_command_line() {
    for separator in ['\n', '\r'] {
        let mut e = Editor::with_text("abc".into());
        prepare(
            &mut e,
            'a',
            &format!(":foo{separator}iQ\x1b"),
            RegisterKind::Charwise,
        );
        input(&mut e, "@a");
        assert_eq!(register(&e, ':'), None);
        assert_eq!(e.buffer().text(), "abc");
        assert_eq!(e.command_line(), None);
    }
    let mut e = Editor::with_text("abc".into());
    input(&mut e, ":previous\r");
    prepare(&mut e, 'a', ":foo\n", RegisterKind::Charwise);
    input(&mut e, "@a");
    assert_eq!(register(&e, ':').unwrap().text.as_str(), "previous");
    prepare(&mut e, 'a', ":foo", RegisterKind::Charwise);
    input(&mut e, "@a");
    input(&mut e, "\r");
    assert_eq!(register(&e, ':').unwrap().text.as_str(), "foo");
}

#[test]
fn recorded_alt_keys_replay_with_their_original_semantics() {
    let mut e = Editor::with_text("abc".into());
    input(&mut e, "qai");
    e.handle(Event::Key(Key::Alt('x')));
    input(&mut e, "Q\x1bq");
    assert_eq!(e.buffer().text(), "øQabc");
    assert_eq!(register(&e, 'a').unwrap().text.as_str(), "iøQ\x1b");
    input(&mut e, "@a");
    assert_eq!(e.buffer().text(), "øøQQabc");
}
#[test]
fn raw_ctrl_j_is_stored_as_an_intraline_nul_and_replayed_as_a_newline() {
    let mut e = Editor::with_text("abc".into());
    input(&mut e, "qaiX");
    e.handle(Event::Key(Key::Char('\n')));
    input(&mut e, "Y\x1bq");
    assert_eq!(register(&e, 'a').unwrap().text.as_str(), "iX\0Y\x1b");
    input(&mut e, "@a");
    assert_eq!(e.buffer().text(), "X\nX\nYYabc");
}

#[test]
fn recorded_character_controls_do_not_change_into_different_semantic_keys() {
    for key in [
        Key::Alt('x'),
        Key::Char('\x1b'),
        Key::Char('\r'),
        Key::Char('\x7f'),
    ] {
        let mut e = Editor::with_text("abc".into());
        input(&mut e, "qaiX");
        e.handle(Event::Key(key));
        input(&mut e, "Q\x1bq");
        let alt = key == Key::Alt('x');
        assert_eq!(
            e.buffer().text(),
            if alt { "XøQabc" } else { "XQabc" },
            "{key:?}"
        );
        input(&mut e, "@a");
        assert_eq!(
            e.buffer().text(),
            if alt { "XøXøQQabc" } else { "XXQQabc" },
            "{key:?}"
        );
    }
}

#[test]
fn a_recorded_nul_key_keeps_vims_zero_key_encoding() {
    let mut e = Editor::with_text("abc".into());
    input(&mut e, "qa");
    e.handle(Event::Key(Key::Char('\0')));
    input(&mut e, "q");
    assert_eq!(register(&e, 'a').unwrap().text.as_str(), "\u{80}ÿX");
    input(&mut e, "@a");
    assert_eq!(e.buffer().text(), "abc");
}

#[test]
fn terminal_special_keys_record_native_bytes_and_replay_the_same_mapping() {
    for (name, modifiers, encoded) in [
        (*b"k1", 0, vec![128, 107, 49]),
        (*b"ku", 8, vec![128, 252, 8, 128, 107, 117]),
        (*b"kh", 2, vec![128, 35, 50]),
    ] {
        let mut e = Editor::with_text("abcdef".into());
        let key = Key::from_terminal_code(name, modifiers);
        e.set_mapping(
            &[rv_engine::MappingMode::Normal],
            vec![key],
            vec![Key::Char('x')],
            false,
        )
        .unwrap();
        input(&mut e, "qa");
        e.handle(Event::Key(key));
        input(&mut e, "q");
        assert_eq!(register(&e, 'a').unwrap().text.to_bytes(), encoded);
        input(&mut e, "@a");
        assert_eq!(e.buffer().text(), "cdef");
    }
}

#[test]
fn newline_inside_a_recorded_special_key_is_inline_nul_when_put() {
    let mut e = Editor::with_text("abc def\nnext".into());
    let key = Key::from_terminal_code(*b"k5", 2);
    e.set_mapping(
        &[rv_engine::MappingMode::Normal],
        vec![key],
        vec![Key::Char('x')],
        false,
    )
    .unwrap();
    input(&mut e, "qa");
    e.handle(Event::Key(key));
    input(&mut e, "q@a\"ap");
    assert_eq!(
        register(&e, 'a').unwrap().text.to_bytes(),
        vec![128, 253, 10]
    );
    assert_eq!(
        e.buffer().snapshot().byte_text().to_bytes(),
        b"c\x80\xfd\0 def\nnext"
    );
    assert_eq!(e.buffer().line_count(), 2);
    input(&mut e, "u");
    assert_eq!(e.buffer().text(), "c def\nnext");
    input(&mut e, "\x12");
    assert_eq!(
        e.buffer().snapshot().byte_text().to_bytes(),
        b"c\x80\xfd\0 def\nnext"
    );
}
