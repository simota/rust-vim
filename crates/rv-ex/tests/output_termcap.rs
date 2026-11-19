use rv_engine::{CommandLineCompletion, Editor, ExHandler};
use std::rc::Rc;

#[test]
fn output_capability_values_are_independent_of_input_codes() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.set_terminal_output_profile([(*b"cl", b"DEFAULT".as_slice())]);
    editor.set_terminal_code(*b"k2", b"INPUT".to_vec());
    editor.execute_ex("setlocal t_cl=CAP\\ VALUE");
    assert_eq!(
        editor.output_terminal_code(*b"cl"),
        Some(b"CAP VALUE".as_slice())
    );
    assert_eq!(editor.terminal_code(*b"cl"), None);
    assert_eq!(editor.terminal_code(*b"k2"), Some(b"INPUT".as_slice()));
    assert_eq!(
        rv_ex::Executor.complete_command_line(&editor, "set <t_cl>+="),
        CommandLineCompletion::Matches {
            start: 12,
            matches: vec!["DEFAULT".into()]
        }
    );
    assert_eq!(
        rv_ex::Executor.complete_command_line(&editor, "set t_cl+="),
        CommandLineCompletion::Matches {
            start: 10,
            matches: vec!["CAP\\ VALUE".into()]
        }
    );
    editor.execute_ex("set t_cl< t_cl? ");
    assert_eq!(editor.message(), Some("  t_cl=CAP VALUE"));
    editor.execute_ex("set t_cl&vim");
    assert_eq!(
        editor.output_terminal_code(*b"cl"),
        Some(b"DEFAULT".as_slice())
    );
}
