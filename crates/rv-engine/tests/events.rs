use rv_engine::{Editor, Effect, Event, Key, TimerId};

#[test]
fn quit_requests_an_effect() {
    let mut editor = Editor::default();
    editor.handle(Event::Key(Key::Char(':')));
    editor.handle(Event::Key(Key::Char('q')));
    assert_eq!(editor.handle(Event::Key(Key::Enter)), vec![Effect::Quit]);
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

#[test]
fn command_input_can_be_cancelled_and_corrected() {
    let mut editor = Editor::default();
    editor.handle(Event::Key(Key::Char(':')));
    editor.handle(Event::Key(Key::Char('x')));
    assert_eq!(editor.command_line(), Some("x"));
    editor.handle(Event::Key(Key::Backspace));
    assert_eq!(editor.command_line(), Some(""));
    editor.handle(Event::Key(Key::Escape));
    assert_eq!(editor.command_line(), None);
}
