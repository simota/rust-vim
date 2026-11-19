use rv_engine::{Editor, Effect, Event, OptionValue, RegisterName};
use std::rc::Rc;

const E21: &str = "E21: Cannot make changes, 'modifiable' is off";

#[test]
fn reloading_an_unnamed_buffer_reports_the_native_filename_error() {
    let mut e = editor("");
    run(&mut e, "set noma");
    assert!(run(&mut e, "edit!").is_empty());
    assert_eq!(e.message(), Some("E32: No file name"));
}

#[test]
fn typed_refusals_omit_the_script_command_suffix_and_stop_the_tail() {
    for command in ["read !sh child", "delete | setglobal number"] {
        let mut e = editor("AB");
        run(&mut e, "set noma");
        for c in format!(":{command}").chars() {
            assert!(e.handle(Event::Key(rv_engine::Key::Char(c))).is_empty());
        }
        assert!(e.handle(Event::Key(rv_engine::Key::Enter)).is_empty());
        assert_eq!(e.message(), Some(E21));
        assert_eq!(e.buffer().text(), "AB");
        assert_eq!(e.global_option("number"), Some(&OptionValue::Bool(false)));
    }
}

#[test]
fn typed_filter_refusal_waits_for_acknowledgement_without_starting_a_child() {
    let mut e = editor("AB");
    run(&mut e, "set noma");
    for c in ":%!sh child".chars() {
        assert!(e.handle(Event::Key(rv_engine::Key::Char(c))).is_empty());
    }
    assert!(e.handle(Event::Key(rv_engine::Key::Enter)).is_empty());
    assert_eq!(e.message(), Some(E21));
    assert!(e.command_needs_response());
    e.handle(Event::Key(rv_engine::Key::Enter));
    assert!(!e.command_needs_response());
    assert_eq!(e.buffer().text(), "AB");
}

fn editor(text: &str) -> Editor {
    let mut e = Editor::with_text(text.into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.set_time(1000);
    e
}
fn run(e: &mut Editor, command: &str) -> Vec<Effect> {
    let mut effects = e.execute_ex(command);
    let mut external = Vec::new();
    while !effects.is_empty() {
        let mut next = Vec::new();
        for effect in effects {
            match effect {
                Effect::ContinueInput => next.extend(e.handle(Event::ContinueInput)),
                effect => external.push(effect),
            }
        }
        effects = next;
    }
    external
}
fn pattern(e: &Editor) -> String {
    e.register(RegisterName::new('/').unwrap())
        .map_or_else(String::new, |r| r.text.as_str().to_owned())
}

#[test]
fn modifying_commands_deny_before_range_argument_or_filename_work() {
    // Fixed Native7: numeric bounds, reverse range, bang and arguments follow E21.
    for command in [
        "delete",
        "99delete",
        "2,1delete",
        "delete!",
        "delete :",
        "1copy 2",
        "1move 2",
        "read other",
        "99read other",
        "read ++bad other",
        "read *.txt",
    ] {
        let mut e = editor("AB\nnext");
        run(&mut e, "set noma");
        let effects = run(&mut e, command);
        assert!(effects.is_empty(), "{command}: {effects:?}");
        assert_eq!(
            e.message(),
            Some(format!("{E21}: {command}").as_str()),
            "{command}"
        );
        assert_eq!(e.buffer().text(), "AB\nnext", "{command}");
        assert_eq!(e.buffer().undo_sequence(), 0, "{command}");
        assert!(!e.is_modified(), "{command}");
    }
}

#[test]
fn refusal_stops_a_bar_continuation_for_line_operations_and_ordinary_undo() {
    let mut e = editor("AB\nnext");
    run(&mut e, "normal! A1\x1b");
    run(&mut e, "set noma");
    for command in ["delete | setglobal number", "undo | setglobal number"] {
        assert!(run(&mut e, command).is_empty());
        assert!(e.message().unwrap_or("").starts_with(E21), "{command}");
        assert_eq!(e.buffer().text(), "AB1\nnext");
        assert_eq!(e.global_option("number"), Some(&OptionValue::Bool(false)));
    }
}

#[test]
fn failed_substitution_keeps_the_new_replacement_and_the_previous_pattern() {
    let mut e = editor("AB\nnext");
    run(&mut e, "%s/A/B/");
    run(&mut e, "undo");
    run(&mut e, "set noma");
    assert!(run(&mut e, "%s/B/Z/").is_empty());
    assert_eq!(e.message(), Some(E21));
    assert_eq!(e.buffer().text(), "AB\nnext");
    assert_eq!(pattern(&e), "A");
    run(&mut e, "set ma");
    run(&mut e, "%s");
    assert_eq!(e.buffer().text(), "ZB\nnext");
}

#[test]
fn counting_is_allowed_and_special_join_records_its_pattern_before_refusal() {
    let mut e = editor("AB\nnext");
    run(&mut e, "set noma");
    run(&mut e, "%s/A/Z/n");
    assert_eq!(e.buffer().text(), "AB\nnext");
    assert!(!e.is_modified());
    assert_eq!(pattern(&e), "A");
    run(&mut e, r"%s/\n//");
    assert_eq!(e.message(), Some(E21));
    assert_eq!(e.buffer().text(), "AB\nnext");
    assert_eq!(pattern(&e), r"\n");
    let mut single = editor("AB");
    run(&mut single, "set noma");
    run(&mut single, r"%s/\n//");
    assert_eq!(single.message(), None);
    assert_eq!(single.buffer().text(), "AB");
    assert_eq!(pattern(&single), r"\n");
}

#[test]
fn search_failure_precedes_refusal_but_a_successful_address_keeps_its_pattern() {
    let mut e = editor("AB\nnext");
    run(&mut e, "set noma");
    run(&mut e, "/absent/delete");
    assert!(
        e.message()
            .unwrap()
            .ends_with("E486: Pattern not found: absent")
    );
    assert_eq!(pattern(&e), "absent");
    run(&mut e, "/AB/delete");
    assert!(
        e.message()
            .unwrap()
            .ends_with(&format!("{E21}: /AB/delete"))
    );
    assert_eq!(pattern(&e), "AB");
    assert_eq!(e.buffer().text(), "AB\nnext");
}

#[test]
fn numeric_prefix_undo_is_absolute_and_remains_allowed() {
    let mut e = editor("AB");
    run(&mut e, "normal! A1\x1b");
    run(&mut e, "set noma");
    run(&mut e, "0undo");
    assert_eq!(e.buffer().text(), "AB");
    assert_eq!(e.option("ma"), Some(&OptionValue::Bool(false)));
    run(&mut e, "1undo");
    assert_eq!(e.buffer().text(), "AB1");
    assert!(!e.message().unwrap_or("").starts_with(E21));
}

#[test]
fn filters_keep_bounds_and_backwards_range_errors_before_denial() {
    let mut e = editor("AB\nnext");
    run(&mut e, "set noma");
    assert!(run(&mut e, "99!cat").is_empty());
    assert!(e.message().unwrap().starts_with("E16:"));
    assert!(run(&mut e, "2,1!cat").is_empty());
    // Native9 uses normal execution: silent! in Native7 had auto-swapped this range.
    assert_eq!(e.message(), Some("E493: Backwards range given"));
    assert!(!e.range_confirmation_is_pending());
    assert_eq!(e.buffer().text(), "AB\nnext");
}

#[test]
fn file_option_errors_keep_the_modifiable_diagnostic() {
    for argument in ["ff=dos", "ff=invalid", "fenc=latin1"] {
        let mut e = editor("AB");
        run(&mut e, "set noma");
        run(&mut e, &format!("set {argument}"));
        assert_eq!(e.message(), Some(format!("{E21}: {argument}").as_str()));
        assert_eq!(e.buffer().text(), "AB");
    }
}

#[test]
fn a_refused_first_substitute_does_not_create_a_reusable_pattern() {
    let mut e = editor("AB");
    run(&mut e, "set noma");
    run(&mut e, "%s/A/Z/");
    assert_eq!(e.message(), Some(E21));
    run(&mut e, "set ma");
    run(&mut e, "%s");
    assert_eq!(
        e.message(),
        Some("E33: No previous substitute regular expression")
    );
    assert_eq!(e.buffer().text(), "AB");
}
