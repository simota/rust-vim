use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{
    Editor, Effect, Event, ExHandler, Key, KeySource, Mode, QueuedKey, Register, RegisterKind,
    RegisterName,
};
use std::rc::Rc;
const CLEAN: &str = "Type  :qa  and press <Enter> to exit Vim";
const DIRTY: &str = "Type  :qa!  and press <Enter> to abandon all changes and exit Vim";
struct Set;
impl ExHandler for Set {
    fn execute(&self, _: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        assert_eq!(command, "set noro");
        Ok(Vec::new())
    }
}
fn keys(editor: &mut Editor, text: &str) {
    for ch in text.chars() {
        editor.handle(Event::Key(match ch {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            ch => Key::Char(ch),
        }));
    }
}
#[test]
fn physical_ctrl_c_reports_only_an_idle_normal_command_and_keeps_cancelled_prefix_echo() {
    for modified in [false, true] {
        for prefix in [
            "", "2", "d", "d2", "\"a", "\"", "g", "r", "m", "q", "@", "v", "i", ":foo", "/foo",
        ] {
            let mut editor =
                Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(Rc::new(Set));
            keys(&mut editor, ":set noro\r");
            if modified {
                keys(&mut editor, "x");
            }
            keys(&mut editor, prefix);
            let before = editor.buffer().text();
            let version = editor.buffer().version();
            editor.handle(Event::Key(Key::Char('\x03')));
            assert_eq!(
                editor.message(),
                if prefix.is_empty() {
                    Some(if modified { DIRTY } else { CLEAN })
                } else {
                    None
                },
                "{modified}/{prefix:?}"
            );
            assert_eq!(editor.mode(), Mode::Normal);
            assert!(editor.command_line().is_none());
            assert_eq!(editor.queued_keys().count(), 0);
            assert_eq!(editor.buffer().text(), before);
            assert_eq!(editor.buffer().version(), version);
            if !prefix.is_empty() && !["v", "i", ":foo", "/foo"].contains(&prefix) {
                let echo = editor
                    .completed_command_line_echo()
                    .expect("cancelled prefix keeps displayed Ex input");
                assert_eq!(
                    echo.cells
                        .iter()
                        .map(|cell| cell.text.as_str())
                        .collect::<String>(),
                    ":set noro"
                );
            }
        }
    }
}
#[test]
fn generated_ctrl_c_reports_without_cancelling_its_input_tail() {
    for modified in [false, true] {
        for source in [KeySource::Mapped, KeySource::Macro, KeySource::Script] {
            let mut editor = Editor::with_text("abc\ndef".into());
            if modified {
                keys(&mut editor, "x");
            }
            editor.handle(Event::Input(vec![QueuedKey {
                key: Key::Char('\x03'),
                source,
                remap: false,
            }]));
            assert_eq!(editor.message(), Some(if modified { DIRTY } else { CLEAN }));
            assert!(editor.message_keeps_text_cursor());
            editor.handle(Event::Input(vec![
                QueuedKey {
                    key: Key::Char('\x03'),
                    source,
                    remap: false,
                },
                QueuedKey {
                    key: Key::Char('x'),
                    source,
                    remap: false,
                },
            ]));
            assert_eq!(
                editor.buffer().text(),
                if modified { "c\ndef" } else { "bc\ndef" }
            );
            assert_eq!(editor.queued_keys().count(), 0);
        }
        let mut editor = Editor::with_text("abc\ndef".into());
        if modified {
            keys(&mut editor, "x");
        }
        editor.set_register(
            RegisterName::new('a').unwrap(),
            Register {
                text: "\x03".into(),
                kind: RegisterKind::Charwise,
            },
        );
        keys(&mut editor, "@a");
        assert_eq!(editor.message(), Some(if modified { DIRTY } else { CLEAN }));
        editor.execute_normal("\x03", None, false, "").unwrap();
        editor.handle(Event::ContinueInput);
        assert_eq!(editor.message(), Some(if modified { DIRTY } else { CLEAN }));
    }
}
fn load(editor: &mut Editor, name: &str) {
    let opening = editor.open_file(name.into());
    let [Effect::LoadFile { request, .. }] = opening.as_slice() else {
        panic!("load")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            readonly: false,
            text: "abc\ndef".into(),
            options: FileOptions::default(),
            meta: Some(FileMeta {
                modified: None,
                len: 8,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
}
#[test]
fn the_hint_accounts_for_an_inactive_modified_buffer_and_not_a_pending_load() {
    let mut editor = Editor::default();
    load(&mut editor, "first");
    keys(&mut editor, "x");
    assert!(editor.is_modified());
    load(&mut editor, "second");
    assert!(!editor.is_modified());
    editor.handle(Event::Key(Key::Char('\x03')));
    assert_eq!(editor.message(), Some(DIRTY));
    editor.open_file("third".into());
    editor.handle(Event::Key(Key::Char('\x03')));
    assert!(editor.message().is_none());
}
