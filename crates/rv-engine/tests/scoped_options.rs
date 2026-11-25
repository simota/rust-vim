use rv_core::{FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, OptionTarget, OptionValue};
fn open(e: &mut Editor, path: &str) {
    let effects = e
        .execute_file_command(rv_engine::FileCommand::Edit {
            path: Some(path.into()),
            force: true,
        })
        .unwrap();
    complete_load(e, &effects, path);
}

fn complete_load(e: &mut Editor, effects: &[Effect], expected: &str) {
    let [Effect::LoadFile { request, path }] = effects else {
        panic!("load")
    };
    assert_eq!(path, std::path::Path::new(expected));
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            readonly: false,
            text: "abc".into(),
            options: FileOptions::default(),
            recovery: None,
            roundtrip_warning: false,
            meta: None,
        }),
    });
}
#[test]
fn local_values_are_restored_when_a_buffer_returns_to_the_window() {
    let mut e = Editor::default();
    open(&mut e, "A");
    e.set_option("sw", OptionValue::Int(4)).unwrap();
    e.set_option("nu", OptionValue::Bool(true)).unwrap();
    open(&mut e, "B");
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(4)));
    assert_eq!(e.option("nu"), Some(&OptionValue::Bool(true)));
    e.set_option("sw", OptionValue::Int(8)).unwrap();
    e.set_option("nu", OptionValue::Bool(false)).unwrap();
    open(&mut e, "A");
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(4)));
    assert_eq!(e.option("nu"), Some(&OptionValue::Bool(true)));
    assert_eq!(e.global_option("sw"), Some(&OptionValue::Int(8)));
    assert_eq!(e.global_option("nu"), Some(&OptionValue::Bool(false)));
}
#[test]
fn local_only_updates_do_not_change_new_buffer_defaults() {
    let mut e = Editor::default();
    open(&mut e, "A");
    e.set_option_with_target("sw", OptionValue::Int(4), OptionTarget::Local)
        .unwrap();
    e.set_option_with_target("nu", OptionValue::Bool(true), OptionTarget::Local)
        .unwrap();
    open(&mut e, "B");
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(8)));
    assert_eq!(e.option("nu"), Some(&OptionValue::Bool(false)));
    open(&mut e, "A");
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(4)));
    assert_eq!(e.option("nu"), Some(&OptionValue::Bool(true)));
}
#[test]
fn global_only_updates_leave_existing_local_values_unchanged() {
    let mut e = Editor::default();
    e.set_option_with_target("sw", OptionValue::Int(3), OptionTarget::Global)
        .unwrap();
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(8)));
    assert_eq!(e.global_option("sw"), Some(&OptionValue::Int(3)));
    open(&mut e, "B");
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(3)));
}

#[test]
fn integer_assignment_repairs_inherited_negative_shiftwidth() {
    let mut e = Editor::default();
    open(&mut e, "A");
    e.set_option("sw", OptionValue::Int(4)).unwrap();
    e.set_option_with_target("sw", OptionValue::Int(-2), OptionTarget::Global)
        .unwrap();
    open(&mut e, "B");
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(-2)));

    assert_eq!(
        e.set_option("tm", OptionValue::Int(30)),
        Err("E487: Argument must be positive".into())
    );
    assert_eq!(e.option("tm"), Some(&OptionValue::Int(30)));
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(8)));
    assert_eq!(e.global_option("sw"), Some(&OptionValue::Int(-2)));

    open(&mut e, "C");
    assert_eq!(
        e.set_option_with_target("scroll", OptionValue::Int(-2), OptionTarget::Local),
        Err("E49: Invalid scroll size".into())
    );
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(8)));
    assert_eq!(e.global_option("sw"), Some(&OptionValue::Int(-2)));
}

#[test]
fn startup_load_keeps_the_existing_initial_local_value() {
    let mut e = Editor::default();
    e.set_option_with_target("sw", OptionValue::Int(3), OptionTarget::Global)
        .unwrap();
    let effects = e.open_file("B".into());
    let Effect::LoadFile { request, .. } = effects[0] else {
        panic!("load")
    };
    e.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            text: "abc".into(),
            options: FileOptions::default(),
            recovery: None,
            roundtrip_warning: false,
            meta: None,
        }),
    });
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(8)));
    assert_eq!(e.global_option("sw"), Some(&OptionValue::Int(3)));
}
#[test]
fn file_mark_jumps_restore_the_window_values_for_the_target_buffer() {
    let mut e = Editor::default();
    open(&mut e, "A");
    e.set_option("sw", OptionValue::Int(4)).unwrap();
    e.set_option("nu", OptionValue::Bool(true)).unwrap();
    for key in ['m', 'A'] {
        e.handle(Event::Key(rv_engine::Key::Char(key)));
    }
    open(&mut e, "B");
    e.set_option("sw", OptionValue::Int(8)).unwrap();
    e.set_option("nu", OptionValue::Bool(false)).unwrap();
    e.handle(Event::Key(rv_engine::Key::Char('`')));
    let effects = e.handle(Event::Key(rv_engine::Key::Char('A')));
    complete_load(&mut e, &effects, "A");
    assert_eq!(e.option("sw"), Some(&OptionValue::Int(4)));
    assert_eq!(e.option("nu"), Some(&OptionValue::Bool(true)));
}
