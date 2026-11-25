use rv_engine::{ByteText, CommandLineCompletion, Editor, ExHandler};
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

#[test]
fn input_termcap_aliases_use_the_two_original_name_bytes() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    for name in [[0xff, b'x'], [b'x', 0xff], [0xc3, 0xa9]] {
        editor.set_terminal_code(name, b"before".to_vec());
        let assignment = ByteText::from_bytes(&[b"set <*t_", name.as_slice(), b">=after"].concat());
        editor.execute_ex_text(&assignment);
        assert_eq!(editor.terminal_code(name), Some(b"after".as_slice()));

        let query = ByteText::from_bytes(&[b"set <*t_", name.as_slice(), b"Tail>?"].concat());
        editor.execute_ex_text(&query);
        assert!(editor.message_bytes().unwrap().ends_with(b"after"));
    }
}

#[test]
fn invalid_raw_special_key_names_report_unknown_option_and_stop() {
    let cases: &[(&[u8], &str)] = &[
        (b"<\xff>", "<<ff>>"),
        (b"<C-\xff>", "<C-<ff>>"),
        (b"<M-\xff>", "<M-<ff>>"),
        (b"<S-\x80>", "<S-<80>>"),
        (b"<Bad\xfe>", "<Bad<fe>>"),
    ];
    for &(name, displayed) in cases {
        for suffix in ["?", "=ABC", "&"] {
            let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
            let command =
                ByteText::from_bytes(&[b"set ", name, suffix.as_bytes(), b"|set number"].concat());
            editor.execute_ex_text(&command);
            let expected = format!("E518: Unknown option: {displayed}{suffix}");
            assert_eq!(editor.message(), Some(expected.as_str()));
            assert_eq!(
                editor.option("number"),
                Some(&rv_engine::OptionValue::Bool(false))
            );
        }
    }
}
