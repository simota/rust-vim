use rv_engine::{Editor, ExHandler};

#[test]
fn a_bare_line_address_moves_without_reporting_the_line() {
    let mut e = Editor::with_text("first\n \tsecond\nthird".into());
    rv_ex::Executor.execute(&mut e, "2").unwrap();
    assert_eq!(e.cursor(), (1, 2));
    assert!(e.history_output().is_none());
    assert!(e.message().is_none());
    assert_eq!(e.buffer().text(), "first\n \tsecond\nthird");
}
#[test]
fn bare_ranges_use_the_last_address_without_printing_the_range() {
    for (command, line) in [("1,3", 2), ("2;+1", 2), ("%", 3)] {
        let mut e = Editor::with_text("first\nsecond\nthird\nlast".into());
        rv_ex::Executor.execute(&mut e, command).unwrap();
        assert_eq!(e.cursor(), (line, 0), "{command}");
        assert!(e.history_output().is_none(), "{command}");
        assert!(e.message().is_none(), "{command}");
    }
}
#[test]
fn a_bare_address_above_eof_clamps_to_the_last_line() {
    let mut e = Editor::with_text("first\nsecond\nlast".into());
    rv_ex::Executor.execute(&mut e, "999").unwrap();
    assert_eq!(e.cursor(), (2, 0));
    assert!(e.history_output().is_none());
}
#[test]
fn a_reverse_bare_range_moves_to_its_last_address() {
    let mut e = Editor::with_text("first\n \tsecond\nthird\nlast".into());
    rv_ex::Executor.execute(&mut e, "4,2").unwrap();
    assert_eq!(e.cursor(), (1, 2));
    assert!(e.history_output().is_none());
}
#[test]
fn zero_in_an_empty_buffer_is_a_motion_instead_of_an_empty_print_error() {
    let mut e = Editor::default();
    rv_ex::Executor.execute(&mut e, "0").unwrap();
    assert_eq!(e.cursor(), (0, 0));
    assert!(e.message().is_none());
}
#[test]
fn a_bar_keeps_implicit_print_including_the_default_range() {
    for (command, expected) in [("2|", "second"), ("2| \"comment", "second"), ("|", "first")] {
        let mut e = Editor::with_text("first\nsecond\nlast".into());
        rv_ex::Executor.execute(&mut e, command).unwrap();
        assert_eq!(e.message(), Some(expected), "{command}");
    }
}
#[test]
fn bare_address_movement_keeps_the_previous_context_mark() {
    let mut e = Editor::with_text("first\nsecond\nthird\nlast".into());
    e.set_cursor(rv_core::Pos { line: 1, byte: 2 });
    let before = e.mark('\'');
    rv_ex::Executor.execute(&mut e, "4").unwrap();
    assert_eq!(e.mark('\''), before);
}
#[test]
fn explicit_print_still_rejects_an_address_above_eof() {
    let mut e = Editor::with_text("first\nlast".into());
    assert!(rv_ex::Executor.execute(&mut e, "999print").is_err());
}

#[test]
fn a_comment_after_a_bare_address_keeps_the_motion() {
    let mut e = Editor::with_text("first\nsecond".into());
    rv_ex::Executor.execute(&mut e, "2 \" comment").unwrap();
    assert_eq!(e.cursor(), (1, 0));
    assert!(e.message().is_none());
}
#[test]
fn a_negative_intermediate_address_does_not_reject_the_final_destination() {
    for command in ["-3,2", "-3;2"] {
        let mut e = Editor::with_text("first\nsecond".into());
        rv_ex::Executor.execute(&mut e, command).unwrap();
        assert_eq!(e.cursor(), (1, 0));
    }
}
#[test]
fn overflowing_literal_addresses_keep_the_current_line_like_native_getdigits() {
    for command in [
        "9223372036854775807",
        "18446744073709551615",
        "18446744073709551616",
    ] {
        let mut e = Editor::with_text("first\nsecond\nlast".into());
        e.set_cursor(rv_core::Pos { line: 1, byte: 1 });
        rv_ex::Executor.execute(&mut e, command).unwrap();
        assert_eq!(e.cursor(), (1, 0), "{command}");
    }
}
#[test]
fn invalid_jump_reports_a_native_diagnostic_at_the_text_cursor() {
    for (command, message) in [
        ("-3", "E16: Invalid range"),
        ("-3;.+5", "E1247: Line number out of range"),
        ("/missing/", "E486: Pattern not found: missing"),
    ] {
        let mut e = Editor::with_text("first\nlast".into());
        assert_eq!(
            rv_ex::Executor.execute(&mut e, command).unwrap_err(),
            message
        );
        assert_eq!(e.message(), Some(message));
        assert!(e.message_keeps_text_cursor());
    }
}
