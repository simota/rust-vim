use rv_engine::{Editor, Effect, Event};
use std::rc::Rc;

#[test]
fn global_does_not_execute_its_body_on_an_unread_startup_argument() {
    for command in [
        "g/^/normal! iZ",
        "g/^/read other",
        "v/x/normal! iZ",
        "v/x/read other",
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor.arm_startup_argument("argument".into());
        let mut effects = editor.execute_script_ex(command);
        for _ in 0..16 {
            if effects.iter().any(|e| {
                matches!(
                    e,
                    Effect::LoadFile { .. } | Effect::LoadFileConfigured { .. }
                )
            }) {
                break;
            }
            if !editor.command_is_pending() {
                break;
            }
            effects.extend(editor.handle(Event::ContinueInput));
        }
        assert!(
            !effects.iter().any(|e| matches!(
                e,
                Effect::LoadFile { .. } | Effect::LoadFileConfigured { .. }
            )),
            "{command}"
        );
        assert_eq!(editor.buffer().version(), 0, "{command}");
        assert_eq!(editor.buffer().undo_sequence(), 0, "{command}");
        assert!(!editor.command_is_pending(), "{command}");
    }
}

#[test]
fn global_still_executes_on_a_loaded_empty_buffer() {
    for command in ["g/^/normal! iZ", "v/x/normal! iZ"] {
        let mut editor = Editor::with_text("".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        let mut effects = editor.execute_script_ex(command);
        while editor.command_is_pending() {
            effects.extend(editor.handle(Event::ContinueInput));
        }
        assert!(
            effects
                .iter()
                .all(|effect| matches!(effect, Effect::ContinueInput)),
            "{command}: {effects:?}"
        );
        assert_eq!(editor.buffer().text(), "Z", "{command}");
        assert_eq!(editor.buffer().undo_sequence(), 1, "{command}");
    }
}
