use rv_engine::{Editor, Effect, Event, Key, MappingMode, TimerId};
use std::time::Duration;
fn keys(s: &str) -> Vec<Key> {
    s.chars().map(Key::Char).collect()
}
#[test]
fn incomplete_prefix_requests_timeout_and_new_input_invalidates_the_old_timer() {
    let mut e = Editor::with_text("abc".into());
    e.set_timeoutlen(Duration::from_millis(25));
    e.set_mapping(&[MappingMode::Normal], keys("lq"), keys("x"), true)
        .unwrap();
    let effects = e.handle(Event::Key(Key::Char('l')));
    let [Effect::SetTimer { id, after }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let id = *id;
    assert_eq!(*after, Duration::from_millis(25));
    assert_eq!(e.buffer().text(), "abc");
    e.handle(Event::Key(Key::Char('q')));
    assert_eq!(e.buffer().text(), "bc");
    assert!(e.handle(Event::Timer(id)).is_empty());
    assert_eq!(e.buffer().text(), "bc");
}
#[test]
fn timeout_chooses_the_longest_complete_mapping_or_the_literal_prefix() {
    for exact in [false, true] {
        let mut e = Editor::with_text("abc".into());
        e.set_mapping(&[MappingMode::Normal], keys("lq"), keys("2x"), true)
            .unwrap();
        if exact {
            e.set_mapping(&[MappingMode::Normal], keys("l"), keys("x"), true)
                .unwrap();
        }
        let effects = e.handle(Event::Key(Key::Char('l')));
        let [Effect::SetTimer { id, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        e.handle(Event::Timer(*id));
        assert_eq!(e.buffer().text(), if exact { "bc" } else { "abc" });
        assert_eq!(e.cursor(), if exact { (0, 0) } else { (0, 1) });
        assert_eq!(e.queued_keys().count(), 0);
    }
}
#[test]
fn a_normal_completion_barrier_does_not_wait_for_physical_input() {
    let mut e = Editor::with_text("abc".into());
    e.set_mapping(&[MappingMode::Normal], keys("lq"), keys("x"), true)
        .unwrap();
    e.execute_normal("l", None, true, "").unwrap();
    let effects = e.handle(Event::ContinueInput);
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::SetTimer { .. }))
    );
    assert_eq!(e.cursor(), (0, 1));
    assert_eq!(e.queued_keys().count(), 0);
}
#[test]
fn recursion_yields_then_reports_an_error_and_interrupt_cancels_prefix_waiting() {
    let mut e = Editor::with_text("abc".into());
    e.set_mapping(&[MappingMode::Normal], keys("Q"), keys("W"), true)
        .unwrap();
    e.set_mapping(&[MappingMode::Normal], keys("W"), keys("Q"), true)
        .unwrap();
    let mut effects = e.handle(Event::Key(Key::Char('Q')));
    assert!(effects.contains(&Effect::ContinueInput));
    for _ in 0..8 {
        if !effects.contains(&Effect::ContinueInput) {
            break;
        }
        effects = e.handle(Event::ContinueInput);
    }
    assert!(e.message().unwrap().contains("再帰"));
    assert_eq!(e.queued_keys().count(), 0);
    let mut e = Editor::with_text("abc".into());
    e.set_mapping(&[MappingMode::Normal], keys("lq"), keys("x"), true)
        .unwrap();
    let effects = e.handle(Event::Key(Key::Char('l')));
    let [Effect::SetTimer { id, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let id = *id;
    e.handle(Event::Key(Key::Char('\x03')));
    assert_eq!(e.queued_keys().count(), 0);
    assert!(e.handle(Event::Timer(id)).is_empty());
    assert!(e.handle(Event::Timer(TimerId(id.0 + 1))).is_empty());
    assert_eq!(e.buffer().text(), "abc");
}

#[test]
fn lhs_length_uses_native_encoded_bytes_including_special_byte_escaping() {
    for (c, accepted) in [('λ', 25), ('日', 16), ('😀', 8), ('\u{80}', 12)] {
        let mut e = Editor::with_text("abc".into());
        e.set_mapping(
            &[MappingMode::Normal],
            vec![Key::Char(c); accepted],
            keys("x"),
            true,
        )
        .unwrap();
        assert!(
            e.set_mapping(
                &[MappingMode::Normal],
                vec![Key::Char(c); accepted + 1],
                keys("x"),
                true
            )
            .is_err(),
            "{c:?}"
        );
    }
    let mut e = Editor::with_text("abc".into());
    e.set_mapping(
        &[MappingMode::Normal],
        keys("l"),
        vec![Key::Char('λ'); 26],
        true,
    )
    .unwrap();
    assert!(
        e.remove_mapping(&[MappingMode::Normal], &vec![Key::Char('λ'); 26])
            .is_err()
    );
    assert_eq!(e.mapping_definitions(MappingMode::Normal).len(), 1);
}

#[test]
fn notimeout_keeps_the_prefix_until_another_key_arrives() {
    let mut e = Editor::with_text("abc".into());
    e.set_option("timeout", rv_engine::OptionValue::Bool(false))
        .unwrap();
    e.set_option("timeoutlen", rv_engine::OptionValue::Int(0))
        .unwrap();
    e.set_mapping(&[MappingMode::Normal], keys("lq"), keys("x"), true)
        .unwrap();
    assert!(e.handle(Event::Key(Key::Char('l'))).is_empty());
    e.handle(Event::Resize { cols: 90, rows: 30 });
    assert_eq!(e.cursor(), (0, 0));
    assert_eq!(e.queued_keys().count(), 1);
    e.handle(Event::Key(Key::Char('q')));
    assert_eq!(e.buffer().text(), "bc");
    assert_eq!(e.queued_keys().count(), 0);
}

#[test]
fn special_key_lhs_limits_count_the_modifier_and_key_bytes() {
    for (modifiers, accepted, rejected) in [(0, 16, 17), (8, 8, 9)] {
        let mut e = Editor::default();
        let key = Key::from_terminal_code(*b"k1", modifiers);
        assert!(
            e.set_mapping(
                &[MappingMode::Normal],
                vec![key; accepted],
                keys("x"),
                false
            )
            .is_ok()
        );
        assert!(
            e.set_mapping(
                &[MappingMode::Normal],
                vec![key; rejected],
                keys("x"),
                false
            )
            .is_err()
        );
    }
}
