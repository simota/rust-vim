use rv_engine::{Editor, Effect, Event, OptionValue};
use std::rc::Rc;
#[test]
fn modified_alias_scopes_reset_and_dynamic_queries_follow_edits_and_history() {
    let mut e = Editor::with_text("AB".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    for (command, local, global) in [
        ("setglobal mod", false, true),
        ("setlocal mod<", true, true),
        ("setlocal nomod", false, true),
        ("normal! A1\x1b", true, true),
        ("setglobal nomod", true, false),
        ("set mod&", false, false),
        ("undo", false, false),
        ("normal! \x12", false, false),
        ("set invmod", true, true),
        ("set mod&vi", false, false),
        ("set mod&vim", false, false),
    ] {
        e.set_time(1000);
        let mut effects = e.execute_ex(command);
        while !effects.is_empty() {
            let mut next = Vec::new();
            for effect in effects {
                match effect {
                    Effect::ContinueInput => next.extend(e.handle(Event::ContinueInput)),
                    other => panic!("{command}: {other:?}"),
                }
            }
            effects = next;
        }
        let report = match command {
            "undo" => Some("1 change; before #1  0 seconds ago"),
            "normal! \x12" => Some("1 change; after #1  0 seconds ago"),
            _ => None,
        };
        assert_eq!(e.message(), report, "{command}");
        assert_eq!(
            e.option("modified"),
            Some(&OptionValue::Bool(local)),
            "{command}"
        );
        assert_eq!(
            e.global_option("mod"),
            Some(&OptionValue::Bool(global)),
            "{command}"
        );
        assert_eq!(e.is_modified(), local, "{command}");
    }
}

#[test]
fn all_resets_honor_the_scope_of_the_manual_modified_flag() {
    for (command, local, global, message) in [
        ("set all&", false, false, None),
        ("setlocal all&", false, true, None),
        ("setglobal all&", true, false, None),
        ("set all&vi", false, false, Some("  viminfo='100,<50,s10,h")),
        (
            "set all&vim",
            false,
            false,
            Some("E518: Unknown option: vim"),
        ),
    ] {
        let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        e.execute_ex("set mod");
        assert!(e.is_modified());
        e.execute_ex(command);
        assert_eq!(e.message(), message, "{command}");
        assert_eq!(
            e.option("mod"),
            Some(&OptionValue::Bool(local)),
            "{command}"
        );
        assert_eq!(
            e.global_option("mod"),
            Some(&OptionValue::Bool(global)),
            "{command}"
        );
    }
}

#[test]
fn bulk_defaults_preserve_the_previous_file_option_baseline() {
    // Native all-reset-metadata6: bulk defaults bypass save_file_ff.
    for change in ["set ff=dos", "set fenc=latin1", "set noeol"] {
        for command in ["set all&", "setlocal all&", "setglobal all&"] {
            for clear in [false, true] {
                let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
                e.execute_ex(change);
                assert!(e.is_modified(), "{change}");
                if clear {
                    e.execute_ex("set nomodified");
                    assert!(!e.is_modified());
                }
                e.execute_ex(command);
                assert_eq!(e.message(), None, "{change}; {command}");
                let expected = clear != (command == "setglobal all&");
                assert_eq!(
                    e.is_modified(),
                    expected,
                    "{change}; clear={clear}; {command}"
                );
                assert_eq!(e.buffer().text(), "");
                assert_eq!(e.buffer().latest_undo_save_number(), 0);
            }
        }
    }
}
