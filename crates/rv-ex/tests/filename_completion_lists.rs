use rv_engine::{Editor, OptionValue};
use std::rc::Rc;
#[test]
fn native_completion_string_list_operations() {
    let cases: &[(&str, &str, &str, &str)] = include!("fixtures/filename_completion_lists.rs");
    assert_eq!(cases.len(), 576);
    for (index, &(name, old, command, expected)) in cases.iter().enumerate() {
        let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        e.set_option(name, OptionValue::Str(old.into())).unwrap();
        assert!(e.execute_ex(command).is_empty());
        assert_eq!(e.message(), None, "case {index}: {command}");
        assert_eq!(
            e.option(name),
            Some(&OptionValue::Str(expected.into())),
            "case {index}: {old:?} -> {command}"
        );
    }
}
