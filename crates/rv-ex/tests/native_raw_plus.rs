use rv_engine::{ByteText, Editor, Effect, Event, OptionValue};
use std::rc::Rc;

fn editor() -> Editor {
    Editor::with_text("base".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn request(effects: &[Effect]) -> rv_engine::RequestId {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, path } => {
                assert_eq!(path.to_str(), Some("target"));
                Some(*request)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("expected target load: {effects:?}"))
}
fn drain(editor: &mut Editor, mut effects: Vec<Effect>) {
    for _ in 0..100 {
        if !effects.contains(&Effect::ContinueInput) {
            return;
        }
        effects = editor.handle(Event::ContinueInput);
    }
    panic!("plus command did not finish");
}
#[test]
fn raw_plus_commands_match_native_after_load_and_keep_the_outer_tail() {
    fn hex(value: &str) -> Vec<u8> {
        if value == "-" {
            return Vec::new();
        }
        assert_eq!(value.len() % 2, 0);
        value
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }
    let mut count = 0;
    for row in include_str!("fixtures/native_raw_plus.tsv")
        .lines()
        .filter(|row| !row.starts_with('#'))
    {
        let parts: Vec<_> = row.split('\t').collect();
        assert_eq!(parts.len(), 3);
        let plus = hex(parts[0]);
        let expected = hex(parts[1]);
        let error = hex(parts[2]);
        let mut command = b"edit +".to_vec();
        command.extend_from_slice(&plus);
        command.extend_from_slice(b" target | set report=9");
        let mut editor = editor();
        let effects = editor.execute_ex_text(&ByteText::from_bytes(&command));
        let request = request(&effects);
        assert_eq!(editor.buffer().text(), "base");
        assert_eq!(editor.option("report"), Some(&OptionValue::Int(2)));
        let effects = editor.handle(Event::FileLoaded {
            request,
            result: Ok(rv_core::Loaded {
                readonly: false,
                text: "foo\nnext\nlast".into(),
                options: Default::default(),
                meta: None,
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        drain(&mut editor, effects);
        assert_eq!(
            editor
                .buffer()
                .byte_text(0..editor.buffer().len_bytes())
                .to_bytes(),
            &expected[..expected.len() - 1],
            "{plus:?}"
        );
        assert_eq!(editor.cursor(), (0, 0), "{plus:?}");
        assert_eq!(
            editor.option("report"),
            Some(&OptionValue::Int(9)),
            "{plus:?}"
        );
        assert!(!editor.command_is_pending());
        if !error.is_empty() {
            assert!(
                editor.message_bytes().unwrap().ends_with(&error),
                "{:?}",
                editor.message_bytes()
            );
        }
        count += 1;
    }
    assert_eq!(count, 6);
}
#[test]
fn failed_load_discards_raw_plus_and_the_outer_tail() {
    let mut editor = editor();
    let effects = editor.execute_ex_text(&ByteText::from_bytes(
        b"edit +%s/a/\xff/ target | set report=9",
    ));
    let request = request(&effects);
    let effects = editor.handle(Event::FileLoaded {
        request,
        result: Err(rv_core::IoError("load failed".into())),
    });
    drain(&mut editor, effects);
    assert_eq!(editor.buffer().text(), "base");
    assert_eq!(editor.option("report"), Some(&OptionValue::Int(2)));
    assert!(!editor.command_is_pending());
    assert!(editor.message().unwrap().contains("load failed"));
}
