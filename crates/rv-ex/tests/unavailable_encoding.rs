use rv_engine::{Editor, Effect};
use std::rc::Rc;

#[test]
fn arbitrary_encoding_names_reach_the_io_boundary_without_being_lost() {
    for (name, canonical) in [
        ("not-a-codec", "not-a-codec"),
        ("CP_932", "cp-932"),
        ("8BIT_2BYTE_MS932", "8bit-2byte-ms932"),
        (
            "company-unknown-encoding-1234567890",
            "company-unknown-encoding-1234567890",
        ),
        ("koi8-r", "koi8-r"),
        ("default", "utf-8"),
        ("DEFAULT", "utf-8"),
        ("8bit-default", "8bit-default"),
        ("utf-16le", "utf-16le"),
        ("UTF16", "utf-16"),
        ("8bit-koi8-r", "koi8-r"),
        ("latin-2", "iso-8859-2"),
        ("2byte-iso88592", "iso-8859-2"),
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = editor.execute_ex(&format!("read ++enc={name} source"));
        let [Effect::LoadFileConfigured { options, .. }] = effects.as_slice() else {
            panic!("{name}: {effects:?}");
        };
        assert_eq!(options.encoding.as_ref().unwrap().name(), canonical);
    }
}
