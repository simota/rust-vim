use rv_engine::{Editor, Effect, Event};
use std::rc::Rc;

#[test]
fn successive_print_and_set_outputs_remain_in_command_order() {
    let mut mismatches = Vec::new();
    for (command, expected) in [
        ("1p | 2p", "First\n  Second"),
        ("set report? | 2p", "  report=2\n  Second"),
        ("1p | set report?", "First\n  report=2"),
        ("1p | 2,3p", "First\n  Second\nThird"),
        ("1,2p | 3p", "First\n  Second\nThird"),
        ("1,2p | set report?", "First\n  Second\n  report=2"),
        ("1p | 2s/Second/Change/p", "First\n  Change"),
    ] {
        let mut editor = Editor::with_text("First\n  Second\nThird".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        let mut effects = editor.execute_ex(command);
        while effects == [Effect::ContinueInput] {
            effects = editor.handle(Event::ContinueInput);
        }
        assert!(effects.is_empty(), "{effects:?}");
        let printed = if let Some(output) = editor.history_output() {
            output.raw_lines().join("\n")
        } else {
            editor.message().unwrap_or("").into()
        };
        if printed != expected {
            mismatches.push((command, expected, printed));
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:#?}");
}

#[test]
fn independent_print_ranges_replace_the_previous_output() {
    let mut editor = Editor::with_text("First\n  Second\nThird".into())
        .with_ex_handler(Rc::new(rv_ex::Executor));
    assert!(editor.execute_ex("1,2p").is_empty());
    assert_eq!(
        editor.history_output().unwrap().raw_lines(),
        ["First", "  Second"]
    );
    assert!(editor.execute_ex("2,3p").is_empty());
    assert_eq!(
        editor.history_output().unwrap().raw_lines(),
        ["  Second", "Third"]
    );
}
