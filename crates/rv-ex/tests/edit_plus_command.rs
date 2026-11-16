use rv_engine::{Editor, Effect, Event, OptionValue, RequestId};
use std::rc::Rc;

fn editor() -> Editor {
    Editor::with_text("OLD\nOLD2\nOLD3".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}

#[test]
fn an_inner_error_keeps_the_outer_tail_and_its_diagnostic() {
    let mut editor = editor();
    let effects = editor.execute_ex("edit +bogus new | set report=9");
    let load = request(&effects, "new");
    let effects = loaded(&mut editor, load);
    drain(&mut editor, effects);
    assert_eq!(editor.option("report"), Some(&OptionValue::Int(9)));
    assert_eq!(
        editor.message(),
        Some("\"new\" [New]\nE492: Not an editor command: bogus")
    );
    assert_eq!(editor.buffer().text(), "first\n  second\nlast");
}

#[test]
fn nested_io_finishes_before_the_outer_tail() {
    let mut editor = editor();
    let effects = editor.execute_ex(r"edit +edit\ third new | set report=9");
    let first = request(&effects, "new");
    let effects = loaded(&mut editor, first);
    let second = request(&effects, "third");
    assert_ne!(first, second);
    assert_eq!(editor.option("report"), Some(&OptionValue::Int(2)));
    let effects = loaded(&mut editor, second);
    drain(&mut editor, effects);
    assert_eq!(editor.option("report"), Some(&OptionValue::Int(9)));
    editor.execute_ex("set report=5");
    let effects = loaded(&mut editor, first);
    drain(&mut editor, effects);
    let effects = loaded(&mut editor, second);
    drain(&mut editor, effects);
    assert_eq!(editor.option("report"), Some(&OptionValue::Int(5)));
}

#[test]
fn load_failure_drops_the_plus_command_and_outer_tail() {
    let mut editor = editor();
    let effects = editor.execute_ex(r"edit +set\ nu new | set report=9");
    let load = request(&effects, "new");
    let effects = editor.handle(Event::FileLoaded {
        request: load,
        result: Err(rv_core::IoError("load failed".into())),
    });
    drain(&mut editor, effects);
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.option("report"), Some(&OptionValue::Int(2)));
    assert_eq!(editor.buffer().text(), "OLD\nOLD2\nOLD3");
    let effects = loaded(&mut editor, load);
    drain(&mut editor, effects);
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.option("report"), Some(&OptionValue::Int(2)));
}

#[test]
fn interruption_cancels_the_owned_plus_command_and_tail() {
    let mut editor = editor();
    let effects = editor.execute_ex(r"edit +set\ nu new | set report=9");
    let load = request(&effects, "new");
    editor.handle(Event::Interrupt);
    let effects = loaded(&mut editor, load);
    drain(&mut editor, effects);
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.option("report"), Some(&OptionValue::Int(2)));
    assert_eq!(editor.buffer().text(), "OLD\nOLD2\nOLD3");
}

#[test]
fn confirmation_reads_past_the_outer_continuation_barrier() {
    let mut editor = editor();
    let effects = editor.execute_ex("edit +%s/first/FIRST/c new | set report=9");
    let load = request(&effects, "new");
    let effects = loaded(&mut editor, load);
    drain(&mut editor, effects);
    assert!(editor.substitution_is_waiting());
    assert_eq!(editor.option("report"), Some(&OptionValue::Int(2)));
    let effects = editor.handle(Event::Key(rv_engine::Key::Char('y')));
    drain(&mut editor, effects);
    assert_eq!(editor.buffer().text(), "FIRST\n  second\nlast");
    assert_eq!(editor.option("report"), Some(&OptionValue::Int(9)));
}

#[test]
fn a_plus_command_quit_discards_the_outer_tail() {
    let mut editor = editor();
    let effects = editor.execute_ex("edit +q! new | set report=9");
    let load = request(&effects, "new");
    let effects = loaded(&mut editor, load);
    assert!(effects.contains(&Effect::Quit));
    assert_eq!(editor.option("report"), Some(&OptionValue::Int(2)));
}

#[test]
fn normal_inside_plus_keeps_the_file_report_until_following_typed_input() {
    let mut editor = editor();
    let effects = editor.execute_ex(r"edit +normal!\ x new | set report=9");
    let load = request(&effects, "new");
    let effects = editor.handle(Event::FileLoaded {
        request: load,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: "first\n  second\nlast".into(),
            options: Default::default(),
            meta: Some(rv_core::FileMeta {
                len: 20,
                modified: None,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    drain(&mut editor, effects);
    assert_eq!(editor.buffer().text(), "irst\n  second\nlast");
    assert_eq!(editor.message(), Some("\"new\" 3L, 20B"));
    editor.handle(Event::Key(rv_engine::Key::Char('l')));
    assert!(editor.message().is_none());
}

#[test]
fn an_inner_error_keeps_the_preceding_file_report_in_its_output() {
    let mut editor = editor();
    let effects = editor.execute_ex("edit +bogus new | set report=9");
    let load = request(&effects, "new");
    let effects = editor.handle(Event::FileLoaded {
        request: load,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: "first\n  second\nlast".into(),
            options: Default::default(),
            meta: Some(rv_core::FileMeta {
                len: 20,
                modified: None,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    drain(&mut editor, effects);
    assert_eq!(
        editor.message(),
        Some("\"new\" 3L, 20B\nE492: Not an editor command: bogus")
    );
    assert_eq!(editor.option("report"), Some(&OptionValue::Int(9)));
}

fn request(effects: &[Effect], name: &str) -> RequestId {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, path }
            | Effect::LoadFileConfigured { request, path, .. } => {
                assert_eq!(path.to_str(), Some(name));
                Some(*request)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("expected load {name}: {effects:?}"))
}

fn loaded(editor: &mut Editor, request: RequestId) -> Vec<Effect> {
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: "first\n  second\nlast".into(),
            options: Default::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    })
}

fn drain(editor: &mut Editor, mut effects: Vec<Effect>) {
    for _ in 0..100 {
        if !effects.contains(&Effect::ContinueInput) {
            return;
        }
        effects = editor.handle(Event::ContinueInput);
    }
    panic!("plus command did not finish");
}

#[test]
fn plus_commands_execute_after_loading_before_the_outer_tail() {
    for (plus, text, cursor, number, shiftwidth) in [
        ("+", "first\n  second\nlast", (2, 0), false, 8),
        ("+2", "first\n  second\nlast", (1, 2), false, 8),
        ("+99", "first\n  second\nlast", (2, 0), false, 8),
        ("+0", "first\n  second\nlast", (0, 0), false, 8),
        ("+/second", "first\n  second\nlast", (1, 2), false, 8),
        (r"+set\ nu", "first\n  second\nlast", (0, 0), true, 8),
        (
            r"+set\ nu|set\ sw=3",
            "first\n  second\nlast",
            (0, 0),
            true,
            3,
        ),
        (r"+normal!\ x", "irst\n  second\nlast", (0, 0), false, 8),
        (r"+normal!\ x|x", "rst\n  second\nlast", (0, 0), false, 8),
    ] {
        let mut editor = editor();
        let effects = editor.execute_ex(&format!("edit {plus} new | set report=9"));
        let load = request(&effects, "new");
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
        assert_eq!(editor.option("report"), Some(&OptionValue::Int(2)));
        let effects = loaded(&mut editor, load);
        drain(&mut editor, effects);
        assert_eq!(
            editor.buffer().text(),
            text,
            "{plus}: {:?}",
            editor.message()
        );
        assert_eq!(editor.cursor(), cursor, "{plus}");
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(number)));
        assert_eq!(
            editor.option("shiftwidth"),
            Some(&OptionValue::Int(shiftwidth))
        );
        assert_eq!(editor.option("report"), Some(&OptionValue::Int(9)));
    }
}
