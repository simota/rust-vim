use rv_engine::{Editor, Effect, Event, InputBufferEvent, Key, OptionValue, QueuedKey};
use std::rc::Rc;

fn editor(text: &str) -> Editor {
    Editor::with_text(text.into()).with_ex_handler(Rc::new(rv_ex::Executor))
}

fn finish_input(e: &mut Editor, mut effects: Vec<Effect>) {
    while effects.contains(&Effect::ContinueInput) {
        effects = e.handle(Event::ContinueInput);
    }
}

fn keys(e: &mut Editor, keys: Vec<Key>) {
    let effects = e.handle(Event::Input(
        keys.into_iter().map(QueuedKey::typed).collect(),
    ));
    finish_input(e, effects);
}

fn input(e: &mut Editor, text: &str) {
    keys(
        e,
        text.chars()
            .map(|c| match c {
                '\r' => Key::Enter,
                '\x1b' => Key::Escape,
                _ => Key::Char(c),
            })
            .collect(),
    );
}

fn emacskeys(e: &Editor) -> Option<&OptionValue> {
    e.option("emacskeys")
}

#[test]
fn emacskeys_is_off_by_default() {
    assert_eq!(emacskeys(&editor("")), Some(&OptionValue::Bool(false)));
}

#[test]
fn set_forms_change_emacskeys() {
    let mut e = editor("");
    for (command, want) in [
        ("set emacskeys", true),
        ("set noemacskeys", false),
        ("set invemacskeys", true),
        ("set emacskeys!", false),
        ("set emacskeys!", true),
        ("set emacskeys&", false),
    ] {
        e.execute_ex(command);
        assert_eq!(emacskeys(&e), Some(&OptionValue::Bool(want)), "{command}");
    }
}

#[test]
fn query_prints_the_same_shape_as_paste() {
    for on in [false, true] {
        let mut e = editor("");
        if on {
            e.execute_ex("set emacskeys paste");
        }
        e.execute_ex("set paste?");
        let paste = e.message().map(str::to_owned);
        e.execute_ex("set emacskeys?");
        let emacs = e.message().map(str::to_owned);
        assert!(paste.as_deref().is_some_and(|m| m.contains("paste")));
        assert_eq!(
            emacs,
            paste.map(|m| m.replace("paste", "emacskeys")),
            "on={on}"
        );
    }
}

#[test]
fn option_name_completes() {
    for (prefix, want) in [
        ("set emac", "set emacskeys"),
        ("set noemac", "set noemacskeys"),
    ] {
        let mut e = editor("");
        input(&mut e, &format!(":{prefix}\t"));
        assert_eq!(e.command_line(), Some(want));
    }
}

#[test]
fn set_all_ampersand_turns_emacskeys_off() {
    let mut e = editor("");
    e.execute_ex("set emacskeys");
    e.execute_ex("set all&");
    assert_eq!(emacskeys(&e), Some(&OptionValue::Bool(false)));
}

#[test]
fn modeline_cannot_set_emacskeys() {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let mut effects = e.execute_ex("edit body");
    while effects == [Effect::ContinueInput] {
        effects = e.handle(Event::ContinueInput);
    }
    let request = match effects.as_slice() {
        [Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. }] => *request,
        other => panic!("unexpected effects: {other:?}"),
    };
    let text = "vim: set emacskeys:";
    let effects = e.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            text: text.into(),
            options: rv_core::FileOptions::default(),
            meta: Some(rv_core::FileMeta {
                modified: None,
                len: text.len() as u64 + 1,
            }),
            readonly: false,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    finish_input(&mut e, effects);
    assert_eq!(emacskeys(&e), Some(&OptionValue::Bool(false)));
    assert!(
        e.message().is_some_and(|m| m.starts_with("E520:")),
        "{:?}",
        e.message()
    );
}

#[test]
fn option_off_keeps_command_line_ctrl_b_at_line_start() {
    let mut e = editor("");
    input(&mut e, ":ab\x02X");
    assert_eq!(e.command_line(), Some("Xab"));
}

#[test]
fn option_off_keeps_insert_ctrl_a_a_no_op() {
    let mut e = editor("abc");
    input(&mut e, "A\x01X\x1b");
    assert_eq!(e.buffer().text(), "abcX");
}

#[test]
fn meta_mapping_wins_with_the_option_on() {
    let mut e = editor("abc");
    e.execute_ex("set emacskeys");
    e.execute_ex("inoremap <M-f> y");
    input(&mut e, "A");
    keys(&mut e, vec![Key::Alt('f'), Key::Escape]);
    assert_eq!(e.buffer().text(), "abcy");
}

#[test]
fn eight_bit_meta_character_is_still_inserted_with_the_option_on() {
    let mut e = editor("abc");
    e.execute_ex("set emacskeys");
    keys(&mut e, vec![Key::Char('A'), Key::Char('æ'), Key::Escape]);
    assert_eq!(e.buffer().text(), "abcæ");
}

fn consumed_meta_f(e: &mut Editor, prefix: &str) -> Vec<Key> {
    input(e, prefix);
    e.observe_input_buffer();
    keys(e, vec![Key::Alt('f')]);
    e.take_input_buffer_events()
        .expect("observing")
        .into_iter()
        .filter_map(|event| match event {
            InputBufferEvent::Consume(input) => Some(input.key),
            _ => None,
        })
        .collect()
}

#[test]
fn unmapped_meta_f_reaches_insert_unmerged_only_with_the_option_on() {
    for (on, want) in [(true, Key::Alt('f')), (false, Key::Char('æ'))] {
        let mut e = editor("abc");
        e.execute_ex(if on {
            "set emacskeys"
        } else {
            "set noemacskeys"
        });
        assert_eq!(consumed_meta_f(&mut e, "A"), vec![want], "on={on}");
    }
}

#[test]
fn unmapped_meta_f_reaches_the_command_line_unmerged_only_with_the_option_on() {
    for (on, want) in [(true, Key::Alt('f')), (false, Key::Char('æ'))] {
        let mut e = editor("abc");
        e.execute_ex(if on {
            "set emacskeys"
        } else {
            "set noemacskeys"
        });
        assert_eq!(consumed_meta_f(&mut e, ":ab"), vec![want], "on={on}");
    }
}

#[test]
fn macro_replays_typed_meta_f_like_the_typed_key() {
    let typed = |record: bool| {
        let mut e = editor("");
        e.execute_ex("set emacskeys");
        e.execute_ex("inoremap æ Z");
        input(&mut e, if record { "qaA" } else { "A" });
        keys(&mut e, vec![Key::Alt('f'), Key::Escape]);
        if record {
            input(&mut e, "q");
        }
        e
    };
    let want = typed(false).buffer().text().to_owned();
    assert!(!want.contains('Z'), "{want:?}");
    let mut e = typed(true);
    assert_eq!(e.buffer().text(), want);
    input(&mut e, "u@a");
    assert_eq!(e.buffer().text(), want);
}
