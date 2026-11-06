use rust_vim::search::SearchService;
use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use std::{sync::mpsc, time::Duration};

#[test]
fn real_worker_returns_highlights_for_the_owned_snapshot() {
    let (sender, receiver) = mpsc::channel();
    let service = SearchService::new(sender);
    let mut editor = Editor::with_text("日本 foo\nfoo".into());
    editor.set_option("hls", OptionValue::Bool(true)).unwrap();
    editor.set_search_pattern("foo".into());
    let effects = editor.handle(Event::Resize { cols: 80, rows: 24 });
    let Effect::SearchHighlights(request) = effects.into_iter().next().unwrap() else {
        panic!("search effect")
    };
    service.submit(request);
    editor.handle(
        receiver
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .unwrap(),
    );
    let map = editor.search_highlights().unwrap();
    assert!(!map.contains(0));
    assert!(map.contains(7));
    assert!(map.contains(11));
    editor.handle(Event::Key(Key::Char('x')));
    assert!(editor.search_highlights().is_none());
}

#[test]
fn compile_errors_return_on_the_event_channel_without_command_failure() {
    let (sender, receiver) = mpsc::channel();
    let service = SearchService::new(sender);
    let mut editor = Editor::with_text("foo".into());
    editor.set_option("hls", OptionValue::Bool(true)).unwrap();
    editor.set_search_pattern(r"\(".into());
    let effects = editor.handle(Event::Resize { cols: 80, rows: 24 });
    let Effect::SearchHighlights(request) = effects.into_iter().next().unwrap() else {
        panic!("search effect")
    };
    service.submit(request);
    let event = receiver
        .recv_timeout(Duration::from_secs(5))
        .unwrap()
        .unwrap();
    assert!(matches!(
        &event,
        Event::SearchHighlighted { result: Err(_), .. }
    ));
    assert!(editor.handle(event).is_empty());
    assert!(editor.message().is_none());
}
