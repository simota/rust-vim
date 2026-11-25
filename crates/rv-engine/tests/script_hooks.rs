use rv_engine::{
    Editor, Effect, Event, FileCommand, Key, ScriptContext, ScriptEdit, ScriptEvent, ScriptHook,
};
use std::{cell::RefCell, rc::Rc};

#[derive(Default)]
struct Hooks(RefCell<Vec<ScriptEvent>>);

impl ScriptHook for Hooks {
    fn run(&self, context: ScriptContext<'_>) -> Result<Vec<ScriptEdit>, String> {
        self.0.borrow_mut().push(context.event);
        match context.event {
            ScriptEvent::BufRead => Ok(vec![ScriptEdit {
                range: 0..0,
                text: "P".into(),
            }]),
            ScriptEvent::BufWrite => Ok(vec![ScriptEdit {
                range: 0..0,
                text: "W".into(),
            }]),
            _ => Ok(Vec::new()),
        }
    }
}

#[test]
fn loaded_text_and_saved_snapshot_pass_the_synchronous_hooks() {
    let hooks = Rc::new(Hooks::default());
    let mut editor = Editor::default().with_script_hook(hooks.clone());
    let open = editor.open_file("test.txt".into());
    let [Effect::LoadFile { request, .. }] = open.as_slice() else {
        panic!("{open:?}");
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: "source".into(),
            options: Default::default(),
            readonly: false,
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert_eq!(editor.buffer().text(), "Psource");
    assert!(editor.is_modified());
    for key in [Key::Char('i'), Key::Char('X'), Key::Escape] {
        editor.handle(Event::Key(key));
    }
    let effects = editor
        .execute_file_command(FileCommand::Write {
            path: None,
            force: false,
            quit: false,
        })
        .unwrap();
    let [Effect::SaveFile { snapshot, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert!(snapshot.text().starts_with("W"));
    let seen = hooks.0.borrow();
    assert_eq!(
        seen.as_slice(),
        [
            ScriptEvent::BufRead,
            ScriptEvent::ModeChanged,
            ScriptEvent::TextChanged,
            ScriptEvent::ModeChanged,
            ScriptEvent::BufWrite
        ]
    );
}

#[test]
fn invalid_later_edits_do_not_apply_earlier_edits() {
    struct Invalid;
    impl ScriptHook for Invalid {
        fn run(&self, _: ScriptContext<'_>) -> Result<Vec<ScriptEdit>, String> {
            Ok(vec![
                ScriptEdit {
                    range: 0..0,
                    text: "日".into(),
                },
                ScriptEdit {
                    range: 1..2,
                    text: "bad".into(),
                },
            ])
        }
    }
    let mut editor = Editor::with_text("present".into()).with_script_hook(Rc::new(Invalid));
    editor.handle(Event::Key(Key::Char('i')));
    assert_eq!(editor.buffer().text(), "present");
    assert!(editor.presentation_message().unwrap().contains("Lua"));
}
