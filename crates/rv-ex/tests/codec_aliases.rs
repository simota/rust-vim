use rv_engine::{Editor, Effect, Encoding};
use std::rc::Rc;
#[test]
fn canonical_aliases_use_the_existing_four_codecs() {
    for (name, encoding) in [
        ("utf_8", Encoding::Utf8),
        ("UTF_8", Encoding::Utf8),
        ("ansi", Encoding::Latin1),
        ("8bit-latin1", Encoding::Latin1),
        ("932", Encoding::Cp932),
        ("euc_jp", Encoding::EucJp),
        ("ujis", Encoding::EucJp),
        ("japan", Encoding::EucJp),
        ("unix-jis", Encoding::EucJp),
    ] {
        let mut e = Editor::with_text("base".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = e.execute_ex(&format!("read ++enc={name} source"));
        assert!(
            matches!(&effects[..], [Effect::LoadFileConfigured {options,..}] if options.encoding==Some(encoding)),
            "{name}: {effects:?}"
        );
    }
}
