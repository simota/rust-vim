use rv_core::{FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key, KeySource, Mode, QueuedKey};
fn queued(key: Key, source: KeySource, remap: bool) -> QueuedKey {
    QueuedKey { key, source, remap }
}
#[test]
fn one_queue_preserves_order_source_and_remap_across_loading() {
    let mut editor = Editor::default();
    let Effect::LoadFile { request, .. } = editor.open_file("file".into()).remove(0) else {
        panic!()
    };
    let keys = vec![
        queued(Key::Char('i'), KeySource::Typed, true),
        queued(Key::Char('M'), KeySource::Mapped, false),
        queued(Key::Char('R'), KeySource::Macro, true),
        queued(Key::Escape, KeySource::Script, false),
    ];
    assert!(editor.handle(Event::Input(keys.clone())).is_empty());
    assert_eq!(editor.queued_keys().copied().collect::<Vec<_>>(), keys);
    assert_eq!(editor.buffer().text(), "");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            text: "file".into(),
            options: FileOptions::default(),
            roundtrip_warning: false,
            meta: None,
            recovery: None,
        }),
    });
    assert_eq!(editor.buffer().text(), "MRfile");
    assert_eq!(editor.mode(), Mode::Normal);
    assert_eq!(editor.input_context(), keys.last().copied());
    assert_eq!(editor.queued_keys().count(), 0);
}
#[test]
fn prepending_replay_keeps_its_order_and_mode_changes_apply_to_following_keys() {
    let mut editor = Editor::default();
    editor.prepend_keys(vec![
        queued(Key::Char('i'), KeySource::Macro, true),
        queued(Key::Char('A'), KeySource::Macro, true),
    ]);
    editor.handle(Event::Input(vec![
        QueuedKey::typed(Key::Char('B')),
        QueuedKey::typed(Key::Escape),
    ]));
    assert_eq!(editor.buffer().text(), "AB");
    assert_eq!(editor.mode(), Mode::Normal);
}
#[test]
fn quit_stops_the_remaining_batch_and_semantic_keys_are_typed() {
    let mut editor = Editor::default();
    editor.handle(Event::Key(Key::Char('l')));
    assert_eq!(
        editor.input_context(),
        Some(QueuedKey::typed(Key::Char('l')))
    );
    let input = ":q!\niX"
        .chars()
        .map(|c| QueuedKey::typed(if c == '\n' { Key::Enter } else { Key::Char(c) }))
        .collect();
    assert_eq!(editor.handle(Event::Input(input)), vec![Effect::Quit]);
    assert_eq!(editor.buffer().text(), "");
    assert_eq!(editor.queued_keys().count(), 0);
}
#[test]
fn loading_a_new_buffer_resets_a_partially_parsed_command() {
    let mut editor = Editor::with_text("old".into());
    editor.handle(Event::Key(Key::Char('2')));
    let Effect::LoadFile { request, .. } = editor.open_file("new".into()).remove(0) else {
        panic!()
    };
    editor.handle(Event::Input(vec![QueuedKey::typed(Key::Char('l'))]));
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            text: "abcdef".into(),
            options: FileOptions::default(),
            roundtrip_warning: false,
            meta: None,
            recovery: None,
        }),
    });
    assert_eq!(editor.cursor(), (0, 1));
}
