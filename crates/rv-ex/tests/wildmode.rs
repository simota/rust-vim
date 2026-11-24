use rv_engine::{Editor, Event, Key, OptionValue, QueuedKey};
use std::rc::Rc;

fn input(editor: &mut Editor, line: &str) {
    for key in line.chars() {
        editor.handle(Event::Key(match key {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
    }
}

#[test]
fn wildmode_stages_longest_then_full_until_it_returns_to_the_original() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    input(&mut editor, ":set wim=longest,full\r:se");
    for expected in [
        "set",
        "set",
        "setfiletype",
        "setglobal",
        "setlocal",
        "se",
        "set",
    ] {
        input(&mut editor, "\t");
        assert_eq!(editor.command_line(), Some(expected));
    }
}

#[test]
fn wildmode_validates_the_value_before_storing_it() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    input(&mut editor, ":set wildmode=list:longest,full\r");
    let selected = OptionValue::Str("list:longest,full".into());
    assert_eq!(editor.option("wim"), Some(&selected));
    input(&mut editor, ":set wim=full::list\r");
    assert_eq!(editor.option("wildmode"), Some(&selected));
    assert!(editor.message().unwrap().contains("E474"));
}

#[test]
fn wildmode_option_operators_preserve_native_order_and_global_scope() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    for (command, expected) in [
        ("set wim+=list", "full,list"),
        ("set wim^=list", "full,list"),
        ("set wim+=full", "full,list"),
        ("set wim-=full", "list"),
        ("setlocal wim=", ""),
        ("setglobal wildmode=longest,full,list", "longest,full,list"),
        ("set wim&vi", "full"),
    ] {
        input(&mut editor, &format!(":{command}\r"));
        let expected = OptionValue::Str(expected.into());
        assert_eq!(editor.option("wim"), Some(&expected), "{command}");
        assert_eq!(editor.global_option("wim"), Some(&expected), "{command}");
    }
}

#[test]
fn long_candidate_list_uses_more_keys_then_returns_to_the_original_command() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.handle(Event::Resize { rows: 8, cols: 30 });
    input(&mut editor, ":set wim=list more\r:\t");
    let output = editor.command_completion_output().expect("candidate list");
    assert!(output.more());
    assert_eq!(output.shown(), 8);
    input(&mut editor, "\r");
    let output = editor.command_completion_output().expect("candidate list");
    assert!(output.more());
    assert_eq!(output.shown(), 9);
    input(&mut editor, "q");
    assert_eq!(editor.command_line(), Some(""));
    let output = editor.command_completion_output().expect("retained page");
    assert!(!output.more());
    assert_eq!(output.shown(), 9);
}

#[test]
fn interrupting_a_completion_page_keeps_the_command_line() {
    let interrupt = Key::Char('\x03');
    for event in [
        Event::Key(interrupt),
        Event::TerminalKey(interrupt),
        Event::Interrupt,
        Event::Input(vec![QueuedKey::typed(interrupt)]),
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor.handle(Event::Resize { rows: 8, cols: 30 });
        input(&mut editor, ":cnoremap <C-C> X\r:set wim=list more\r:\t");
        assert!(editor.command_completion_output().unwrap().more());
        editor.handle(event);
        assert!(!editor.command_completion_output().unwrap().more());
        input(&mut editor, "s");
        assert_eq!(editor.command_line(), Some("s"));
    }
}

#[test]
fn wildmenu_cycles_with_arrows_then_closes_on_ordinary_input() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    input(&mut editor, ":set wmnu\r:se\t");
    assert_eq!(editor.option("wildmenu"), Some(&OptionValue::Bool(true)));
    assert_eq!(editor.command_line(), Some("set"));
    editor.handle(Event::Key(Key::Right));
    assert_eq!(editor.command_line(), Some("setfiletype"));
    editor.handle(Event::Key(Key::Left));
    assert_eq!(editor.command_line(), Some("set"));
    input(&mut editor, "X");
    editor.handle(Event::Key(Key::Left));
    input(&mut editor, "Y");
    assert_eq!(editor.command_line(), Some("setYX"));
}

#[test]
fn explicit_completion_list_uses_current_prefix_without_replacing_it() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    input(&mut editor, ":se\t\t\x04");
    assert_eq!(editor.command_line(), Some("setfiletype"));
    let output = editor.command_completion_output().expect("explicit list");
    assert_eq!(output.raw_lines(), [":setfiletype", "setfiletype"]);
    input(&mut editor, "\t");
    assert_eq!(editor.command_line(), Some("setfiletype"));
}
