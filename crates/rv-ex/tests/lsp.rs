use rv_core::{LspMessage, LspRequest};
use rv_engine::{Editor, Effect, Event, Key};
use std::path::Path;

#[test]
fn hover_is_bound_to_the_request_and_current_document_version() {
    let mut editor = Editor::with_text("name".into());
    editor = editor.with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    let opened = editor.open_file("/tmp/test source.rs".into());
    let [Effect::LoadFile { request, .. }] = opened.as_slice() else {
        panic!("{opened:?}");
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: "name".into(),
            options: Default::default(),
            readonly: false,
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    editor.enable_lsp();
    let effects = editor.execute_ex("lsphover");
    let (request, uri, version) = effects
        .iter()
        .find_map(|effect| {
            let Effect::Lsp(LspRequest::Hover {
                request, document, ..
            }) = effect
            else {
                return None;
            };
            Some((*request, document.uri.clone(), document.snapshot.version()))
        })
        .expect("hover effect");
    assert_eq!(uri, "file:///tmp/test%20source.rs");

    editor.handle(Event::Key(Key::Char('x')));
    editor.handle(Event::Lsp(LspMessage::Hover {
        request,
        uri,
        version,
        text: Some("stale response".into()),
        range: None,
    }));
    assert_ne!(editor.presentation_message(), Some("stale response"));
    assert_eq!(editor.buffer().text(), "ame");
}

#[test]
fn filenames_are_encoded_as_file_uris_without_dropping_native_bytes() {
    use std::os::unix::ffi::OsStrExt;
    let path = Path::new(std::ffi::OsStr::from_bytes(b"/work/a #\xff.rs"));
    assert_eq!(
        rv_core::file_uri(path).as_deref(),
        Some("file:///work/a%20%23%FF.rs")
    );
    assert!(rv_core::file_uri(Path::new("relative")).is_none());
}
