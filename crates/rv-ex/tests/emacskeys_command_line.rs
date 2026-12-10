use rv_engine::{Editor, Effect, Event, Key, QueuedKey};
use std::rc::Rc;

fn editor(text: &str) -> Editor {
    let mut e = Editor::with_text(text.into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex("set emacskeys");
    e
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

fn chars(text: &str) -> Vec<Key> {
    text.chars()
        .map(|c| match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            _ => Key::Char(c),
        })
        .collect()
}

fn home() -> Key {
    Key::from_terminal_code(*b"kh", 0)
}

fn typed(e: &mut Editor, prompt_and_text: &str, edit: Vec<Key>) -> Option<String> {
    let mut sequence = chars(prompt_and_text);
    sequence.extend(edit);
    sequence.push(Key::Char('X'));
    keys(e, sequence);
    e.command_line().map(str::to_owned)
}

#[test]
fn emacs_keys_edit_every_prompt() {
    let ctrl = Key::Char;
    let cases: Vec<(Vec<Key>, &str)> = vec![
        (vec![ctrl('\x01')], "Xab cd"),
        (vec![home(), ctrl('\x05')], "ab cdX"),
        (vec![ctrl('\x02')], "ab cXd"),
        (vec![home(), ctrl('\x06')], "aXb cd"),
        (vec![home(), ctrl('\x04')], "Xb cd"),
        (vec![ctrl('\x04')], "ab cX"),
        (vec![home(), ctrl('\x06'), ctrl('\x0b')], "aX"),
        (vec![ctrl('\x0b')], "ab cdX"),
        (vec![home(), Key::Alt('f')], "abX cd"),
        (vec![Key::Alt('b')], "ab Xcd"),
        (vec![home(), Key::from_terminal_code(*b"kr", 8)], "abX cd"),
        (vec![Key::from_terminal_code(*b"kl", 8)], "ab Xcd"),
    ];
    for prompt in [":", "/", "?"] {
        for (edit, want) in &cases {
            let mut e = editor("");
            let got = typed(&mut e, &format!("{prompt}ab cd"), edit.clone());
            assert_eq!(got.as_deref(), Some(*want), "{prompt} {edit:?}");
        }
    }
}

#[test]
fn ctrl_d_on_an_empty_command_line_keeps_it_open() {
    let mut e = editor("");
    keys(&mut e, vec![Key::Char(':'), Key::Char('\x04')]);
    assert_eq!(e.command_line(), Some(""));
}

#[test]
fn meta_f_stops_on_each_following_space() {
    let mut e = editor("");
    let got = typed(
        &mut e,
        ":ab cd ef",
        vec![home(), Key::Alt('f'), Key::Alt('f')],
    );
    assert_eq!(got.as_deref(), Some("ab cdX ef"));
}

#[test]
fn meta_f_steps_over_multibyte_characters() {
    let mut e = editor("");
    let got = typed(&mut e, ":日本 語", vec![home(), Key::Alt('f')]);
    assert_eq!(got.as_deref(), Some("日本X 語"));
}

#[test]
fn ctrl_d_deletes_a_whole_grapheme() {
    let mut e = editor("");
    keys(&mut e, chars(":e\u{301}x"));
    keys(&mut e, vec![home(), Key::Char('\x04')]);
    assert_eq!(e.command_line(), Some("x"));
}

#[test]
fn search_uses_the_edited_text() {
    let mut e = editor("foo bar");
    keys(&mut e, chars("/xbar"));
    keys(&mut e, vec![home(), Key::Char('\x04'), Key::Enter]);
    assert_eq!(e.command_line(), None);
    assert_eq!(e.cursor(), (0, 4));
}

#[test]
fn ctrl_a_moves_instead_of_completing() {
    let mut e = editor("");
    let got = typed(&mut e, ":se", vec![Key::Char('\x01')]);
    assert_eq!(got.as_deref(), Some("Xse"));
}

#[test]
fn command_line_mappings_win() {
    let mut e = editor("");
    e.execute_ex("cnoremap <C-a> x");
    keys(&mut e, vec![Key::Char(':'), Key::Char('\x01')]);
    assert_eq!(e.command_line(), Some("x"));

    let mut e = editor("");
    e.execute_ex("cnoremap <M-b> z");
    keys(&mut e, vec![Key::Char(':'), Key::Alt('b')]);
    assert_eq!(e.command_line(), Some("z"));
}

#[test]
fn wildchar_escape_completes_again_after_an_emacs_edit() {
    for edit in [
        Key::Char('\x04'),
        Key::Char('\x0b'),
        Key::Alt('b'),
        Key::Alt('f'),
    ] {
        let mut e = editor("");
        e.execute_ex("set wildchar=<Esc>");
        keys(&mut e, chars(":wr\x1b"));
        assert_eq!(e.command_line(), Some("write"), "{edit:?}");
        keys(&mut e, vec![edit, Key::Escape]);
        assert!(e.command_line().is_some(), "{edit:?} closed the prompt");
    }
}

#[test]
fn wildchar_escape_completes_the_text_ctrl_d_left() {
    let mut e = editor("");
    e.execute_ex("set wildchar=<Esc>");
    keys(&mut e, chars(":wr\x1b"));
    keys(&mut e, vec![Key::Char('\x04')]);
    assert_eq!(e.command_line(), Some("writ"));
    keys(&mut e, vec![Key::Escape]);
    assert_eq!(e.command_line(), Some("write"));
}

#[test]
fn ctrl_k_at_the_end_keeps_the_history_prefix() {
    let mut e = editor("");
    keys(&mut e, chars(":set number\r:set list\r"));
    keys(&mut e, chars(":set "));
    keys(&mut e, vec![Key::Up]);
    assert_eq!(e.command_line(), Some("set list"));
    keys(&mut e, vec![Key::Char('\x0b'), Key::Up]);
    assert_eq!(e.command_line(), Some("set number"));
}
