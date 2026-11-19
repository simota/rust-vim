use rv_engine::{Editor, OptionValue};
use std::rc::Rc;
#[test]
fn disallowed_bang_reports_native_error_and_stops_following_commands() {
    for (command, expected) in [
        ("delete!", "E477: No ! allowed"),
        ("yank!", "E477: No ! allowed"),
        ("move! 1", "E477: No ! allowed"),
        ("copy! 1", "E477: No ! allowed"),
        ("t! 1", "E477: No ! allowed"),
        ("print!", "E477: No ! allowed"),
        ("undo!", "E477: No ! allowed: undo! | set nu"),
        ("earlier! 1", "E477: No ! allowed"),
        ("later! 1", "E477: No ! allowed"),
        ("undolist!", "E477: No ! allowed"),
        ("&!", "E477: No ! allowed"),
        ("~!", "E477: No ! allowed"),
        ("vglobal! /a/p", "E477: No ! allowed"),
        ("nmap! a b", "E477: No ! allowed"),
    ] {
        let mut editor = Editor::with_text("alpha\n beta\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        editor.execute_ex(&format!("{command} | set nu"));
        assert_eq!(editor.message(), Some(expected), "{command}");
        assert_eq!(editor.buffer().text(), "alpha\n beta\nlast");
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    }
}

#[test]
fn bang_validation_keeps_address_side_effects_and_native_error_priority() {
    for (command, message, cursor) in [
        ("99delete!", "E477: No ! allowed", (0, 0)),
        ("0-2delete!", "E477: No ! allowed", (0, 0)),
        ("2;99delete!", "E477: No ! allowed", (1, 0)),
        ("99earlier! 1", "E481: No range allowed", (0, 0)),
        ("/beta/undo!", "E16: Invalid range", (0, 0)),
        ("/missing/earlier! 1", "E481: No range allowed", (0, 0)),
        ("'aundo!", "E16: Invalid range", (0, 0)),
        ("'aearlier! 1", "E481: No range allowed", (0, 0)),
        ("'adelete!", "E20: Mark not set", (0, 0)),
    ] {
        let mut editor = Editor::with_text("alpha\n beta\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        editor.execute_ex(command);
        assert_eq!(editor.message(), Some(message), "{command}");
        assert_eq!(editor.cursor(), cursor, "{command}");
        assert_eq!(editor.special_registers()["/"][0], "", "{command}");
        assert_eq!(editor.buffer().text(), "alpha\n beta\nlast");
    }
}
#[test]
fn bang_validation_keeps_search_wrap_and_prior_query_output() {
    for (command, expected) in [
        (
            "/missing/delete!",
            "search hit BOTTOM, continuing at TOP\nE486: Pattern not found: missing",
        ),
        (
            "set sw? | delete! | set nu",
            "  shiftwidth=8\nE477: No ! allowed",
        ),
    ] {
        let mut editor = Editor::with_text("alpha\n beta\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        editor.execute_ex(command);
        assert_eq!(editor.message(), Some(expected));
        if command.starts_with("/missing/") {
            assert_eq!(
                editor.presentation_message(),
                Some("E486: Pattern not found: missing")
            );
        }
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    }
}
