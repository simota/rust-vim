use rv_engine::{Editor, Effect, Event, OptionValue};
use std::rc::Rc;

fn editor() -> Editor {
    Editor::default().with_ex_handler(Rc::new(rv_ex::Executor))
}

fn file(editor: &mut Editor, command: &str, text: &str) -> Vec<Effect> {
    let mut effects = editor.execute_ex(command);
    while effects == [Effect::ContinueInput] {
        effects = editor.handle(Event::ContinueInput);
    }
    let request = match effects.as_slice() {
        [Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. }] => *request,
        other => panic!("unexpected effects: {other:?}"),
    };
    let mut effects = editor.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            text: text.into(),
            options: rv_core::FileOptions::default(),
            meta: Some(rv_core::FileMeta {
                modified: None,
                len: text.len() as u64 + 1,
            }),
            readonly: false,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    while effects == [Effect::ContinueInput] {
        effects = editor.handle(Event::ContinueInput);
    }
    effects
}

fn width(editor: &Editor) -> (Option<&OptionValue>, Option<&OptionValue>) {
    (editor.option("tw"), editor.global_option("tw"))
}

#[test]
fn opening_a_file_applies_scoped_width_and_tab_options() {
    let mut editor = editor();
    editor.execute_ex("set modeline tw=7");
    let text = "/* Vim: set tw=11 et: */\nbody";
    assert!(file(&mut editor, "edit body", text).is_empty());
    assert_eq!(editor.buffer().text(), text);
    assert_eq!(
        width(&editor),
        (Some(&OptionValue::Int(11)), Some(&OptionValue::Int(7)))
    );
    assert_eq!(editor.option("et"), Some(&OptionValue::Bool(true)));
    assert_eq!(editor.global_option("et"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.buffer().undo_sequence(), 0);
}

#[test]
fn modelines_set_tabstop_and_numberwidth_without_changing_global_defaults() {
    let mut editor = editor();
    editor.execute_ex("set modeline ts=6 nuw=5");
    let text = "/* vim: set ts=4 nuw=7: */\nbody";
    assert!(file(&mut editor, "edit body", text).is_empty());
    assert_eq!(editor.buffer().text(), text);
    assert_eq!(editor.option("ts"), Some(&OptionValue::Int(4)));
    assert_eq!(editor.option("nuw"), Some(&OptionValue::Int(7)));
    assert_eq!(editor.global_option("ts"), Some(&OptionValue::Int(6)));
    assert_eq!(editor.global_option("nuw"), Some(&OptionValue::Int(5)));
}

#[test]
fn modelines_scan_top_ascending_and_bottom_descending_without_overlap() {
    let mut editor = editor();
    editor.execute_ex("set modeline modelines=2");
    file(
        &mut editor,
        "edit body",
        "vim: tw=7\nvim: tw=8\nvim: tw=9\nbody\nvim: tw=21\nvim: tw=22",
    );
    assert_eq!(editor.option("tw"), Some(&OptionValue::Int(21)));
    file(&mut editor, "edit other", "vim: tw=7\nvim: tw=8\nvim: tw=9");
    assert_eq!(editor.option("tw"), Some(&OptionValue::Int(9)));
}

#[test]
fn nomodeline_takes_effect_after_the_current_line() {
    let mut editor = editor();
    editor.execute_ex("set modeline");
    file(
        &mut editor,
        "edit body",
        "vim: nomodeline:tw=11:et\nvim: tw=23 noet",
    );
    assert_eq!(editor.option("ml"), Some(&OptionValue::Bool(false)));
    assert_eq!(editor.global_option("ml"), Some(&OptionValue::Bool(true)));
    assert_eq!(editor.option("tw"), Some(&OptionValue::Int(11)));
    assert_eq!(editor.option("et"), Some(&OptionValue::Bool(true)));
}

#[test]
fn binary_reads_and_line_insertion_keep_their_own_modeline_scope() {
    for (setup, operation) in [
        ("set modeline", "edit ++bin body"),
        ("set modeline", "read body"),
        ("set nomodeline", "edit body"),
        ("set modeline modelines=0", "edit body"),
    ] {
        let mut editor = editor();
        editor.execute_ex(setup);
        file(&mut editor, operation, "vim: tw=11 et");
        assert_eq!(
            editor.option("tw"),
            Some(&OptionValue::Int(0)),
            "{operation}"
        );
        assert_eq!(
            editor.option("et"),
            Some(&OptionValue::Bool(false)),
            "{operation}"
        );
    }
}

#[test]
fn a_modeline_error_keeps_loaded_text_and_stops_the_bar_continuation() {
    let mut editor = editor();
    let text = "vim: tw=-1 et\nvim: tw=31";
    file(&mut editor, "edit body | setlocal tw=25", text);
    assert_eq!(editor.buffer().text(), text);
    assert_eq!(editor.option("tw"), Some(&OptionValue::Int(0)));
    assert_eq!(editor.option("et"), Some(&OptionValue::Bool(false)));
    assert!(editor.message().unwrap().starts_with("E487:"));
}

#[test]
fn file_modelines_use_only_the_allowed_set_options() {
    let mut editor = editor();
    let original_shell = editor.option("shell").cloned();
    file(&mut editor, "edit body", "vim: tw=11:shell?:et");
    assert_eq!(editor.option("shell").cloned(), original_shell);
    assert_eq!(editor.option("tw"), Some(&OptionValue::Int(11)));
    assert_eq!(editor.option("et"), Some(&OptionValue::Bool(false)));
    assert!(editor.message().unwrap().starts_with("E520:"));
}

#[test]
fn lazy_startup_reads_modelines_from_the_original_before_replacement() {
    let mut editor = editor();
    editor.execute_ex("set modeline modelines=1");
    editor.arm_startup_argument("body".into());
    file(&mut editor, "normal! iX\x1b", "vim: tw=11 number\nlast");
    assert_eq!(editor.buffer().text(), "X\nlast");
    assert_eq!(editor.option("tw"), Some(&OptionValue::Int(11)));
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
}

#[test]
fn document_modeline_configures_global_paragraph_and_section_boundaries() {
    let mut editor = editor();
    editor.execute_ex("set modeline");
    let text = "vim: set para=XP sect=XY:\n.XP\nbody\n.XY\ntail";
    assert!(file(&mut editor, "edit manual", text).is_empty());
    for (option, value) in [("para", "XP"), ("sect", "XY")] {
        assert_eq!(
            editor.global_option(option),
            Some(&OptionValue::Str(value.into()))
        );
    }
    editor.handle(Event::Key(rv_engine::Key::Char('}')));
    assert_eq!(editor.cursor(), (1, 0));
}
