use rv_engine::{Editor, Effect, Event, Key, Mode, QueuedKey};
use std::rc::Rc;

fn editor(text: &str) -> Editor {
    Editor::with_text(text.into()).with_ex_handler(Rc::new(rv_ex::Executor))
}

fn keys(e: &mut Editor, keys: Vec<Key>) {
    let mut effects = e.handle(Event::Input(
        keys.into_iter().map(QueuedKey::typed).collect(),
    ));
    while effects.contains(&Effect::ContinueInput) {
        effects = e.handle(Event::ContinueInput);
    }
}

fn text_keys(text: &str) -> Vec<Key> {
    text.chars()
        .map(|c| match c {
            '\x1b' => Key::Escape,
            _ => Key::Char(c),
        })
        .collect()
}

fn input(e: &mut Editor, text: &str) {
    keys(e, text_keys(text));
}

fn home() -> Key {
    Key::from_terminal_code(*b"kh", 0)
}

fn end() -> Key {
    Key::from_terminal_code(*b"@7", 0)
}

fn del() -> Key {
    Key::from_terminal_code(*b"kD", 0)
}

fn s_right() -> Key {
    Key::from_terminal_code(*b"kr", 2)
}

fn s_left() -> Key {
    Key::from_terminal_code(*b"kl", 2)
}

type Snapshot = (String, (usize, usize));

fn snapshot(e: &Editor) -> Snapshot {
    (e.buffer().text(), e.cursor())
}

fn run_script(line: &str, emacs: bool, entry: &str, key: &[Key]) -> [Snapshot; 3] {
    let mut e = editor(&format!("{line}\n{line}"));
    e.execute_ex(if emacs {
        "set emacskeys"
    } else {
        "set noemacskeys"
    });
    input(&mut e, entry);
    keys(&mut e, key.to_vec());
    input(&mut e, "X\x1b");
    let typed = snapshot(&e);
    input(&mut e, "u");
    let undone = snapshot(&e);
    input(&mut e, "j0.");
    let repeated = snapshot(&e);
    [typed, undone, repeated]
}

fn check(line: &str, entry: &str, emacs: Key, real: &[Key], want: &str) {
    let with_emacs = run_script(line, true, entry, &[emacs]);
    let with_real = run_script(line, false, entry, real);
    assert_eq!(with_emacs, with_real, "{emacs:?} on {line:?}");
    assert_eq!(
        with_emacs[0].0.lines().next(),
        Some(want),
        "{emacs:?} on {line:?}"
    );
}

#[test]
fn ctrl_a_acts_as_home() {
    check("abc def", "A", Key::Char('\x01'), &[home()], "Xabc def");
}

#[test]
fn ctrl_e_acts_as_end() {
    check("abc def", "I", Key::Char('\x05'), &[end()], "abc defX");
}

#[test]
fn ctrl_f_acts_as_right() {
    check("abc def", "i", Key::Char('\x06'), &[Key::Right], "aXbc def");
}

#[test]
fn ctrl_b_acts_as_left() {
    check("abc def", "A", Key::Char('\x02'), &[Key::Left], "abc deXf");
}

#[test]
fn ctrl_d_acts_as_del() {
    check("abc def", "0i", Key::Char('\x04'), &[del()], "Xbc def");
}

#[test]
fn ctrl_k_acts_as_del_to_the_end_of_the_line() {
    check("abc def", "0lli", Key::Char('\x0b'), &[del(); 5], "abX");
}

#[test]
fn ctrl_d_repeat_does_not_depend_on_emacskeys() {
    let mut e = editor("abc def\nabc def");
    e.execute_ex("set emacskeys");
    input(&mut e, "0i");
    keys(&mut e, vec![Key::Char('\x04')]);
    input(&mut e, "X\x1b");
    e.execute_ex("set noemacskeys");
    input(&mut e, "j0.");
    assert_eq!(e.buffer().text(), "Xbc def\nXbc def");
}

#[test]
fn meta_f_acts_as_shift_right() {
    check(
        "日本 語テ ab",
        "i",
        Key::Alt('f'),
        &[s_right()],
        "日本 X語テ ab",
    );
}

#[test]
fn meta_b_acts_as_shift_left() {
    check(
        "日本 語テ ab",
        "A",
        Key::Alt('b'),
        &[s_left()],
        "日本 語テ Xab",
    );
}

#[test]
fn meta_right_acts_as_shift_right() {
    check(
        "日本 語テ ab",
        "i",
        Key::from_terminal_code(*b"kr", 8),
        &[s_right()],
        "日本 X語テ ab",
    );
}

#[test]
fn meta_left_acts_as_shift_left() {
    check(
        "日本 語テ ab",
        "A",
        Key::from_terminal_code(*b"kl", 8),
        &[s_left()],
        "日本 語テ Xab",
    );
}

fn kill_line(text: &str, entry: &str) -> String {
    let mut e = editor(text);
    e.execute_ex("set emacskeys");
    input(&mut e, entry);
    keys(&mut e, vec![Key::Char('\x0b'), Key::Escape]);
    e.buffer().text()
}

#[test]
fn ctrl_k_deletes_whole_graphemes() {
    assert_eq!(kill_line("日本語テスト", "0li"), "日");
    assert_eq!(kill_line("e\u{301}xy", "0i"), "");
}

#[test]
fn ctrl_k_repeat_replays_one_del_per_grapheme() {
    let mut e = editor("e\u{301}xy\nabcdef");
    e.execute_ex("set emacskeys");
    input(&mut e, "0i");
    keys(&mut e, vec![Key::Char('\x0b'), Key::Escape]);
    input(&mut e, "j0.");
    assert_eq!(e.buffer().text(), "\ndef");
}

#[test]
fn ctrl_k_at_the_end_of_a_line_does_not_join() {
    assert_eq!(kill_line("ab\ncd", "A"), "ab\ncd");
}

#[test]
fn ctrl_k_stops_when_the_buffer_is_not_modifiable() {
    let mut e = editor("abc def");
    e.execute_ex("set emacskeys");
    input(&mut e, "0i");
    e.execute_ex("set nomodifiable");
    assert_eq!(e.mode(), Mode::Insert);
    keys(&mut e, vec![Key::Char('\x0b')]);
    assert_eq!(e.buffer().text(), "abc def");
}

#[test]
fn ctrl_v_ctrl_a_still_inserts_the_literal() {
    let mut e = editor("abc");
    e.execute_ex("set emacskeys");
    input(&mut e, "A\x16\x01\x1b");
    assert_eq!(e.buffer().text(), "abc\x01");
}

#[test]
fn insert_mapping_wins_over_ctrl_a() {
    let mut e = editor("abc");
    e.execute_ex("set emacskeys");
    e.execute_ex("inoremap <C-a> x");
    input(&mut e, "A\x01\x1b");
    assert_eq!(e.buffer().text(), "abcx");
}
