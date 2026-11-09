#[path = "../../rv-engine/tests/support/filter_protocol.rs"]
mod filter_protocol;
use rv_engine::{BadCharBehavior, Editor, Effect};
use std::rc::Rc;

fn editor() -> Editor {
    Editor::with_text("base".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}

#[test]
fn bad_policy_is_owned_by_each_read_request_and_ignored_by_write() {
    for (value, policy) in [
        ("keep", BadCharBehavior::Keep),
        ("KeEp", BadCharBehavior::Keep),
        ("DROP", BadCharBehavior::Drop),
        ("X", BadCharBehavior::Replace(b'X')),
        ("?", BadCharBehavior::Replace(b'?')),
        ("=", BadCharBehavior::Replace(b'=')),
        ("\"", BadCharBehavior::Replace(b'"')),
        ("|", BadCharBehavior::Replace(b'|')),
    ] {
        for verb in ["read", "edit"] {
            let effects = editor().execute_ex(&format!("{verb} ++bad={value} source"));
            assert!(
                matches!(&effects[..], [Effect::LoadFileConfigured {options, ..}] if options.bad_char == Some(policy)),
                "{effects:?}"
            );
        }
        let mut filter_editor = editor();
        let effects = filter_editor.execute_ex(&format!("read ++bad={value} !cat"));
        let effects = filter_protocol::complete(&mut filter_editor, effects);
        assert!(
            matches!(&effects[..], [Effect::RunFilter {shell_io, ..}] if shell_io.file_options.bad_char == Some(policy)),
            "{effects:?}"
        );
        let effects = editor().execute_ex(&format!("write ++bad={value} output"));
        assert!(
            matches!(&effects[..], [Effect::SaveFile {options, ..}] if options.format == Default::default()),
            "{effects:?}"
        );
    }
}

#[test]
fn invalid_bad_policy_stops_before_io_and_a_later_policy_wins() {
    for value in ["", "xx", "é", "あ", "keepx", "\\?", "\\"] {
        for verb in ["read", "edit", "write"] {
            let mut editor = editor();
            assert!(
                editor
                    .execute_ex(&format!("{verb} ++bad={value} source"))
                    .is_empty()
            );
            assert!(editor.message().is_some());
            assert_eq!(editor.buffer().text(), "base");
        }
    }
    let effects = editor().execute_ex("read ++bad=keep ++bad=drop source");
    assert!(
        matches!(&effects[..], [Effect::LoadFileConfigured {options, ..}] if options.bad_char == Some(BadCharBehavior::Drop))
    );
}

#[test]
fn file_options_precede_filename_bar_comment_and_shell_parsing() {
    for value in ["\"", "|"] {
        let line = format!("read ++bad={value} source | write output");
        let commands = rv_ex::parse_line(&line).unwrap();
        assert_eq!(commands.len(), 2);
        assert_eq!(commands[0].arguments, format!("++bad={value} source"));
        assert_eq!(commands[1].arguments, "output");
    }
    for verb in ["read", "write"] {
        let line = format!("{verb} ++bad=\" ++ff=unix !printf 'a|b'");
        let commands = rv_ex::parse_line(&line).unwrap();
        assert_eq!(commands.len(), 1);
        let mut filter_editor = editor();
        let effects = filter_editor.execute_ex(&line);
        let effects = filter_protocol::complete(&mut filter_editor, effects);
        assert!(
            matches!(&effects[..], [Effect::RunFilter {command, ..}] if command == "printf 'a|b'"),
            "{effects:?}"
        );
    }
}
