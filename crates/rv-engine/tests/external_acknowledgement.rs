use rv_engine::{Editor, InputBufferEvent, Key, KeySource, QueuedKey};

#[test]
fn replayed_acknowledgement_preserves_source_remap_and_the_remaining_queue() {
    for source in [KeySource::Mapped, KeySource::Macro, KeySource::Script] {
        for remap in [false, true] {
            let mut editor = Editor::default();
            editor.observe_input_buffer();
            let keys = vec![
                QueuedKey {
                    key: Key::Char('Q'),
                    source,
                    remap,
                },
                QueuedKey {
                    key: Key::Char('x'),
                    source,
                    remap,
                },
            ];
            editor.prepend_keys(keys.clone());
            assert!(editor.acknowledge_generated_input());
            assert_eq!(editor.queued_keys().copied().collect::<Vec<_>>(), keys);
            assert!(editor.take_input_buffer_events().unwrap().is_empty());
        }
    }
}

#[test]
fn consumed_acknowledgements_notify_once_and_scroll_keys_keep_waiting() {
    for key in [
        Key::Enter,
        Key::Char('\n'),
        Key::Char(' '),
        Key::Char('\x03'),
    ] {
        let mut editor = Editor::default();
        editor.observe_input_buffer();
        let input = QueuedKey {
            key,
            source: KeySource::Mapped,
            remap: false,
        };
        editor.prepend_keys(vec![input]);
        assert!(editor.acknowledge_generated_input());
        assert!(editor.queued_keys().next().is_none());
        let events = editor.take_input_buffer_events().unwrap();
        assert!(
            matches!(events.as_slice(), [InputBufferEvent::Consume(actual)] if *actual == input)
        );
        assert!(!editor.acknowledge_generated_input());
        assert!(editor.take_input_buffer_events().unwrap().is_empty());
    }
    let mut editor = Editor::default();
    editor.observe_input_buffer();
    editor.prepend_keys(
        "bkug"
            .chars()
            .map(|c| QueuedKey {
                key: Key::Char(c),
                source: KeySource::Macro,
                remap: true,
            })
            .collect(),
    );
    assert!(!editor.acknowledge_generated_input());
    assert!(editor.queued_keys().next().is_none());
    assert_eq!(editor.take_input_buffer_events().unwrap().len(), 4);
    editor.prepend_keys(vec![QueuedKey::typed(Key::Char('x'))]);
    assert!(!editor.acknowledge_generated_input());
    assert_eq!(editor.queued_keys().count(), 1);
}

#[test]
fn special_acknowledgements_match_native_replay_and_scroll_rules() {
    use rv_engine::ExternalAcknowledgement::{Ignore, Replay};
    assert_eq!(Key::Up.external_acknowledgement(), Ignore);
    assert_eq!(
        Key::Special {
            name: *b"kP",
            modifiers: 0
        }
        .external_acknowledgement(),
        Ignore
    );
    assert_eq!(Key::Escape.external_acknowledgement(), Replay);
    let mut editor = Editor::default();
    editor.prepend_keys(
        vec![
            Key::Up,
            Key::Special {
                name: *b"kP",
                modifiers: 0,
            },
            Key::Escape,
        ]
        .into_iter()
        .map(|key| QueuedKey {
            key,
            source: KeySource::Mapped,
            remap: true,
        })
        .collect(),
    );
    assert!(editor.acknowledge_generated_input());
    assert_eq!(
        editor
            .queued_keys()
            .map(|input| input.key)
            .collect::<Vec<_>>(),
        vec![Key::Escape]
    );
}

#[test]
fn nomore_replays_scroll_responses_without_consuming_the_generated_segment() {
    for key in [
        Key::Char('b'),
        Key::Char('k'),
        Key::Char('u'),
        Key::Char('g'),
        Key::Up,
        Key::Special {
            name: *b"kP",
            modifiers: 0,
        },
    ] {
        for source in [KeySource::Mapped, KeySource::Macro, KeySource::Script] {
            for remap in [false, true] {
                let mut editor = Editor::default();
                editor
                    .set_option("more", rv_engine::OptionValue::Bool(false))
                    .unwrap();
                editor.observe_input_buffer();
                let input = QueuedKey { key, source, remap };
                editor.prepend_keys(vec![input]);
                assert!(editor.acknowledge_generated_input(), "{key:?}");
                assert_eq!(
                    editor.queued_keys().copied().collect::<Vec<_>>(),
                    vec![input]
                );
                assert!(editor.take_input_buffer_events().unwrap().is_empty());
            }
        }
    }
}
