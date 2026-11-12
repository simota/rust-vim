use rv_engine::{Editor, Event, Key};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn input(e: &mut Editor, s: &str) {
    for c in s.chars() {
        e.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
    }
}
#[test]
fn command_names_complete_after_ranges_bars_and_delimited_substitutions() {
    for prefix in ["wr", "3,1wr", "/a|b/wr", "set nu | wr", "s/a|b/c/ | wr"] {
        let mut e = editor();
        input(&mut e, &format!(":{prefix}\t\t"));
        assert_eq!(
            e.command_line(),
            Some(format!("{}write", &prefix[..prefix.len() - 2]).as_str())
        );
    }
}
#[test]
fn multiple_command_matches_cycle_through_the_original_prefix() {
    let mut e = editor();
    input(&mut e, ":se");
    for want in ["set", "setfiletype", "setglobal", "setlocal", "se", "set"] {
        input(&mut e, "\t");
        assert_eq!(e.command_line(), Some(want));
    }
}
#[test]
fn empty_command_completion_starts_with_sorted_punctuation() {
    let mut e = editor();
    input(&mut e, ":");
    for want in ["!", "#", "&"] {
        input(&mut e, "\t");
        assert_eq!(e.command_line(), Some(want));
    }
}
#[test]
fn completion_replaces_only_the_prefix_before_the_cursor_and_edits_reset_the_cycle() {
    let mut e = editor();
    input(&mut e, ":wrXYZ");
    for _ in 0..3 {
        e.handle(Event::Key(Key::Left));
    }
    input(&mut e, "\t");
    assert_eq!(e.command_line(), Some("writeXYZ"));
    assert_eq!(e.command_line_cursor_column(), 6);
    input(&mut e, "\x1b:se\tX\t");
    assert_eq!(e.command_line(), Some("setX"));
}
#[test]
fn comments_and_substitute_patterns_take_literal_tabs_but_invalid_commands_do_not() {
    for (prefix, want) in [
        ("\"wr", "\"wr\t\t"),
        ("s/a|wr", "s/a|wr\t\t"),
        ("zzz | wr", "zzz | wr"),
    ] {
        let mut e = editor();
        input(&mut e, &format!(":{prefix}\t\t"));
        assert_eq!(e.command_line(), Some(want));
    }
}
#[test]
fn set_option_names_preserve_catalog_order_boolean_prefixes_and_aliases() {
    let mut e = editor();
    input(&mut e, ":set nu ");
    for want in ["set nu all", "set nu termcap", "set nu aleph"] {
        input(&mut e, "\t");
        assert_eq!(e.command_line(), Some(want));
    }
    for (prefix, want) in [
        ("set nonu", "set nonumber"),
        ("set invnu", "set invnumber"),
        ("set ar", "set arabic"),
        ("set ai", "set autoindent"),
    ] {
        let mut e = editor();
        input(&mut e, &format!(":{prefix}\t"));
        assert_eq!(e.command_line(), Some(want));
    }
}
#[test]
fn cancelling_and_starting_another_command_discards_the_previous_cycle() {
    let mut e = editor();
    input(&mut e, ":se\t\t");
    assert_eq!(e.command_line(), Some("setfiletype"));
    e.handle(Event::Interrupt);
    input(&mut e, ":se\t");
    assert_eq!(e.command_line(), Some("set"));
}

#[test]
fn shift_tab_starts_at_the_last_candidate_and_reverses_an_active_cycle() {
    let backtab = Key::from_terminal_code(*b"kB", 0);
    let mut e = editor();
    input(&mut e, ":se");
    for (key, want) in [
        (backtab, "setlocal"),
        (backtab, "setglobal"),
        (Key::Char('\t'), "setlocal"),
    ] {
        e.handle(Event::Key(key));
        assert_eq!(e.command_line(), Some(want));
    }
    e.handle(Event::Interrupt);
    input(&mut e, ":se\t");
    for (key, want) in [
        (backtab, "se"),
        (backtab, "setlocal"),
        (Key::Char('\t'), "se"),
    ] {
        e.handle(Event::Key(key));
        assert_eq!(e.command_line(), Some(want));
    }
}

#[test]
fn control_next_previous_use_active_matches_and_unique_matches_release_history() {
    let mut e = editor();
    input(&mut e, ":se\t");
    for (key, want) in [
        (Key::Char('\x0e'), "setfiletype"),
        (Key::Char('\x10'), "set"),
        (Key::Char('\x10'), "se"),
    ] {
        e.handle(Event::Key(key));
        assert_eq!(e.command_line(), Some(want));
    }
    e.handle(Event::Interrupt);
    input(&mut e, ":old\x1b:wr\t\x10");
    assert_eq!(e.command_line(), Some("old"));
}

#[test]
fn ignorecase_and_smartcase_control_command_and_setting_name_matches() {
    use rv_engine::OptionValue;
    for (ic, scs, prefix, want) in [
        (false, false, "WR", "WR"),
        (true, false, "WR", "write"),
        (true, true, "WR", "WR"),
        (false, false, "set NU", "set NU"),
        (true, false, "set NU", "set number"),
        (true, true, "set NU", "set NU"),
    ] {
        let mut e = editor();
        e.set_option("ignorecase", OptionValue::Bool(ic)).unwrap();
        e.set_option("smartcase", OptionValue::Bool(scs)).unwrap();
        input(&mut e, &format!(":{prefix}\t"));
        assert_eq!(e.command_line(), Some(want), "{ic}/{scs} {prefix}");
    }
}
