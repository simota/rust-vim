use rv_engine::{Editor, OptionValue};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::default().with_ex_handler(Rc::new(rv_ex::Executor))
}
#[test]
fn boolean_options_support_prefixes_inversion_query_and_reset() {
    let mut e = editor();
    for (command, expected) in [
        ("set ic", true),
        ("set noignorecase", false),
        ("set invic", true),
        ("set noic!", false),
        ("set ic!", true),
        ("set ic&vim", false),
    ] {
        assert!(e.execute_ex(command).is_empty());
        assert_eq!(e.message(), None, "{command}");
        assert_eq!(
            e.option("ic"),
            Some(&OptionValue::Bool(expected)),
            "{command}"
        );
    }
    e.execute_ex("set ic? to? noic? invic?");
    assert_eq!(
        e.message(),
        Some("noignorecase\n  timeout\nnoignorecase\nnoignorecase")
    );
    e.execute_ex("set ic=1");
    assert_eq!(e.option("ic"), Some(&OptionValue::Bool(false)));
    assert!(e.message().is_some());
}
#[test]
fn integer_options_parse_bases_and_arithmetic() {
    let mut e = editor();
    for (command, expected) in [
        ("set tm=010", 8),
        ("set tm+=0x10", 24),
        ("set tm^=0b10", 48),
        ("set tm-=08", 40),
        ("set tm:0", 0),
        ("set tm&vi", 1000),
    ] {
        e.execute_ex(command);
        assert_eq!(e.message(), None, "{command}");
        assert_eq!(
            e.option("tm"),
            Some(&OptionValue::Int(expected)),
            "{command}"
        );
    }
    e.execute_ex("set tm? notm?");
    assert_eq!(e.message(), Some("  timeoutlen=1000\n  timeoutlen=1000"));
}
#[test]
fn negative_timeout_is_clamped_and_stops_remaining_assignments() {
    let mut e = editor();
    e.execute_ex("set ic tm=-2 noic");
    assert_eq!(e.option("tm"), Some(&OptionValue::Int(0)));
    assert_eq!(e.option("ic"), Some(&OptionValue::Bool(true)));
    assert!(e.message().is_some());
    assert!(e.set_option("tm", OptionValue::Int(-3)).is_err());
    assert_eq!(e.option("tm"), Some(&OptionValue::Int(0)));
}
#[test]
fn numbers_saturate_on_input_and_wrap_in_arithmetic() {
    let mut e = editor();
    e.execute_ex("set ttm=18446744073709551616000000");
    assert_eq!(e.option("ttm"), Some(&OptionValue::Int(i64::MAX)));
    e.execute_ex("set ttm+=1");
    assert_eq!(e.option("ttm"), Some(&OptionValue::Int(i64::MIN)));
    e.execute_ex("set ttm=-9223372036854775809");
    assert_eq!(e.option("ttm"), Some(&OptionValue::Int(i64::MIN)));
}
#[test]
fn malformed_numbers_and_nonboolean_prefix_assignments_preserve_values() {
    let mut e = editor();
    for command in [
        "set tm=+3",
        "set tm=1_2",
        "set tm=3x",
        "set tm=",
        "set notm=3",
        "set invtm",
        "set tm!",
    ] {
        e.execute_ex(command);
        assert_eq!(e.option("tm"), Some(&OptionValue::Int(1000)), "{command}");
        assert!(e.message().is_some(), "{command}");
    }
    e.execute_ex("set sh=x | set nosh?");
    assert_eq!(e.message(), Some("  shell=x"));
}
