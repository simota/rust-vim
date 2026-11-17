use rv_engine::{Editor, OptionScope, OptionValue, option_definition};
use std::rc::Rc;

#[test]
fn fileformats_preserves_spelling_and_uses_unique_comma_list_operations() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    for (command, expected) in [
        ("set ffs=unix,dos", "unix,dos"),
        ("set ffs+=unix", "unix,dos"),
        ("set ffs^=mac", "mac,unix,dos"),
        ("set ffs-=unix", "mac,dos"),
        ("setlocal ffs=unix,unix", "unix,unix"),
        ("setglobal ffs=unix,", "unix,"),
        ("set ffs=", ""),
    ] {
        editor.execute_ex(command);
        assert_eq!(editor.message(), None, "{command}");
        assert_eq!(
            editor.option("ffs"),
            Some(&OptionValue::Str(expected.into()))
        );
        assert_eq!(editor.global_option("ffs"), editor.option("ffs"));
        assert!(!editor.is_modified());
    }
    assert_eq!(option_definition("ffs").unwrap().scope, OptionScope::Global);
}

#[test]
fn invalid_format_lists_leave_the_previous_value_and_file_metadata_unchanged() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_ex("set ffs=mac,unix");
    assert_eq!(editor.message(), None);
    let file_options = editor.file_options();
    for invalid in ["unix,,dos", ",dos", "UNIX", "unknown"] {
        editor.execute_ex(&format!("set ffs={invalid}"));
        assert!(
            editor
                .message()
                .is_some_and(|message| message.starts_with("E474:")),
            "{invalid}: {:?}",
            editor.message()
        );
        assert_eq!(
            editor.global_option("ffs"),
            Some(&OptionValue::Str("mac,unix".into()))
        );
        assert_eq!(editor.file_options(), file_options);
        assert!(!editor.is_modified());
    }
}

#[test]
fn vi_reset_disables_detection_while_vim_reset_restores_unix_dos() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    for (command, expected) in [
        ("set ffs=mac", "mac"),
        ("set ffs&vi", ""),
        ("set ffs&vim", "unix,dos"),
        ("set ffs=mac", "mac"),
        ("set ffs&", "unix,dos"),
    ] {
        editor.execute_ex(command);
        assert_eq!(editor.message(), None);
        assert_eq!(
            editor.option("ffs"),
            Some(&OptionValue::Str(expected.into())),
            "{command}"
        );
    }
}
