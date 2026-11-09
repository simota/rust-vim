use rv_engine::{Editor, Effect, Encoding};
use std::rc::Rc;

#[test]
fn japanese_codec_requests_keep_distinct_canonical_names() {
    for (name, expected) in [
        ("sjis", "sjis"),
        ("shift_jis", "sjis"),
        ("pck", "sjis"),
        ("ms932", "ms932"),
        ("windows-31j", "windows-31j"),
        ("8bit-ms932", "8bit-ms932"),
        ("2byte-ms932", "2byte-ms932"),
        ("8bit-windows-31j", "8bit-windows-31j"),
        ("2byte-windows-31j", "2byte-windows-31j"),
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = editor.execute_ex(&format!("read ++enc={name} source"));
        let [Effect::LoadFileConfigured { options, .. }] = effects.as_slice() else {
            panic!("{name}: {effects:?}");
        };
        assert_eq!(
            options.encoding.as_ref().map(Encoding::name),
            Some(expected),
            "{name}"
        );
    }
}
