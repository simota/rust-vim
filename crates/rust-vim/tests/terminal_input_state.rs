use rust_vim::input::InputState;
use rv_engine::{Editor, Effect, Event, Key, TimerId};
use rv_tui::{DecodedInput, KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;
fn literal(code: KeyCode) -> DecodedInput {
    DecodedInput::Key(KeyEvent::new(code, KeyModifiers::NONE))
}
fn timer(effect: Option<Effect>) -> (TimerId, Duration) {
    match effect.unwrap() {
        Effect::SetTimer { id, after } => (id, after),
        other => panic!("unexpected effect: {other:?}"),
    }
}
#[test]
fn default_escape_suffix_is_resolved_without_alt_or_a_second_engine_wait() {
    let mut editor = Editor::default();
    let mut input = InputState::default();
    input.refresh(&editor);
    input.push(b"\x1b");
    let (id, after) = timer(input.timer(&mut editor));
    assert_eq!(after, Duration::from_millis(1000));
    assert_eq!(input.pop(), None);
    input.push(b":");
    assert!(input.timer(&mut editor).is_none());
    assert_eq!(input.pop(), Some(literal(KeyCode::Esc)));
    assert_eq!(input.pop(), Some(literal(KeyCode::Char(':'))));
    assert!(!input.expire(id));
}
#[test]
fn explicit_alt_and_pending_setting_removal_use_the_actual_code_table() {
    let mut editor = Editor::default();
    editor.set_terminal_code([242, 248], b"\x1bx".to_vec());
    editor.set_ttimeoutlen(Duration::from_millis(20));
    let mut input = InputState::default();
    input.refresh(&editor);
    input.push(b"\x1b");
    let (id, after) = timer(input.timer(&mut editor));
    assert_eq!(after, Duration::from_millis(20));
    input.push(b"x");
    assert!(input.timer(&mut editor).is_none());
    assert_eq!(
        input.pop(),
        Some(DecodedInput::RawTermcode {
            bytes: b"\x1bx".to_vec(),
            decoded: Box::new(DecodedInput::Termcode {
                name: [242, 248],
                modifiers: KeyModifiers::NONE
            })
        })
    );
    assert!(!input.expire(id));
    editor.set_terminal_code([242, 248], b"\x1bxy".to_vec());
    input.refresh(&editor);
    input.push(b"\x1bx");
    let (id, _) = timer(input.timer(&mut editor));
    editor.set_terminal_code([242, 248], vec![]);
    input.refresh(&editor);
    assert!(input.timer(&mut editor).is_none());
    assert_eq!(input.pop(), Some(literal(KeyCode::Esc)));
    assert_eq!(input.pop(), Some(literal(KeyCode::Char('x'))));
    assert!(!input.expire(id));
}
#[test]
fn raw_timers_share_engine_ids_and_stale_expirations_preserve_new_prefixes() {
    let mut editor = Editor::default();
    let old = match editor.handle(Event::TerminalKey(Key::Escape))[0] {
        Effect::SetTimer { id, .. } => id,
        _ => panic!(),
    };
    let mut input = InputState::default();
    input.refresh(&editor);
    input.push(b"\x1b");
    let (first, _) = timer(input.timer(&mut editor));
    assert!(first.0 > old.0);
    input.push(b"[");
    let (second, _) = timer(input.timer(&mut editor));
    assert!(second.0 > first.0);
    assert!(!input.expire(first));
    assert_eq!(input.pop(), None);
    assert!(input.expire(second));
    assert_eq!(input.pop(), Some(literal(KeyCode::Esc)));
    assert_eq!(input.pop(), Some(literal(KeyCode::Char('['))));
    assert!(input.timer(&mut editor).is_none());
}
#[test]
fn utf8_and_invalid_bytes_are_lossless_and_do_not_request_termcode_deadlines() {
    let mut editor = Editor::default();
    let mut input = InputState::default();
    input.refresh(&editor);
    input.push(&[0xe6]);
    assert!(input.timer(&mut editor).is_none());
    assert_eq!(input.pop(), None);
    input.push(&[0x97, 0xa5, 0xff, 0xc3]);
    assert_eq!(input.pop(), Some(literal(KeyCode::Char('日'))));
    assert_eq!(input.pop(), Some(DecodedInput::InvalidByte(255)));
    assert!(input.timer(&mut editor).is_none());
    input.finish();
    assert_eq!(input.pop(), Some(DecodedInput::InvalidByte(195)));
}
#[test]
fn refresh_is_idempotent_and_keeps_a_live_deadline_for_an_unchanged_table() {
    let mut editor = Editor::default();
    let mut input = InputState::default();
    input.refresh(&editor);
    input.push(b"\x1b");
    let (id, _) = timer(input.timer(&mut editor));
    input.refresh(&editor);
    assert!(input.timer(&mut editor).is_none());
    assert!(input.expire(id));
    assert_eq!(input.pop(), Some(literal(KeyCode::Esc)));
}
#[test]
fn disabled_terminal_and_mapping_timeouts_keep_the_prefix_until_input_arrives() {
    let mut editor = Editor::default();
    editor
        .set_option("timeout", rv_engine::OptionValue::Bool(false))
        .unwrap();
    editor
        .set_option("ttimeout", rv_engine::OptionValue::Bool(false))
        .unwrap();
    let mut input = InputState::default();
    input.refresh(&editor);
    input.push(b"\x1b");
    assert!(input.timer(&mut editor).is_none());
    assert_eq!(input.pop(), None);
    editor
        .set_option("ttimeout", rv_engine::OptionValue::Bool(true))
        .unwrap();
    editor.set_ttimeoutlen(Duration::from_millis(7));
    input.refresh(&editor);
    let (_, after) = timer(input.timer(&mut editor));
    assert_eq!(after, Duration::from_millis(7));
    input.push(b":");
    assert_eq!(input.pop(), Some(literal(KeyCode::Esc)));
    assert_eq!(input.pop(), Some(literal(KeyCode::Char(':'))));
}
#[test]
fn native_character_collection_consumes_the_declared_width_before_validation() {
    let mut editor = Editor::default();
    let mut input = InputState::default();
    input.refresh(&editor);
    input.push(b"\xc3(");
    assert_eq!(input.pop(), Some(DecodedInput::InvalidByte(195)));
    assert_eq!(input.pop(), None);
    input.push(&[0xc1, 0x80]);
    assert_eq!(input.pop(), Some(literal(KeyCode::Char('@'))));
    assert!(input.timer(&mut editor).is_none());
}
