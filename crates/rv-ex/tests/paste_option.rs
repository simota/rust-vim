use rv_engine::{Editor, OptionValue};
use std::rc::Rc;

fn spacing(editor: &Editor) -> [Option<&OptionValue>; 6] {
    [
        editor.option("et"),
        editor.global_option("et"),
        editor.option("tw"),
        editor.global_option("tw"),
        editor.option("wm"),
        editor.global_option("wm"),
    ]
}

#[test]
fn paste_restores_local_and_global_spacing_after_reapplication() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_ex("set et tw=19 wm=5");
    editor.execute_ex("setlocal noet tw=15 wm=3");
    let no = Some(&OptionValue::Bool(false));
    let yes = Some(&OptionValue::Bool(true));
    let zero = Some(&OptionValue::Int(0));
    let old = spacing(&editor).map(|value| value.cloned());
    editor.execute_ex("setglobal paste");
    assert_eq!(editor.option("paste"), yes);
    assert_eq!(spacing(&editor), [no, yes, zero, zero, zero, zero]);

    editor.execute_ex("setlocal et tw=4 wm=2");
    editor.execute_ex("setglobal noet tw=7 wm=4");
    editor.execute_ex("set paste");
    assert_eq!(spacing(&editor), [no, no, zero, zero, zero, zero]);

    editor.execute_ex("setlocal nopaste");
    assert_eq!(editor.option("paste"), no);
    assert_eq!(spacing(&editor).map(|value| value.cloned()), old);
}

#[test]
fn new_buffer_inherits_the_spacing_to_restore_on_nopaste() {
    let mut editor = Editor::with_text("one".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_ex("set et tw=19 wm=5");
    editor.execute_ex("setlocal noet tw=13 wm=2");
    editor.execute_ex("set paste");
    let old = editor
        .window(editor.active_window_id())
        .unwrap()
        .buffer_id();
    editor.execute_ex("enew");
    assert_ne!(
        editor
            .window(editor.active_window_id())
            .unwrap()
            .buffer_id(),
        old
    );
    assert_eq!(editor.option("et"), Some(&OptionValue::Bool(true)));
    assert_eq!(editor.option("tw"), Some(&OptionValue::Int(0)));
    editor.execute_ex("set nopaste");
    assert_eq!(editor.option("et"), Some(&OptionValue::Bool(true)));
    assert_eq!(editor.option("tw"), Some(&OptionValue::Int(19)));
    assert_eq!(editor.option("wm"), Some(&OptionValue::Int(5)));
}
