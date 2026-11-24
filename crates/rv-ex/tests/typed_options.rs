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
fn set_operators_accept_spaces_before_the_operator() {
    let mut e = editor();
    e.execute_ex("setlocal sw \t=4 sw +=2 sw ^=2 sw -=1");
    assert_eq!(e.message(), None);
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(11)));
    assert_eq!(e.global_option("sw"), Some(&OptionValue::Int(8)));

    e.execute_ex("setglobal sw :3");
    e.execute_ex("setlocal sw <");
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(3)));
    e.execute_ex("set sw ! number ?");
    assert_eq!(e.message(), Some("  shiftwidth=3\nnonumber"));
    e.execute_ex("set number ! sw &vim shq =foo\\ bar");
    assert_eq!(e.message(), None);
    assert_eq!(e.option("number"), Some(&OptionValue::Bool(true)));
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(8)));
    assert_eq!(e.option("shq"), Some(&OptionValue::Str("foo bar".into())));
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

#[test]
fn report_is_global_and_negative_values_fall_back_to_one() {
    let mut e = editor();
    assert_eq!(e.option("report"), Some(&OptionValue::Int(2)));
    for (command, expected) in [
        ("set report=0", 0),
        ("setlocal report=3", 3),
        ("setglobal report+=2", 5),
        ("set report&vi", 2),
        ("set report=9223372036854775807", i64::MAX),
    ] {
        e.execute_ex(command);
        assert_eq!(e.message(), None, "{command}");
        assert_eq!(e.option("report"), Some(&OptionValue::Int(expected)));
        assert_eq!(e.global_option("report"), Some(&OptionValue::Int(expected)));
    }
    e.execute_ex("set report=-1 ic");
    assert!(e.message().is_some());
    assert_eq!(e.option("report"), Some(&OptionValue::Int(1)));
    assert_eq!(e.option("ic"), Some(&OptionValue::Bool(false)));
    e.execute_ex("set report&vim | set report?");
    assert_eq!(e.message(), Some("  report=2"));
}

#[test]
fn cpoptions_validates_and_keeps_last_occurrences_under_list_operators() {
    let mut e = editor();
    for (cmd, expected) in [
        ("set cpo?", "aABceFs"),
        (
            "set cpo&vi",
            "aAbBcCdDeEfFgHiIjJkKlLmMnoOpPqrRsStuvwWxXyZ$!%*-+<>;",
        ),
        ("set cpo&vim", "aABceFs"),
        ("set cpo=BccB", "cB"),
        ("set cpo+=c", "Bc"),
        ("set cpo^=c", "Bc"),
        ("setlocal cpo-=B", "c"),
        ("setglobal cpo+=<", "c<"),
    ] {
        e.execute_ex(cmd);
        let actual = e.option("cpoptions");
        let expected = OptionValue::Str(expected.into());
        assert_eq!(actual, Some(&expected), "{cmd}: {:?}", e.message());
    }
    e.execute_ex("set cpo=0");
    assert_eq!(e.message(), Some("E539: Illegal character <0>: cpo=0"));
    assert_eq!(e.option("cpo"), Some(&OptionValue::Str("c<".into())));
}
