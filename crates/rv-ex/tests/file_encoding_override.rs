#[path = "../../rv-engine/tests/support/filter_protocol.rs"]
mod filter_protocol;
use rv_engine::{Editor, Effect, Encoding};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::with_text("A\nB".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
#[test]
fn file_encoding_aliases_are_owned_by_file_and_shell_requests() {
    for (name, encoding) in [
        ("UTF8", Encoding::Utf8),
        ("CP932", Encoding::Cp932),
        ("eucjp", Encoding::EucJp),
        ("iso-8859-1", Encoding::Latin1),
    ] {
        for verb in ["read", "edit"] {
            let mut e = editor();
            let effects = e.execute_ex(&format!("{verb} ++encoding={name} source"));
            assert!(
                matches!(&effects[..],[Effect::LoadFileConfigured{options,..}] if options.encoding==Some(encoding.clone())),
                "{effects:?}"
            );
        }
        let mut e = editor();
        let effects = e.execute_ex(&format!("write ++enc={name} output"));
        assert!(
            matches!(&effects[..],[Effect::SaveFile{options,..}] if options.format.encoding==encoding),
            "{effects:?}"
        );
        let mut e = editor();
        let effects = e.execute_ex(&format!("read ++enc={name} !cat"));
        let effects = filter_protocol::complete(&mut e, effects);
        assert!(
            matches!(&effects[..],[Effect::RunFilter{shell_io,..}] if shell_io.file_options.encoding==Some(encoding.clone())),
            "{effects:?}"
        );
    }
}
#[test]
fn a_conversion_warning_blocks_source_overwrite_but_allows_a_new_copy() {
    use rv_engine::Event;
    for destination in ["source", "copy"] {
        let mut e = editor();
        let effects = e.open_file("source".into());
        let [Effect::LoadFile { request, .. }] = &effects[..] else {
            panic!("{effects:?}")
        };
        e.handle(Event::FileLoaded {
            request: *request,
            result: Ok(rv_core::Loaded {
                readonly: false,
                recovery: None,
                text: "A?B".into(),
                options: Default::default(),
                roundtrip_warning: true,
                meta: Some(rv_core::FileMeta {
                    modified: None,
                    len: 4,
                }),
            }),
        });
        let effects = e.execute_ex(&format!("write {destination}"));
        if destination == "source" {
            assert!(effects.is_empty());
            assert!(e.message().is_some());
        } else {
            assert!(
                matches!(&effects[..],[Effect::SaveFile{options,..}] if !options.roundtrip_warning && !options.force),
                "{effects:?}"
            );
        }
    }
}
