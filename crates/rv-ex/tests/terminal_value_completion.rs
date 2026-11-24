use rv_engine::{Editor, Event, Key};
use std::rc::Rc;

fn editor() -> Editor {
    Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn input(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
    }
}

#[test]
fn terminal_current_values_complete_after_all_operators_and_scopes() {
    for command in ["set", "setlocal", "setglobal"] {
        for operator in ["=", ":", "+=", "^=", "-="] {
            for name in ["t_xy", "<t_xy>", "<Up>"] {
                let mut editor = editor();
                editor.execute_ex(&format!("set {name}=ABC"));
                assert_eq!(editor.message(), None);
                let prefix = format!("{command} {name}{operator}");
                input(&mut editor, &format!(":{prefix}\t"));
                assert_eq!(editor.command_line(), Some(format!("{prefix}ABC").as_str()));
                input(&mut editor, "\r");
                assert_eq!(editor.message(), None);
                let id = if name == "<Up>" { *b"ku" } else { *b"xy" };
                assert_eq!(editor.terminal_code(id), Some(b"ABC".as_slice()));
            }
        }
    }
}

#[test]
fn missing_and_empty_terminal_values_complete_without_inserting_a_tab() {
    for initialize in [false, true] {
        let mut editor = editor();
        if initialize {
            editor.execute_ex("set t_xy=");
        }
        input(&mut editor, ":set t_xy=\t\t");
        assert_eq!(editor.command_line(), Some("set t_xy="));
    }
}

#[test]
fn a_nonempty_terminal_assignment_accepts_literal_tabs() {
    let mut editor = editor();
    editor.execute_ex("set t_xy=ABC");
    input(&mut editor, ":set t_xy=X\t\t");
    assert_eq!(editor.command_line(), Some("set t_xy=X\t\t"));
}

#[test]
fn raw_terminal_candidates_keep_original_bytes_through_execution() {
    for bytes in [b"\xff".as_slice(), b"\xff\xcc\x81Y", b"\xc0\xaf"] {
        let mut editor = editor();
        editor.set_terminal_code(*b"xy", bytes.to_vec());
        input(&mut editor, ":set t_xy=\t");
        let mut expected = b"set t_xy=".to_vec();
        expected.extend_from_slice(bytes);
        assert_eq!(editor.command_line_text().unwrap().to_bytes(), expected);
        input(&mut editor, "\r");
        assert_eq!(editor.message(), None);
        assert_eq!(editor.terminal_code(*b"xy"), Some(bytes));
        assert_eq!(
            editor
                .register(rv_engine::RegisterName::new(':').unwrap())
                .unwrap()
                .text
                .to_bytes(),
            expected
        );
    }
}

#[test]
fn terminal_values_complete_after_two_native_name_bytes() {
    use rv_engine::{ByteText, CommandLineCompletion, ExHandler};

    for id in [[0xff, b'x'], [b'x', 0xff], [0xc3, 0xa9], [0xff, b'>']] {
        for bracketed in [false, true] {
            let mut editor = editor();
            editor.set_terminal_code(id, b"A B\xff".to_vec());
            let name = if bracketed {
                [b"<t_", id.as_slice(), b">"].concat()
            } else {
                [b"t_", id.as_slice()].concat()
            };
            let prefix = b"set nu|setlocal ".as_slice();
            for operator in [b"=".as_slice(), b":", b"+=", b"^=", b"-="] {
                let mut command = ByteText::from_bytes(&[prefix, &name, operator].concat());
                let candidate = rv_ex::Executor.complete_command_line_text(&editor, &command);
                if bracketed && id[1] == b'>' {
                    assert!(matches!(candidate, CommandLineCompletion::Unavailable));
                    continue;
                }
                let CommandLineCompletion::Matches { start, matches } = candidate else {
                    panic!("{id:?} {bracketed}: {candidate:?}");
                };
                assert_eq!(start, command.len());
                assert_eq!(matches, [ByteText::from_bytes(b"A\\ B\xff")]);
                command.push_text(&matches[0]);
                assert_eq!(
                    command.to_bytes(),
                    [prefix, &name, operator, b"A\\ B\xff"].concat()
                );
            }
        }
    }
}

#[test]
fn set_ex_quoting_precedes_option_quoting_and_preserves_terminal_bytes() {
    use std::os::unix::ffi::OsStrExt;
    let cases: &[(&str, &[u8], &[u8], bool)] = include!("fixtures/terminal_set_escaping.rs");
    for &(name, command, expected, failed) in cases {
        let mut editor = editor();
        editor.execute_ex_text(&rv_engine::ByteText::from_bytes(command));
        let value = if name == "t_xy" {
            editor.terminal_code(*b"xy").unwrap().to_vec()
        } else {
            let rv_engine::OptionValue::Str(value) = editor.option(name).unwrap() else {
                panic!("string option")
            };
            value.as_bytes().to_vec()
        };
        assert_eq!(value, expected, "{command:?}");
        assert_eq!(editor.message().is_some(), failed, "{command:?}");
        assert_eq!(editor.buffer().text(), "alpha\nnext\nlast");
        assert_eq!(editor.cursor(), (0, 0));
    }
    assert_eq!(cases.len(), 70);
}

#[test]
fn environment_continuations_reparse_original_ex_quoting_once() {
    for command in ["set", "setlocal", "setglobal"] {
        let mut editor = editor();
        let mut bytes = format!("{command} t_xy=A\\\\\\|B sh=$SHELL t_xy=C\\\\\\|").into_bytes();
        bytes.extend_from_slice(b"\xff | set report=7");
        let effects = editor.execute_ex_text(&rv_engine::ByteText::from_bytes(&bytes));
        let [rv_engine::Effect::ExpandOption { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        assert_eq!(editor.terminal_code(*b"xy"), Some(b"A\\\\|B".as_slice()));
        assert!(
            editor
                .handle(Event::OptionExpanded {
                    request: *request,
                    result: Ok("/bin/sh".into()),
                })
                .is_empty()
        );
        assert_eq!(editor.message(), None);
        assert_eq!(editor.terminal_code(*b"xy"), Some(b"C\\\\|\xff".as_slice()));
        assert_eq!(
            editor.option("report"),
            Some(&rv_engine::OptionValue::Int(7))
        );
    }
}
