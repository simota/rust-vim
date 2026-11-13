use rv_engine::{Editor, Event, Key, RegisterName};
use std::rc::Rc;
fn input(editor: &mut Editor, keys: &[u8]) {
    for &byte in keys {
        editor.handle(Event::Key(match byte {
            13 => Key::Enter,
            27 => Key::Escape,
            byte => Key::Char(char::from(byte)),
        }));
    }
}
#[test]
fn numerical_command_quotes_match_native_bytes_and_do_not_remap_terminators() {
    type Case<'a> = (&'a str, &'a [u8], &'a [u8]);
    let cases: &[Case<'_>] = include!("fixtures/numeric_quote.rs");
    assert_eq!(cases.len(), 51);
    for &(setup, keys, expected) in cases {
        let mut editor =
            Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        if !setup.is_empty() {
            editor.execute_ex(setup);
        }
        input(&mut editor, keys);
        editor.handle(Event::Key(Key::Escape));
        let colon = editor.register(RegisterName::new(':').unwrap()).unwrap();
        assert_eq!(colon.text.to_bytes(), expected, "{keys:?}");
        assert_eq!(editor.buffer().text(), "alpha\nnext\nlast");
        assert_eq!(editor.command_line(), None);
    }
}

#[test]
fn literal_terminator_is_consumed_once_without_mapping_or_terminal_replay() {
    use rv_engine::{InputBufferEvent, TerminalCandidate};
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_ex("cnoremap G Z");
    input(&mut editor, b":\"q\x166");
    editor.observe_input_buffer();
    editor.handle(Event::TerminalFragment {
        id: 4242,
        raw: vec![Key::Char('G')],
        candidate: TerminalCandidate::Literal,
    });
    assert_eq!(editor.command_line_text().unwrap().to_bytes(), b"\"q\x06G");
    let events = editor.take_input_buffer_events().unwrap();
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(event,
                InputBufferEvent::Consume(input) if input.key == Key::Char('G')
            ))
            .count(),
        1
    );
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(
                event,
                InputBufferEvent::TerminalConsumed { id: 4242, count: 1 }
            ))
            .count(),
        1
    );
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, InputBufferEvent::Mapping { .. }))
    );
}

#[test]
fn quoted_physical_termcode_keeps_its_escape_byte() {
    use rv_engine::TerminalCandidate;
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    input(&mut editor, b":\"q\x16");
    editor.handle(Event::TerminalFragment {
        id: 4243,
        raw: vec![Key::Escape, Key::Char('O'), Key::Char('P')],
        candidate: TerminalCandidate::Complete(Key::Special {
            name: *b"k1",
            modifiers: 0,
        }),
    });
    assert_eq!(editor.command_line_text().unwrap().to_bytes(), b"\"q\x1b");
}

#[test]
fn literal_protocols_decode_only_complete_buffered_sequences() {
    use rv_engine::TerminalCandidate;
    let cases: &[(&[u8], &[u8])] = &[
        (b"\x1b[27;5;97~", b"\"q\x01"),
        (b"\x1b[97;5u", b"\"q\x01"),
        (b"\x1b[65;2u", b"\"q<S-A>"),
        (b"\x1b[97;3u", b"\"q\xc3\xa1"),
        (b"\x1b[0;1u", b"\"q\n"),
        (b"\x1b[256;1u", b"\"q\xc4\x80"),
        (b"\x1b[55296;1u", b"\"q\xed\xa0\x80"),
    ];
    for &(raw, expected) in cases {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        input(&mut editor, b":\"q\x16");
        editor.handle(Event::TerminalFragment {
            id: 4244,
            raw: raw
                .iter()
                .map(|&c| {
                    if c == 27 {
                        Key::Escape
                    } else {
                        Key::Char(char::from(c))
                    }
                })
                .collect(),
            candidate: TerminalCandidate::Literal,
        });
        assert_eq!(
            editor.command_line_text().unwrap().to_bytes(),
            expected,
            "{raw:?}"
        );
    }
}

#[test]
fn negative_one_protocol_terminator_is_the_native_unget_sentinel() {
    use rv_engine::TerminalCandidate;
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    input(&mut editor, b":\"q\x166");
    let raw = b"\x1b[4294967295;1u"
        .iter()
        .map(|&c| {
            if c == 27 {
                Key::Escape
            } else {
                Key::Char(char::from(c))
            }
        })
        .collect();
    editor.handle(Event::TerminalFragment {
        id: 4245,
        raw,
        candidate: TerminalCandidate::Literal,
    });
    assert_eq!(editor.command_line_text().unwrap().to_bytes(), b"\"q\x06");
}

#[test]
fn non_scalar_literal_protocol_terminators_still_trigger_wildcharm() {
    use rv_engine::TerminalCandidate;
    for code in [-2i32, -78187, 1114112] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor.execute_ex(&format!("set wcm={code}"));
        input(&mut editor, b":se\x1632");
        let bytes = format!("\x1b[{};1u", code as u32);
        let raw = bytes
            .bytes()
            .map(|c| {
                if c == 27 {
                    Key::Escape
                } else {
                    Key::Char(char::from(c))
                }
            })
            .collect();
        editor.handle(Event::TerminalFragment {
            id: 4246,
            raw,
            candidate: TerminalCandidate::Literal,
        });
        assert_eq!(
            editor.command_line_text().unwrap().to_bytes(),
            b"se all",
            "{code}"
        );
    }
}

#[test]
fn unknown_negative_protocol_terminator_is_inserted_after_the_number() {
    use rv_engine::TerminalCandidate;
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    input(&mut editor, b":\"q\x166");
    let raw = b"\x1b[4294967294;1u"
        .iter()
        .map(|&c| {
            if c == 27 {
                Key::Escape
            } else {
                Key::Char(char::from(c))
            }
        })
        .collect();
    editor.handle(Event::TerminalFragment {
        id: 4247,
        raw,
        candidate: TerminalCandidate::Literal,
    });
    assert_eq!(
        editor.command_line_text().unwrap().to_bytes(),
        b"\"q\x06<t_\x02"
    );
}

#[test]
fn decoded_protocol_suffix_is_consumed_but_not_recorded_as_typed_keys() {
    use rv_engine::{InputBufferEvent, TerminalCandidate};
    type Case<'a> = (&'a [u8], &'a [u8], &'a [u8]);
    let cases: &[Case<'_>] = &[
        (b"\x1b[27;5;97~", b":\"q\x16\x1bQ\r", b"\"q\x01Q"),
        (b"\x1b[97;5u", b":\"q\x16\x1bQ\r", b"\"q\x01Q"),
        (b"065", b":\"q\x16065Q\r", b"\"qAQ"),
    ];
    for &(bytes, recorded, colon) in cases {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        input(&mut editor, b"qa:\"q\x16");
        editor.observe_input_buffer();
        let raw = bytes
            .iter()
            .map(|&c| {
                if c == 27 {
                    Key::Escape
                } else {
                    Key::Char(char::from(c))
                }
            })
            .collect();
        editor.handle(Event::TerminalFragment {
            id: 4248,
            raw,
            candidate: TerminalCandidate::Literal,
        });
        input(&mut editor, b"Q\rq");
        assert_eq!(
            editor
                .register(RegisterName::new('a').unwrap())
                .unwrap()
                .text
                .to_bytes(),
            recorded,
            "{bytes:?}"
        );
        assert_eq!(
            editor
                .register(RegisterName::new(':').unwrap())
                .unwrap()
                .text
                .to_bytes(),
            colon
        );
        let events = editor.take_input_buffer_events().unwrap();
        let consumed: usize = events
            .iter()
            .filter_map(|event| match event {
                InputBufferEvent::TerminalConsumed { id: 4248, count } => Some(count),
                _ => None,
            })
            .sum();
        assert_eq!(consumed, bytes.len());
    }
}

#[test]
fn literal_protocol_does_not_consume_across_a_normal_command_boundary() {
    use rv_engine::TerminalCandidate;
    let mut editor =
        Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    editor
        .execute_normal(":\"q\x16\x1b", None, false, "")
        .unwrap();
    editor.handle(Event::TerminalFragment {
        id: 4249,
        raw: "[97;5u".chars().map(Key::Char).collect(),
        candidate: TerminalCandidate::Literal,
    });
    assert_eq!(editor.command_line(), None);
    assert_eq!(editor.buffer().text(), "alpha\nnext\nlast");
}

#[test]
fn ending_normal_cancels_pending_literal_state_before_physical_termcodes() {
    use rv_engine::TerminalCandidate;
    let mut editor =
        Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_normal(":\"q\x16", None, false, "").unwrap();
    editor.handle(Event::ContinueInput);
    assert!(!editor.literal_terminal_input_pending());
    editor.handle(Event::Key(Key::Char('j')));
    editor.handle(Event::TerminalFragment {
        id: 4250,
        raw: vec![Key::Escape, Key::Char('['), Key::Char('A')],
        candidate: TerminalCandidate::Complete(Key::Up),
    });
    assert_eq!(editor.cursor().0, 0);
    assert_eq!(editor.mode(), rv_engine::Mode::Normal);
    assert_eq!(editor.command_line(), None);
    assert_eq!(editor.buffer().text(), "alpha\nnext\nlast");
}

#[test]
fn decoded_zero_terminates_a_number_without_replaying_a_nul_key() {
    use rv_engine::TerminalCandidate;
    for (setup, prefix, expected) in [
        ("", b":\"q\x166".as_slice(), b"\"q\x06".as_slice()),
        ("set wcm=-22783", b":se\x1632".as_slice(), b"se ".as_slice()),
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        if !setup.is_empty() {
            editor.execute_ex(setup);
        }
        input(&mut editor, prefix);
        editor.handle(Event::TerminalFragment {
            id: 4251,
            raw: b"\x1b[0;1u"
                .iter()
                .map(|&c| {
                    if c == 27 {
                        Key::Escape
                    } else {
                        Key::Char(char::from(c))
                    }
                })
                .collect(),
            candidate: TerminalCandidate::Literal,
        });
        assert_eq!(
            editor.command_line_text().unwrap().to_bytes(),
            expected,
            "{setup}"
        );
    }
}
