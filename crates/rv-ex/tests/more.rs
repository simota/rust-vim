use rv_engine::{Editor, OptionValue};
use std::rc::Rc;

#[test]
fn more_has_global_boolean_updates_and_distinct_vi_and_vim_defaults() {
    for (command, expected) in [
        ("set more&", true),
        ("set more&vi", false),
        ("set more&vim", true),
        ("set more!", false),
        ("setlocal more&vi", false),
        ("setglobal more&vi", false),
    ] {
        let mut editor = Editor::with_text("a".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        editor.execute_ex(command);
        assert_eq!(
            editor.option("more"),
            Some(&OptionValue::Bool(expected)),
            "{command}"
        );
    }
}
