use rv_engine::{Editor, Effect, Event, Key, Mode};

fn insert_editor() -> Editor {
    let mut editor = Editor::default();
    editor.set_ttimeoutlen(std::time::Duration::from_millis(100));
    editor.handle(Event::Key(Key::Char('i')));
    editor
}
#[test]
fn terminal_escape_waits_for_timer_without_blocking_handle() {
    let mut editor = insert_editor();
    let Effect::SetTimer { id, after } = editor.handle(Event::TerminalKey(Key::Escape)).remove(0)
    else {
        panic!();
    };
    assert_eq!(after, std::time::Duration::from_millis(100));
    assert_eq!(editor.mode(), Mode::Insert);
    editor.handle(Event::Resize { cols: 90, rows: 30 });
    assert_eq!(editor.dimensions(), (90, 30));
    editor.handle(Event::Timer(id));
    assert_eq!(editor.mode(), Mode::Normal);
}
#[test]
fn following_character_forms_alt_and_cancels_escape_timer() {
    let mut editor = insert_editor();
    let Effect::SetTimer { id, .. } = editor.handle(Event::TerminalKey(Key::Escape)).remove(0)
    else {
        panic!();
    };
    editor.handle(Event::TerminalKey(Key::Char('x')));
    editor.handle(Event::Timer(id));
    assert_eq!(editor.mode(), Mode::Insert);
    assert_eq!(editor.buffer().text(), "ø");
    editor.handle(Event::TerminalKey(Key::Char('y')));
    assert_eq!(editor.buffer().text(), "øy");
}
#[test]
fn expiry_makes_following_character_a_normal_command() {
    let mut editor = insert_editor();
    editor.handle(Event::Key(Key::Char('a')));
    let Effect::SetTimer { id, .. } = editor.handle(Event::TerminalKey(Key::Escape)).remove(0)
    else {
        panic!();
    };
    editor.handle(Event::Timer(id));
    editor.handle(Event::TerminalKey(Key::Char('x')));
    assert_eq!(editor.mode(), Mode::Normal);
    assert_eq!(editor.buffer().text(), "");
}

#[test]
fn repeated_escape_and_custom_timeout_use_distinct_timers() {
    let mut editor = insert_editor();
    editor.set_ttimeoutlen(std::time::Duration::from_millis(25));
    let Effect::SetTimer { id: first, after } =
        editor.handle(Event::TerminalKey(Key::Escape)).remove(0)
    else {
        panic!();
    };
    assert_eq!(after, std::time::Duration::from_millis(25));
    let Effect::SetTimer { id: second, .. } =
        editor.handle(Event::TerminalKey(Key::Escape)).remove(0)
    else {
        panic!();
    };
    assert_ne!(first, second);
    assert_eq!(editor.mode(), Mode::Normal);
    editor.handle(Event::Timer(first));
    editor.handle(Event::Timer(second));
    assert_eq!(editor.mode(), Mode::Normal);
}

#[test]
fn default_timeout_matches_vim_and_can_follow_timeoutlen() {
    let mut editor = Editor::default();
    let Effect::SetTimer { id, after } = editor.handle(Event::TerminalKey(Key::Escape)).remove(0)
    else {
        panic!();
    };
    assert_eq!(after, std::time::Duration::from_millis(1000));
    editor.handle(Event::Timer(id));
    editor.set_timeoutlen(std::time::Duration::from_millis(250));
    let Effect::SetTimer { after, .. } = editor.handle(Event::TerminalKey(Key::Escape)).remove(0)
    else {
        panic!();
    };
    assert_eq!(after, std::time::Duration::from_millis(250));
}

#[test]
fn alt_control_keys_are_not_plain_enter_or_backspace() {
    for (key, expected) in [
        (Key::Enter, "\u{8d}"),
        (Key::Backspace, "ÿ"),
        (Key::Char('\t'), "\u{89}"),
    ] {
        let mut editor = insert_editor();
        let Effect::SetTimer { id, .. } = editor.handle(Event::TerminalKey(Key::Escape)).remove(0)
        else {
            panic!();
        };
        editor.handle(Event::TerminalKey(key));
        editor.handle(Event::Timer(id));
        assert_eq!(editor.mode(), Mode::Insert);
        assert_eq!(editor.buffer().text(), expected);
    }
}
