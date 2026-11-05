use rv_engine::{Editor, Effect, Event, Key, TimerId};

#[test]
fn quit_requests_an_effect() {
    let mut editor = Editor::default();
    assert_eq!(
        editor.handle(Event::Key(Key::Char('q'))),
        vec![Effect::Quit]
    );
}

#[test]
fn resize_updates_dimensions_without_effects() {
    let mut editor = Editor::default();
    assert!(
        editor
            .handle(Event::Resize {
                cols: 120,
                rows: 40
            })
            .is_empty()
    );
    assert_eq!(editor.dimensions(), (120, 40));
}

#[test]
fn unknown_timer_does_not_change_editor() {
    let mut editor = Editor::default();
    assert!(editor.handle(Event::Timer(TimerId(7))).is_empty());
    assert_eq!(editor.dimensions(), (80, 24));
}
