use rv_engine::Editor;
use std::rc::Rc;
#[test]
fn ordinary_file_ranges_finish_lookup_before_bounds() {
    for command in [
        "99;/missing/read missing",
        "99;/missing/write missing",
        "99;/missing/wq missing",
        "99;/missing/!printf x",
    ] {
        let mut editor = Editor::with_text("alpha\n beta\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        assert!(editor.execute_ex(command).is_empty(), "{command}");
        assert_eq!(
            editor.message(),
            Some("search hit BOTTOM, continuing at TOP\nE486: Pattern not found: missing"),
            "{command}"
        );
        assert_eq!(editor.cursor(), (2, 0));
    }
}

#[test]
fn asynchronous_read_reuses_evaluated_addresses() {
    use rv_engine::{Effect, Event};
    let mut editor = Editor::with_text("alpha\nbeta\ngamma\nbeta".into())
        .with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.execute_ex("/beta/;/beta/read $TARGET");
    let [Effect::ExpandFilename { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(editor.cursor(), (1, 0));
    let effects = editor.handle(Event::FilenameResolved {
        request: *request,
        result: Ok("target".into()),
    });
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            recovery: None,
            text: "inserted".into(),
            options: Default::default(),
            roundtrip_warning: false,
            meta: Some(rv_core::FileMeta {
                modified: None,
                len: 8,
            }),
        }),
    });
    assert_eq!(editor.buffer().text(), "alpha\nbeta\ngamma\nbeta\ninserted");
}

#[test]
fn asynchronous_filter_modifier_reuses_evaluated_addresses() {
    use rv_engine::{Effect, Event};
    let mut editor = Editor::with_text(String::new()).with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.open_file("source".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            recovery: None,
            text: "alpha\nbeta\ngamma".into(),
            options: Default::default(),
            roundtrip_warning: false,
            meta: Some(rv_core::FileMeta {
                modified: None,
                len: 16,
            }),
        }),
    });
    let effects = editor.execute_ex("/./;/./!printf X; : %:~");
    let [Effect::ModifyFilename { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let effects = editor.handle(Event::FilenameResolved {
        request: *request,
        result: Ok("sOurce".into()),
    });
    let [Effect::PrepareFilter { filter, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let Effect::RunFilter { lines, .. } = filter.as_ref() else {
        panic!("{filter:?}")
    };
    assert_eq!(lines, &(1..3));
    assert_eq!(editor.cursor(), (1, 0));
}
