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

/// Every command that takes a filename completes it as Vim's `EX_XFILE`
/// commands do, after `++opt` (`EX_ARGOPT`) and `+cmd` (`EX_CMDARG`) where the
/// command accepts them. Observed in Vim 9.1 (`vim -u NONE -N`), where these
/// commands carry the same flags as in pinned 8.2.3995.
#[test]
fn window_and_exit_commands_complete_filenames_like_edit() {
    let editor = Editor::with_text("original\n".into());
    for (command, pattern) in [
        ("split d/al", "d/al"),
        ("vsplit d/al", "d/al"),
        ("tabnew d/al", "d/al"),
        ("new d/al", "d/al"),
        ("vnew d/al", "d/al"),
        ("xit d/al", "d/al"),
        ("xit! d/al", "d/al"),
        ("exit d/al", "d/al"),
        ("update d/al", "d/al"),
        ("wqall ++ff=unix d/al", "d/al"),
        ("update ++ff=unix d/al", "d/al"),
        ("split ++ff=unix d/al", "d/al"),
        ("split +10 d/al", "d/al"),
        ("new +10 d/al", "d/al"),
        ("tabnew ++ff=unix +10 d/al", "d/al"),
    ] {
        assert_eq!(
            rv_ex::Executor.complete_command_line(&editor, command),
            CommandLineCompletion::Files {
                start: command.len() - pattern.len(),
                pattern: pattern.into(),
            },
            "{command:?}"
        );
    }
    // `+cmd` itself completes a command name, as after `:edit +`.
    for command in ["edit +se", "split +se", "tabnew +se"] {
        let CommandLineCompletion::Matches { start, matches } =
            rv_ex::Executor.complete_command_line(&editor, command)
        else {
            panic!("missing command context: {command:?}")
        };
        assert_eq!(start, command.len() - 2, "{command:?}");
        assert_eq!(
            matches.first().map(|m| m.as_str()),
            Some("set"),
            "{command:?}"
        );
    }
}
