use rv_engine::{Editor, OptionValue};
use std::rc::Rc;
#[test]
fn disallowed_ranges_stop_before_options_and_lookup() {
    for command in [
        "1set nu",
        "99earlier 1",
        "/missing/set nu",
        "'asetlocal nu",
        "99edit ++ff=bad missing",
    ] {
        let mut editor = Editor::with_text("alpha\n beta\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = editor.execute_ex(&format!("{command} | set nu"));
        assert!(effects.is_empty());
        assert_eq!(
            editor.message(),
            Some("E481: No range allowed"),
            "{command}"
        );
        assert_eq!(editor.special_registers()["/"][0], "");
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
        assert_eq!(editor.buffer().text(), "alpha\n beta\nlast");
    }
}

#[test]
fn invalid_file_options_wait_for_address_errors_without_emitting_io() {
    for (command, expected) in [
        ("99read ++ff=bad missing", "E16: Invalid range"),
        ("0-2write ++bogus missing", "E16: Invalid range"),
        ("'aread ++bad=XX missing", "E20: Mark not set"),
        ("read ++ff=bad missing", "E474: Invalid argument"),
        ("edit ++bogus missing", "E474: Invalid argument"),
        (
            "/missing/wq! ++ff=bad missing",
            "search hit BOTTOM, continuing at TOP\nE486: Pattern not found: missing",
        ),
    ] {
        let mut editor = Editor::with_text("alpha\n beta\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        assert!(editor.execute_ex(command).is_empty(), "{command}");
        assert_eq!(editor.message(), Some(expected), "{command}");
        assert_eq!(editor.buffer().text(), "alpha\n beta\nlast");
    }
}
#[test]
fn range_failure_keeps_prior_query_and_does_not_apply_partial_file_options() {
    let mut editor =
        Editor::with_text("alpha\n beta\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    assert!(
        editor
            .execute_ex("set sw? | 99read ++bin ++ff=bad missing | set nu")
            .is_empty()
    );
    assert_eq!(
        editor.message_bytes(),
        Some(b"  shiftwidth=8\nE16: Invalid range".as_slice())
    );
    assert_eq!(editor.option("bin"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.global_option("bin"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.option("nu"), Some(&OptionValue::Bool(false)));
}

#[test]
fn file_option_errors_evaluate_every_address_before_bounds() {
    for (command, expected, cursor) in [
        (
            "99;/missing/read ++ff=bad missing",
            "search hit BOTTOM, continuing at TOP\nE486: Pattern not found: missing",
            (2, 0),
        ),
        ("99,'aread ++ff=bad missing", "E20: Mark not set", (0, 0)),
    ] {
        let mut editor = Editor::with_text("alpha\n beta\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        assert!(editor.execute_ex(command).is_empty());
        assert_eq!(editor.message(), Some(expected), "{command}");
        assert_eq!(editor.cursor(), cursor);
    }
}
