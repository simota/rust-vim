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
