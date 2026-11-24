use rv_engine::{Editor, OptionScope, OptionValue, option_definition};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::default().with_ex_handler(Rc::new(rv_ex::Executor))
}
#[test]
fn option_definitions_declare_global_buffer_and_window_owners() {
    assert_eq!(option_definition("ic").unwrap().scope, OptionScope::Global);
    assert_eq!(option_definition("sw").unwrap().scope, OptionScope::Buffer);
    assert_eq!(option_definition("nu").unwrap().scope, OptionScope::Window);
}
#[test]
fn number_boolean_syntax_and_shiftwidth_arithmetic_share_the_set_parser() {
    let mut e = editor();
    for (command, value) in [
        ("set nu", true),
        ("set nonu", false),
        ("set nu!", true),
        ("set invnu", false),
    ] {
        e.execute_ex(command);
        assert_eq!(e.message(), None);
        assert_eq!(e.option("nu"), Some(&OptionValue::Bool(value)));
    }
    for (command, value) in [
        ("set sw=4", 4),
        ("set sw+=2", 6),
        ("set sw^=2", 12),
        ("set sw-=3", 9),
        ("set sw=0", 0),
        ("set sw&", 8),
    ] {
        e.execute_ex(command);
        assert_eq!(e.message(), None);
        assert_eq!(e.option("sw"), Some(&OptionValue::Int(value)));
    }
    e.execute_ex("set nu? sw?");
    assert_eq!(e.message(), Some("nonumber\n  shiftwidth=8"));
}
#[test]
fn invalid_shiftwidth_restores_eight_and_stops_later_words() {
    let mut e = editor();
    e.execute_ex("set sw=4");
    e.execute_ex("set nu sw=-2 nonu");
    assert!(e.message().is_some());
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(8)));
    assert_eq!(e.option("nu"), Some(&OptionValue::Bool(true)));
}
#[test]
fn negative_global_shiftwidth_is_valid_until_applied_locally() {
    let mut e = editor();
    e.execute_ex("set sw=4");
    e.execute_ex("setglobal sw=-2");
    assert_eq!(e.message(), None);
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(4)));
    assert_eq!(e.global_option("sw"), Some(&OptionValue::Int(-2)));

    e.execute_ex("setlocal sw< nu");
    assert_eq!(e.message(), Some("E487: Argument must be positive: sw< "));
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(8)));
    assert_eq!(e.global_option("sw"), Some(&OptionValue::Int(-2)));
    assert_eq!(e.option("nu"), Some(&OptionValue::Bool(false)));

    e.execute_ex("set sw ^=-1");
    assert_eq!(
        e.message(),
        Some("E487: Argument must be positive: sw ^=-1")
    );
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(8)));
    assert_eq!(e.global_option("sw"), Some(&OptionValue::Int(8)));
}
#[test]
fn geometry_settings_recompute_a_numeric_desired_column() {
    use rv_engine::{Event, Key};
    for change in ["set nonu", "set ambw=single"] {
        let mut e = Editor::with_text(format!("{}·Z\n{}", "a".repeat(75), "0123456789".repeat(9)))
            .with_ex_handler(Rc::new(rv_ex::Executor));
        e.execute_ex("set nu ambw=double");
        for key in "75ljk".chars() {
            e.handle(Event::Key(Key::Char(key)));
        }
        e.execute_ex(change);
        e.handle(Event::Key(Key::Char('j')));
        assert_eq!(e.cursor(), (1, 75), "{change}");
    }
}
#[test]
fn geometry_settings_preserve_an_end_of_line_desired_column() {
    use rv_engine::{Event, Key};
    let mut e =
        Editor::with_text("·x\nabc\n0123456789".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    for key in "$j".chars() {
        e.handle(Event::Key(Key::Char(key)));
    }
    e.execute_ex("set nu ambw=double");
    e.handle(Event::Key(Key::Char('j')));
    assert_eq!(e.cursor(), (2, 9));
}
