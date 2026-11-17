use rv_engine::{Editor, OptionScope, OptionValue, option_definition};
use std::rc::Rc;

#[test]
fn fileencodings_keeps_candidate_spelling_order_and_comma_list_operations() {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    for (command, expected) in [
        ("set fencs=UTF8,cp932", "UTF8,cp932"),
        ("set fencs+=UTF8", "UTF8,cp932,UTF8"),
        ("set fencs^=latin1", "latin1,UTF8,cp932,UTF8"),
        ("set fencs-=UTF8", "latin1,cp932,UTF8"),
        ("setlocal fencs=unknown,utf8", "unknown,utf8"),
        ("setglobal fencs=", ""),
    ] {
        e.execute_ex(command);
        assert_eq!(e.message(), None, "{command}");
        assert_eq!(e.option("fencs"), Some(&OptionValue::Str(expected.into())));
        assert_eq!(e.global_option("fencs"), e.option("fencs"));
        assert!(!e.is_modified());
    }
    assert_eq!(
        option_definition("fencs").unwrap().scope,
        OptionScope::Global
    );
}
