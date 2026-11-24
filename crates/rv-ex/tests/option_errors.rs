use rv_engine::{Editor, ExHandler, OptionValue};
use std::rc::Rc;
#[test]
fn set_failure_keeps_queries_and_stops_following_assignments() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let result = rv_ex::Executor.execute(&mut editor, "set sw? badoption=x nu");
    assert_eq!(
        result.unwrap_err(),
        "  shiftwidth=8\nE518: Unknown option: badoption=x "
    );
    assert_eq!(
        editor.message(),
        Some("  shiftwidth=8\nE518: Unknown option: badoption=x ")
    );
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
}

#[test]
fn set_spaced_assignment_preserves_the_source_argument_in_errors() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_ex("set sw = 4 nu");
    assert_eq!(
        editor.message(),
        Some("E521: Number required after =: sw = ")
    );
    editor.execute_ex("set badoption =4 nu");
    assert_eq!(
        editor.message(),
        Some("E518: Unknown option: badoption =4 ")
    );
    editor.execute_ex("set badoption +=4 nu");
    assert_eq!(editor.message(), Some("E518: Unknown option: badoption "));
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
}

#[test]
fn set_error_keeps_non_utf8_query_bytes_and_its_display_projection() {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor
        .set_option(
            "shcf",
            OptionValue::Str(OsString::from_vec(vec![0xf4, 0x90, 0x80, 0x80])),
        )
        .unwrap();
    editor.execute_ex("set shcf? badoption=x");
    assert_eq!(
        editor.message_bytes(),
        Some(b"  shellcmdflag=\xf4\x90\x80\x80\nE518: Unknown option: badoption=x".as_slice())
    );
    assert_eq!(
        editor.presentation_message(),
        Some("  shellcmdflag=\u{fffd}\nE518: Unknown option: badoption=x")
    );
}

#[test]
fn set_error_after_expansion_keeps_the_same_set_separator() {
    use rv_engine::{Effect, Event};
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.execute_ex("set sw? sh=$RV_VALUE badoption=x | set nu");
    let Effect::ExpandOption { request, .. } = effects[0] else {
        panic!("expand")
    };
    editor.handle(Event::OptionExpanded {
        request,
        result: Ok("/bin/sh".into()),
    });
    assert_eq!(
        editor.message(),
        Some("  shiftwidth=8\nE518: Unknown option: badoption=x")
    );
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
}

#[test]
fn set_spaced_assignment_resumes_after_environment_expansion() {
    use rv_engine::{Effect, Event};
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.execute_ex("set sh \t=$RV_VALUE sw \u{16}=4 | set nu");
    let Effect::ExpandOption { request, .. } = effects[0] else {
        panic!("expected option expansion")
    };
    editor.handle(Event::OptionExpanded {
        request,
        result: Ok("/bin/sh".into()),
    });
    assert_eq!(editor.message(), None);
    assert_eq!(editor.option("sw"), Some(&OptionValue::Int(4)));
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
}

#[test]
fn diagnostic_redirection_newlines_do_not_create_empty_screen_rows() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_ex("set sw? | set t_zz?");
    assert_eq!(
        editor.message_bytes(),
        Some(b"  shiftwidth=8\n\n\nE846: Key code not set: t_zz?".as_slice())
    );
    assert_eq!(
        editor.presentation_message(),
        Some("  shiftwidth=8\nE846: Key code not set: t_zz?")
    );
}

#[test]
fn expanded_set_errors_activate_the_output_pager_for_typed_input() {
    use rv_engine::{Effect, Event, Key};
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let mut effects = Vec::new();
    for c in ":set sw? sh=$RV_VALUE badoption=x\r".chars() {
        effects.extend(editor.handle(Event::Key(if c == '\r' {
            Key::Enter
        } else {
            Key::Char(c)
        })));
    }
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::ExpandOption { request, .. } => Some(*request),
            _ => None,
        })
        .unwrap();
    editor.handle(Event::OptionExpanded {
        request,
        result: Ok("/bin/sh".into()),
    });
    let output = editor
        .history_output()
        .expect("query and diagnostic output");
    let lines = output.message_lines().unwrap();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].display(), "  shiftwidth=8");
    assert_eq!(lines[1].display(), "E518: Unknown option: badoption=x");
}
