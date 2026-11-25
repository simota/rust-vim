use rv_engine::ByteText;
#[test]
fn filename_completion_escaping_matches_native_original_bytes() {
    let cases: &[(&[u8], &[u8])] = include!("fixtures/filename_completion_escape.rs");
    assert_eq!(cases.len(), 34);
    for &(input, expected) in cases {
        assert_eq!(
            rv_ex::escape_completion_filename(&ByteText::from_bytes(input)).to_bytes(),
            expected,
            "{input:?}"
        );
    }
}

use rv_engine::{CommandLineCompletion, Editor, ExHandler, OptionValue};
#[test]
fn file_completion_context_keeps_command_options_and_prefix_outside_the_pattern() {
    let editor = Editor::with_text("original\n".into());
    for (command, pattern) in [
        ("e al", "al"),
        ("edit ", ""),
        ("w al", "al"),
        ("wq al", "al"),
        ("r al", "al"),
        ("w! al", "al"),
        ("e ++enc=utf-8 al", "al"),
        ("r ++bin al", "al"),
        ("e +print al", "al"),
        ("3,1w >> al", "al"),
        ("e alpha | e al", "al"),
        ("set nu | e al", "al"),
        ("e dir\\ space/al", "dir\\ space/al"),
        ("e earlier al", "al"),
        ("set shell=al", "al"),
        ("set sh+=al", "al"),
        ("setglobal sh^=al", "al"),
    ] {
        let CommandLineCompletion::Files {
            start,
            pattern: actual,
        } = rv_ex::Executor.complete_command_line(&editor, command)
        else {
            panic!("missing file context: {command:?}")
        };
        assert_eq!(start, command.len() - pattern.len(), "{command:?}");
        assert_eq!(actual.to_bytes(), pattern.as_bytes(), "{command:?}");
    }
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
}
#[test]
fn shell_flags_comments_and_command_options_keep_the_native_completion_context() {
    let editor = Editor::with_text("original\n".into());
    for command in [
        "q al",
        "r! al",
        "r !al",
        "w !al",
        "e ++enc=",
        "e +print",
        "e \"al",
        "set report=2",
        "set shell=",
        "bogus | e al",
    ] {
        let actual = rv_ex::Executor.complete_command_line(&editor, command);
        if command == "e ++enc=" {
            assert_eq!(
                actual,
                CommandLineCompletion::Files {
                    start: command.len(),
                    pattern: "".into()
                }
            );
        } else {
            assert!(
                !matches!(actual, CommandLineCompletion::Files { .. }),
                "{command:?}"
            );
        }
    }
}
#[test]
fn shell_completion_keeps_ex_prefixes_outside_the_command_word() {
    let editor = Editor::with_text("original\n".into());
    for (command, pattern, executables) in [
        ("r! !al", "al", true),
        ("r!!al", "al", true),
        ("r! ++ff= ! al", "al", true),
        ("r! !al next", "next", false),
        ("w! ! al", "al", true),
        ("w !>al", ">al", true),
        ("!!al", "al", true),
        ("! !al", "!al", true),
        ("!  al", "al", true),
        ("!++option", "++option", true),
        ("!++option al", "al", false),
    ] {
        assert_eq!(
            rv_ex::Executor.complete_command_line(&editor, command),
            CommandLineCompletion::ShellFiles {
                start: command.len() - pattern.len(),
                pattern: pattern.into(),
                executables,
            },
            "{command:?}"
        );
    }
}
#[test]
fn byte_completion_preserves_raw_filename_patterns_and_literal_utf8_separately() {
    let editor = Editor::with_text("original\n".into());
    for (command, pattern) in [
        (&b"e bad\xff"[..], &b"bad\xff"[..]),
        (&b"set shell=bad\xff"[..], &b"bad\xff"[..]),
        (&b"e bad\xc3\xbf"[..], &b"bad\xc3\xbf"[..]),
        (&b"e bad\xff | e good"[..], &b"good"[..]),
    ] {
        let text = ByteText::from_bytes(command);
        let CommandLineCompletion::Files {
            start,
            pattern: actual,
        } = rv_ex::Executor.complete_command_line_text(&editor, &text)
        else {
            panic!("missing raw file context: {command:?}")
        };
        assert_eq!(actual.to_bytes(), pattern);
        assert_eq!(text.slice(start..text.len()).to_bytes(), pattern);
    }
}
