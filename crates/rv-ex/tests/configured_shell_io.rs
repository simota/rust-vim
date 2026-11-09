#[path = "../../rv-engine/tests/support/filter_protocol.rs"]
mod filter_protocol;
use rv_engine::{Editor, Effect, OptionValue};
use std::rc::Rc;
#[test]
fn shell_redirection_is_typed_resettable_and_owned_by_the_request() {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    assert_eq!(e.option("srr"), Some(&OptionValue::Str(">%s 2>&1".into())));
    e.execute_ex(r"set srr=>\ %s\ 2>&1");
    let effects = e.execute_ex("%!cat");
    let effects = filter_protocol::complete(&mut e, effects);
    let [Effect::RunFilter { shell_io, .. }] = &effects[..] else {
        panic!("{effects:?}")
    };
    e.set_option("srr", OptionValue::Str(">".into())).unwrap();
    assert_eq!(shell_io.redirect, "> %s 2>&1");
    e.reset_option("srr").unwrap();
    assert_eq!(e.option("srr"), Some(&OptionValue::Str(">%s 2>&1".into())));
    assert!(e.set_option("srr", OptionValue::Bool(true)).is_err());
}
#[test]
fn initial_shell_name_sets_the_redirection_default_but_later_shell_changes_do_not() {
    for (shell, expected) in [
        ("/bin/sh", ">%s 2>&1"),
        ("/bin/csh", ">&"),
        ("/bin/bash -f", ">%s 2>&1"),
        ("/tmp/custom", ">"),
        ("\"/bin/bash\"", ">"),
    ] {
        let mut e = Editor::default();
        e.set_option_default("shell", OptionValue::Str(shell.into()))
            .unwrap();
        assert_eq!(e.option("srr"), Some(&OptionValue::Str(expected.into())));
        e.set_option("shell", OptionValue::Str("/bin/csh".into()))
            .unwrap();
        assert_eq!(e.option("srr"), Some(&OptionValue::Str(expected.into())));
        e.set_option("srr", OptionValue::Str("custom".into()))
            .unwrap();
        e.reset_option("srr").unwrap();
        assert_eq!(e.option("srr"), Some(&OptionValue::Str(expected.into())));
    }
}
#[test]
fn an_explicit_redirection_survives_initial_shell_default_installation() {
    let mut e = Editor::default();
    e.set_option("srr", OptionValue::Str(">custom".into()))
        .unwrap();
    e.set_option_default("shell", OptionValue::Str("/bin/csh".into()))
        .unwrap();
    assert_eq!(e.option("srr"), Some(&OptionValue::Str(">custom".into())));
}
