use rv_engine::{BadCharBehavior, ByteText, Editor, Effect};
use std::rc::Rc;

#[test]
fn bad_option_uses_original_bytes_instead_of_the_proxy_string() {
    let cases: &[(u8, bool)] = include!("fixtures/native_raw_bad_options.rs");
    assert_eq!(cases.len(), 128);
    for &(byte, accepted) in cases {
        for verb in ["read", "edit!"] {
            let mut editor =
                Editor::with_text("base".into()).with_ex_handler(Rc::new(rv_ex::Executor));
            let mut command = format!("{verb} ++bad=").into_bytes();
            command.push(byte);
            command.extend_from_slice(b" source");
            let effects = editor.execute_ex_text(&ByteText::from_bytes(&command));
            if accepted {
                assert!(
                    matches!(&effects[..], [Effect::LoadFileConfigured { options, .. }]
                    if options.bad_char == Some(BadCharBehavior::Replace(byte))),
                    "{verb} byte={byte:02x}: {effects:?} message={:?}",
                    editor.message()
                );
            } else {
                assert!(effects.is_empty(), "{verb} byte={byte:02x}: {effects:?}");
                assert_eq!(
                    editor.message(),
                    Some("E474: Invalid argument"),
                    "{verb} byte={byte:02x}"
                );
            }
            assert_eq!(editor.buffer().text(), "base");
        }
    }
}
