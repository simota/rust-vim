use rv_core::{FileMeta, FileOptions, Loaded, SavedMeta};
use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use std::rc::Rc;

const REPORT: &str = "\"other\" [New] 3L, 17B written";
const PREFIX: &str =
    "Backwards range given, OK to swap (y/n)?y\n\r\"other\" \n\"other\" [New] 3L, 17B written";

fn complete_write(tail: &str) -> (Editor, Vec<Effect>) {
    complete_write_to("other", tail)
}

fn complete_write_to(path: &str, tail: &str) -> (Editor, Vec<Effect>) {
    let mut editor =
        Editor::with_text("alpha\n beta\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    for ch in format!(":3,1write {path} | {tail}").chars() {
        editor.handle(Event::Key(Key::Char(ch)));
    }
    editor.handle(Event::Key(Key::Enter));
    let effects = editor.handle(Event::Key(Key::Char('y')));
    let (request, version) = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::SaveFile {
                request, snapshot, ..
            } => Some((*request, snapshot.version())),
            _ => None,
        })
        .expect("save");
    let effects = editor.handle(Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            report: None,
            new_file: true,
            meta: FileMeta {
                modified: None,
                len: 17,
            },
            version,
        }),
    });
    (editor, effects)
}

#[test]
fn later_output_prevents_redisplaying_the_write_report() {
    for (tail, output) in [
        ("set nu?", "nonumber"),
        ("1print", "alpha"),
        ("1,2print", "alpha\n beta"),
    ] {
        let (editor, _) = complete_write(tail);
        assert_eq!(
            editor.range_confirmation_bytes(),
            Some(format!("{PREFIX}\n{output}").as_bytes()),
            "{tail}"
        );
        let mut lines = vec![REPORT.to_owned()];
        lines.extend(output.lines().map(str::to_owned));
        assert_eq!(
            editor
                .history_output()
                .expect("combined output needs Enter")
                .raw_lines(),
            lines
        );
        assert_eq!(editor.buffer().text(), "alpha\n beta\nlast");
    }
}

#[test]
fn a_quiet_tail_preserves_the_kept_write_report() {
    let (editor, _) = complete_write("set nu");
    assert_eq!(
        editor.range_confirmation_bytes(),
        Some(format!("{PREFIX}\n{REPORT}").as_bytes())
    );
    assert_eq!(editor.message(), Some(REPORT));
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
    assert!(!editor.command_needs_response());
}

#[test]
fn another_io_defers_redisplay_and_replaces_the_kept_report_owner() {
    let (mut editor, effects) = complete_write("read payload");
    assert_eq!(editor.range_confirmation_bytes(), Some(PREFIX.as_bytes()));
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .expect("read");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            text: "added".into(),
            readonly: false,
            options: FileOptions::default(),
            meta: Some(FileMeta {
                modified: None,
                len: 6,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    let expected = format!("{PREFIX}\n\r\"payload\" \r\n\"payload\" 1L, 6B");
    assert_eq!(editor.range_confirmation_bytes(), Some(expected.as_bytes()));
    assert_eq!(editor.buffer().text(), "alpha\nadded\n beta\nlast");
    assert!(editor.history_output().is_none());
}

#[test]
fn a_resumed_unknown_command_omits_separator_white_space_and_colons() {
    for prefix in ["", "  ", "\t", ":", ": \t"] {
        let (editor, _) = complete_write(&format!("{prefix}bogus"));
        let error = "E492: Not an editor command: bogus";
        assert_eq!(
            editor.range_confirmation_bytes(),
            Some(format!("{PREFIX}\n{error}").as_bytes()),
            "{prefix:?}"
        );
        assert_eq!(
            editor
                .history_output()
                .expect("report and error need Enter")
                .raw_lines(),
            &[REPORT, error]
        );
    }
}

#[test]
fn an_api_tail_with_literal_tabs_is_dispatched_without_losing_its_command() {
    for prefix in ["\t", ":\t", " \t : "] {
        let mut editor = Editor::with_text("alpha\n beta\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = editor.execute_ex(&format!("write other | {prefix}bogus"));
        let (request, version) = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::SaveFile {
                    request, snapshot, ..
                } => Some((*request, snapshot.version())),
                _ => None,
            })
            .expect("write");
        editor.handle(Event::FileSaved {
            request,
            result: Ok(SavedMeta {
                report: None,
                new_file: true,
                meta: FileMeta {
                    modified: None,
                    len: 17,
                },
                version,
            }),
        });
        assert_eq!(editor.message(), Some("E492: Not an editor command: bogus"));
        assert_eq!(editor.buffer().text(), "alpha\n beta\nlast");
    }
}

#[test]
fn long_write_reports_are_truncated_before_kept_message_and_ack_decisions() {
    let path = "/tmp/rust-vim-write-tail-0ae8a91/final/fixture81/written";
    let report = "<tmp/rust-vim-write-tail-0ae8a91/final/fixture81/written\" [New] 3L, 17B written";
    let (editor, _) = complete_write_to(path, "set nu");
    assert_eq!(editor.message(), Some(report));
    assert!(!editor.command_needs_response());
    assert_eq!(
        editor.range_confirmation_bytes(),
        Some(
            format!("Backwards range given, OK to swap (y/n)?y\n\r\"{path}\" \n{report}\n{report}")
                .as_bytes()
        )
    );
}

#[test]
fn a_wrapped_write_then_read_retains_message_room_and_the_wrapped_column() {
    let path = "/tmp/rust-vim-write-tail-0ae8a91/final/fixture81/written";
    let payload = "/tmp/rust-vim-write-tail-0ae8a91/final/fixture81/payload";
    let report = format!("\"{path}\" [New] 3L, 17B written");
    let (mut editor, effects) = complete_write_to(path, &format!("read {payload}"));
    let prefix = format!("Backwards range given, OK to swap (y/n)?y\n\r\"{path}\" \n{report}");
    assert_eq!(editor.range_confirmation_bytes(), Some(prefix.as_bytes()));
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .expect("read");
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            text: "added".into(),
            readonly: false,
            options: FileOptions::default(),
            meta: Some(FileMeta {
                modified: None,
                len: 6,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert_eq!(
        editor.range_confirmation_bytes(),
        Some(format!("{prefix}\n\"{payload}\" \r\n\"{payload}\" 1L, 6B").as_bytes())
    );
}
