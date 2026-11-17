use rv_engine::{CommandLineCompletion, Editor, ExHandler, OptionValue};
use std::rc::Rc;

fn editor() -> Editor {
    Editor::default().with_ex_handler(Rc::new(rv_ex::Executor))
}

#[test]
fn file_options_use_the_existing_set_parser_for_aliases_scopes_and_resets() {
    let mut e = editor();
    for (command, local, global) in [
        ("set fenc=ISO88591", "latin1", "latin1"),
        ("setlocal fenc=UTF8", "utf-8", "latin1"),
        ("setlocal fenc<", "latin1", "latin1"),
        ("set fenc&", "", ""),
    ] {
        e.execute_ex(command);
        assert_eq!(e.message(), None, "{command}");
        assert_eq!(e.option("fenc"), Some(&OptionValue::Str(local.into())));
        assert_eq!(
            e.global_option("fenc"),
            Some(&OptionValue::Str(global.into()))
        );
    }
}

#[test]
fn invalid_fileformat_is_atomic_and_stops_later_set_words() {
    let mut e = editor();
    e.execute_ex("set ff=dos");
    e.execute_ex("set ff=UNIX fenc=latin1");
    assert!(e.message().unwrap().starts_with("E474:"));
    assert_eq!(e.option("ff"), Some(&OptionValue::Str("dos".into())));
    assert_eq!(e.global_option("ff"), Some(&OptionValue::Str("dos".into())));
    assert_eq!(e.option("fenc"), Some(&OptionValue::Str("".into())));
}

#[test]
fn file_option_completion_returns_the_current_scope_value() {
    let mut e = editor();
    e.execute_ex("setglobal ff=dos fenc=latin1");
    e.execute_ex("setlocal ff=mac fenc=utf-8");
    for (command, expected) in [
        ("set ff=", "mac"),
        ("setlocal ff=", "mac"),
        ("setglobal ff=", "dos"),
        ("set fenc=", "utf-8"),
        ("setglobal fenc=", "latin1"),
    ] {
        let CommandLineCompletion::Matches { matches, .. } =
            rv_ex::Executor.complete_command_line(&e, command)
        else {
            panic!("{command}");
        };
        assert_eq!(matches, vec![expected.into()], "{command}");
    }
}
