use rv_engine::{Editor, Effect, Event, Key, MappingMode};
fn map(e: &mut Editor, lhs: Vec<Key>, rhs: Vec<Key>) {
    e.set_mapping(&[MappingMode::Normal], lhs, rhs, false)
        .unwrap();
}
fn terminal(raw: &str, key: Key) -> Event {
    Event::TerminalInput {
        raw: raw.chars().map(Key::Char).collect(),
        key,
    }
}
#[test]
fn failed_raw_prefix_retries_the_decoded_key_but_timeout_consumes_the_raw_key() {
    for timeout in [false, true] {
        let mut e = Editor::with_text("abcdef".into());
        map(
            &mut e,
            vec![Key::Char('\x7f'), Key::Char('z')],
            vec![Key::Char('2'), Key::Char('x')],
        );
        map(&mut e, vec![Key::Backspace], vec![Key::Char('x')]);
        let effects = e.handle(terminal("\x7f", Key::Backspace));
        assert_eq!(e.buffer().text(), "abcdef");
        if timeout {
            let id = effects
                .into_iter()
                .find_map(|effect| {
                    if let Effect::SetTimer { id, .. } = effect {
                        Some(id)
                    } else {
                        None
                    }
                })
                .unwrap();
            e.handle(Event::Timer(id));
        } else {
            e.handle(Event::Key(Key::Char('l')));
        }
        assert_eq!(e.buffer().text(), if timeout { "abcdef" } else { "bcdef" });
    }
}
#[test]
fn matching_raw_prefix_invalidates_the_partially_consumed_candidate() {
    let mut e = Editor::with_text("abcdef".into());
    map(&mut e, vec![Key::Char('a')], vec![Key::Char('x')]);
    map(
        &mut e,
        vec![Key::Left],
        vec![Key::Char('2'), Key::Char('x')],
    );
    e.handle(terminal("al", Key::Left));
    assert_eq!(e.buffer().text(), "bcdef");
    assert_eq!(e.cursor(), (0, 1));
}
#[test]
fn typed_macro_records_the_selected_representation() {
    for raw_mapping in [false, true] {
        let mut e = Editor::with_text("abcdef".into());
        if raw_mapping {
            map(
                &mut e,
                vec![Key::Char('a'), Key::Char('b')],
                vec![Key::Char('x')],
            );
        }
        e.handle(Event::Key(Key::Char('q')));
        e.handle(Event::Key(Key::Char('r')));
        e.handle(terminal("ab", Key::Left));
        e.handle(Event::Key(Key::Char('q')));
        let register = e
            .register(rv_engine::RegisterName::new('r').unwrap())
            .unwrap();
        assert_eq!(
            register.text.to_bytes(),
            if raw_mapping {
                b"ab".to_vec()
            } else {
                vec![128, b'k', b'l']
            }
        );
    }
}

#[test]
fn received_visual_object_prefix_keeps_the_selection_marks() {
    let mut e = Editor::with_text("abc".into());
    e.handle(Event::Key(Key::Char('v')));
    e.handle(terminal("\x1b[777;2~", Key::received_character('a', 2)));
    e.handle(Event::Key(Key::Escape));
    assert_eq!(e.buffer().mark('<'), None);
    assert!(matches!(e.mode(), rv_engine::Mode::Visual { .. }));
    e.handle(Event::Key(Key::Escape));
    assert_eq!(
        e.buffer().mark('<'),
        Some(rv_core::Pos { line: 0, byte: 0 })
    );
    assert_eq!(
        e.buffer().mark('>'),
        Some(rv_core::Pos { line: 0, byte: 0 })
    );
}

#[test]
fn failed_longer_raw_mapping_checks_termcode_before_shorter_complete_mapping() {
    let mut e = Editor::with_text("abcdef".into());
    map(&mut e, vec![Key::Char('a')], vec![Key::Char('x')]);
    map(
        &mut e,
        vec![Key::Char('a'), Key::Char('z')],
        vec![Key::Char('x')],
    );
    map(
        &mut e,
        vec![Key::Left],
        vec![Key::Char('2'), Key::Char('x')],
    );
    e.handle(terminal("al", Key::Left));
    assert_eq!(e.buffer().text(), "cdef");
}

fn fragment(id: u64, raw: &str, candidate: rv_engine::TerminalCandidate) -> Event {
    Event::TerminalFragment {
        id,
        raw: raw.chars().map(Key::Char).collect(),
        candidate,
    }
}

#[test]
fn pending_terminal_raw_mapping_executes_and_reports_consumption_immediately() {
    let mut e = Editor::with_text("abcdef".into());
    e.observe_input_buffer();
    map(&mut e, vec![Key::Char('a')], vec![Key::Char('x')]);
    e.handle(fragment(7, "a", rv_engine::TerminalCandidate::Pending));
    assert_eq!(e.buffer().text(), "bcdef");
    assert!(
        e.take_input_buffer_events()
            .unwrap()
            .iter()
            .any(|event| matches!(
                event,
                rv_engine::InputBufferEvent::TerminalConsumed { id: 7, count: 1 }
            ))
    );
}

#[test]
fn pending_terminal_waits_without_scheduling_a_runnable_loop_then_maps_its_candidate() {
    let mut e = Editor::with_text("abcdef".into());
    map(
        &mut e,
        vec![Key::Left],
        vec![Key::Char('2'), Key::Char('x')],
    );
    let effects = e.handle(fragment(1, "a", rv_engine::TerminalCandidate::Pending));
    assert!(effects.is_empty());
    assert!(e.input_buffer_needs_key());
    assert_eq!(e.buffer().text(), "abcdef");
    e.handle(fragment(
        1,
        "l",
        rv_engine::TerminalCandidate::Complete(Key::Left),
    ));
    assert_eq!(e.buffer().text(), "cdef");
}

#[test]
fn longer_mapping_wait_retains_the_pending_candidate_across_fragments() {
    let mut e = Editor::with_text("abcdef".into());
    map(&mut e, vec![Key::Char('a')], vec![Key::Char('x')]);
    map(
        &mut e,
        vec![Key::Char('a'), Key::Char('z')],
        vec![Key::Char('x')],
    );
    map(
        &mut e,
        vec![Key::Left],
        vec![Key::Char('2'), Key::Char('x')],
    );
    let effects = e.handle(fragment(2, "a", rv_engine::TerminalCandidate::Pending));
    assert!(
        effects
            .iter()
            .any(|effect| matches!(effect, Effect::SetTimer { .. }))
    );
    assert_eq!(e.buffer().text(), "abcdef");
    e.handle(fragment(
        2,
        "l",
        rv_engine::TerminalCandidate::Complete(Key::Left),
    ));
    assert_eq!(e.buffer().text(), "cdef");
}

#[test]
fn mapping_timeout_consumes_pending_raw_without_waiting_for_the_code() {
    let mut e = Editor::with_text("abcdef".into());
    e.observe_input_buffer();
    map(
        &mut e,
        vec![Key::Char('\x7f'), Key::Char('z')],
        vec![Key::Char('x')],
    );
    let effects = e.handle(fragment(3, "\x7f", rv_engine::TerminalCandidate::Pending));
    let id = effects
        .into_iter()
        .find_map(|effect| match effect {
            Effect::SetTimer { id, .. } => Some(id),
            _ => None,
        })
        .unwrap();
    e.handle(Event::Timer(id));
    assert_eq!(e.buffer().text(), "abcdef");
    assert!(e.queued_keys().next().is_none());
    assert!(
        e.take_input_buffer_events()
            .unwrap()
            .iter()
            .any(|event| matches!(
                event,
                rv_engine::InputBufferEvent::TerminalConsumed { id: 3, count: 1 }
            ))
    );
}

#[test]
fn a_partly_consumed_pending_segment_can_be_rebased_to_a_new_candidate() {
    let mut e = Editor::with_text("abcdef".into());
    e.observe_input_buffer();
    map(&mut e, vec![Key::Char('a')], vec![Key::Char('x')]);
    map(
        &mut e,
        vec![Key::Left],
        vec![Key::Char('2'), Key::Char('x')],
    );
    e.handle(fragment(4, "ab", rv_engine::TerminalCandidate::Pending));
    assert_eq!(e.buffer().text(), "bcdef");
    assert_eq!(e.queued_keys().count(), 1);
    e.handle(fragment(
        4,
        "c",
        rv_engine::TerminalCandidate::Complete(Key::Left),
    ));
    assert_eq!(e.buffer().text(), "def");
    let consumed: usize = e
        .take_input_buffer_events()
        .unwrap()
        .iter()
        .filter_map(|event| match event {
            rv_engine::InputBufferEvent::TerminalConsumed { id: 4, count } => Some(*count),
            _ => None,
        })
        .sum();
    assert_eq!(consumed, 3);
}

#[test]
fn terminal_timeout_can_release_the_retained_raw_without_new_keys() {
    let mut e = Editor::with_text("abcdef".into());
    e.handle(fragment(5, "a", rv_engine::TerminalCandidate::Pending));
    assert_eq!(e.mode(), rv_engine::Mode::Normal);
    e.handle(fragment(5, "", rv_engine::TerminalCandidate::Literal));
    assert_eq!(e.mode(), rv_engine::Mode::Insert);
    assert!(e.queued_keys().next().is_none());
}

#[test]
fn pending_macro_records_only_the_representation_that_was_consumed() {
    for raw_mapping in [false, true] {
        let mut e = Editor::with_text("abcdef".into());
        if raw_mapping {
            map(&mut e, vec![Key::Char('a')], vec![Key::Char('x')]);
        }
        e.handle(Event::Key(Key::Char('q')));
        e.handle(Event::Key(Key::Char('r')));
        e.handle(fragment(6, "a", rv_engine::TerminalCandidate::Pending));
        if !raw_mapping {
            e.handle(fragment(
                6,
                "l",
                rv_engine::TerminalCandidate::Complete(Key::Left),
            ));
        }
        e.handle(Event::Key(Key::Char('q')));
        let value = e
            .register(rv_engine::RegisterName::new('r').unwrap())
            .unwrap();
        assert_eq!(
            value.text.to_bytes(),
            if raw_mapping {
                b"a".to_vec()
            } else {
                vec![128, b'k', b'l']
            }
        );
    }
}

#[test]
fn reparsed_literal_and_pending_code_preserve_macro_and_raw_buffer_ownership() {
    use rv_engine::{InputBufferEvent, RegisterName, TerminalCandidate, TerminalInputPiece};
    let mut e = Editor::with_text("abcdef".into());
    e.observe_input_buffer();
    map(&mut e, vec![Key::Char('a')], vec![Key::Char('x')]);
    map(
        &mut e,
        vec![Key::Left],
        vec![Key::Char('2'), Key::Char('x')],
    );
    e.handle(Event::Key(Key::Char('q')));
    e.handle(Event::Key(Key::Char('r')));
    e.handle(fragment(1, "abc", TerminalCandidate::Pending));
    e.take_input_buffer_events();
    e.handle(Event::ReparseTerminalInput {
        id: 1,
        pieces: vec![
            TerminalInputPiece {
                id: 2,
                raw: vec![Key::Char('b')],
                candidate: TerminalCandidate::Literal,
            },
            TerminalInputPiece {
                id: 3,
                raw: vec![Key::Char('c')],
                candidate: TerminalCandidate::Pending,
            },
        ],
    });
    assert!(e.input_buffer_needs_key());
    let events = e.take_input_buffer_events().unwrap();
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, InputBufferEvent::SplitTerminal(_)))
    );
    assert!(events.iter().any(|event| matches!(
        event,
        InputBufferEvent::TerminalConsumed { id: 2, count: 1 }
    )));
    e.handle(fragment(3, "x", TerminalCandidate::Complete(Key::Left)));
    e.handle(Event::Key(Key::Char('q')));
    assert_eq!(e.buffer().text(), "def");
    assert_eq!(
        e.register(RegisterName::new('r').unwrap())
            .unwrap()
            .text
            .to_bytes(),
        vec![b'a', b'b', 128, b'k', b'l']
    );
}

#[test]
fn partial_consumption_of_a_completed_token_waits_for_suffix_reparse() {
    use rv_engine::{TerminalCandidate, TerminalInputPiece};
    let mut e = Editor::with_text("abcdef".into());
    map(&mut e, vec![Key::Char('a')], vec![Key::Char('x')]);
    e.handle(fragment(11, "al", TerminalCandidate::Complete(Key::Left)));
    assert_eq!(e.buffer().text(), "bcdef");
    assert!(e.input_buffer_needs_key());
    assert_eq!(
        e.queued_keys().map(|key| key.key).collect::<Vec<_>>(),
        vec![Key::Char('l')]
    );
    e.handle(Event::ReparseTerminalInput {
        id: 11,
        pieces: vec![TerminalInputPiece {
            id: 12,
            raw: vec![Key::Char('l')],
            candidate: TerminalCandidate::Literal,
        }],
    });
    assert_eq!(e.cursor(), (0, 1));
    assert!(e.queued_keys().next().is_none());
}

#[test]
fn pending_candidate_suffix_reparse_blocks_raw_mapping_lookahead() {
    use rv_engine::{TerminalCandidate, TerminalInputPiece};
    let mut e = Editor::with_text("abcdef".into());
    for lhs in ["a", "b", "bz"] {
        map(
            &mut e,
            lhs.chars().map(Key::Char).collect(),
            vec![Key::Char('x')],
        );
    }
    map(
        &mut e,
        vec![Key::Right],
        vec![Key::Char('2'), Key::Char('x')],
    );
    e.handle(fragment(21, "abc", TerminalCandidate::Pending));
    assert_eq!(e.buffer().text(), "bcdef");
    e.handle(Event::ReparseTerminalInput {
        id: 21,
        pieces: vec![TerminalInputPiece {
            id: 22,
            raw: "bc".chars().map(Key::Char).collect(),
            candidate: TerminalCandidate::Complete(Key::Right),
        }],
    });
    assert_eq!(e.buffer().text(), "def");
}

#[test]
fn pending_candidate_checks_longer_failure_before_short_mapping() {
    use rv_engine::TerminalCandidate;
    let mut e = Editor::with_text("abcdef".into());
    for lhs in ["a", "az"] {
        map(
            &mut e,
            lhs.chars().map(Key::Char).collect(),
            vec![Key::Char('x')],
        );
    }
    map(
        &mut e,
        vec![Key::Left],
        vec![Key::Char('2'), Key::Char('x')],
    );
    e.handle(fragment(23, "ab", TerminalCandidate::Pending));
    assert_eq!(e.buffer().text(), "abcdef");
    assert!(e.input_buffer_needs_key());
    e.handle(fragment(23, "c", TerminalCandidate::Complete(Key::Left)));
    assert_eq!(e.buffer().text(), "cdef");
}

#[test]
fn entering_visual_discards_the_previous_status_message() {
    let mut e = Editor::with_text("abcdef".into());
    e.report_text_cursor_message("previous status".into());
    e.handle(Event::Key(Key::Char('v')));
    assert_eq!(e.message(), None);
    e.handle(Event::Key(Key::Char('d')));
    assert_eq!(e.message(), None);
    assert_eq!(e.buffer().text(), "bcdef");
}
