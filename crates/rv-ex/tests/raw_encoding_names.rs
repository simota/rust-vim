use rv_engine::{ByteText, Editor, Effect};
use std::rc::Rc;
#[test]
fn raw_encoding_names_reach_owned_file_requests() {
    for name in [b"\xff".as_slice(), b"utf8\xff", b"8bit-\xff", b"2byte-\xff"] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        let mut command = b"edit ++enc=".to_vec();
        command.extend_from_slice(name);
        command.extend_from_slice(b" target");
        let effects = editor.execute_ex_text(&ByteText::from_bytes(&command));
        let [Effect::LoadFileConfigured { path, options, .. }] = effects.as_slice() else {
            panic!("{name:?}: {effects:?} {:?}", editor.message());
        };
        assert_eq!(path.to_str(), Some("target"));
        assert_eq!(
            options.encoding.as_ref().unwrap().name(),
            ByteText::from_bytes(name).as_str()
        );
        assert_eq!(options.encoding.as_ref().unwrap().name_bytes(), name);
        assert!(editor.command_is_pending());
    }
}
