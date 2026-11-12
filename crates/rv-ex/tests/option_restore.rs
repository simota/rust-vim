use rv_engine::{Editor, OptionTarget, OptionValue};
use std::rc::Rc;
#[test]
fn option_less_than_restores_current_global_value_to_its_target() {
    for command in ["set", "setlocal", "setglobal"] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor
            .set_option_with_target("sw", OptionValue::Int(3), OptionTarget::Global)
            .unwrap();
        editor
            .set_option_with_target("sw", OptionValue::Int(7), OptionTarget::Local)
            .unwrap();
        editor.execute_ex(&format!("{command} sw<"));
        assert_eq!(editor.message(), None, "{command}");
        assert_eq!(
            editor.option("sw"),
            Some(&OptionValue::Int(if command == "setglobal" {
                7
            } else {
                3
            }))
        );
        assert_eq!(editor.global_option("sw"), Some(&OptionValue::Int(3)));
    }
}

#[test]
fn boolean_restore_ignores_no_and_inv_but_other_types_reject_them() {
    for prefix in ["", "no", "inv"] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor
            .set_option_with_target("nu", OptionValue::Bool(true), OptionTarget::Global)
            .unwrap();
        editor.execute_ex(&format!("setlocal {prefix}nu<"));
        assert_eq!(editor.message(), None);
        assert_eq!(editor.option("nu"), Some(&OptionValue::Bool(true)));
    }
    for word in ["nosw<", "invsh<"] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor.execute_ex(&format!("set sw? {word} | set nu"));
        assert_eq!(
            editor.message(),
            Some(format!("  shiftwidth=8\nE474: Invalid argument: {word}").as_str())
        );
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    }
}

#[test]
fn invalid_restore_suffix_keeps_both_local_and_global_values() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_ex("setglobal sw=3 | setlocal sw=7 | setlocal sw<bad");
    assert_eq!(editor.message(), Some("E488: Trailing characters: sw<bad"));
    assert_eq!(editor.option("sw"), Some(&OptionValue::Int(7)));
    assert_eq!(editor.global_option("sw"), Some(&OptionValue::Int(3)));
}
