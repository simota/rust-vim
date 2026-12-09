use rv_core::{FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key};
use rv_ex::Executor;
use std::{path::Path, rc::Rc};

fn load(editor: &mut Editor, effects: &[Effect]) {
    let [Effect::LoadFile { request, .. }] = effects else {
        panic!("{effects:?}")
    };
    assert!(
        editor
            .handle(Event::FileLoaded {
                request: *request,
                result: Ok(Loaded {
                    text: "abc".into(),
                    options: FileOptions::default(),
                    readonly: false,
                    meta: None,
                    recovery: None,
                    roundtrip_warning: false,
                }),
            })
            .iter()
            .all(|effect| matches!(effect, Effect::ResetJournal { .. }))
    );
}

fn type_key(editor: &mut Editor, key: Key) -> Vec<Effect> {
    editor.handle(Event::Key(key))
}

#[test]
fn editing_emits_ordered_effects_with_the_original_replay_baseline() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    editor.set_working_directory("/workspace".into());
    editor.enable_journaling();
    let opened = editor.open_file("one".into());
    load(&mut editor, &opened);
    type_key(&mut editor, Key::Char('i'));
    let effect = type_key(&mut editor, Key::Char('Z'));
    let [
        Effect::AppendJournal {
            buffer,
            path: Some(path),
            notices,
        },
    ] = effect.as_slice()
    else {
        panic!("{effect:?}")
    };
    assert_eq!(path, Path::new("/workspace/one"));
    assert_eq!(*buffer, editor.ex_filename_buffer('%').unwrap());
    assert_eq!(notices.to_vec()[0].baseline.as_ref().unwrap().text(), "abc");
    assert_eq!(notices.to_vec()[0].notice.edits[0].text.as_str(), "Z");
    type_key(&mut editor, Key::Escape);
    let effect = type_key(&mut editor, Key::Char('u'));
    let [Effect::AppendJournal { notices, .. }] = effect.as_slice() else {
        panic!("{effect:?}")
    };
    assert_eq!(notices.to_vec()[0].notice.edits[0].range, 0..1);
}

#[test]
fn an_acknowledged_full_save_resets_the_journal_before_post_save_edits() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    editor.enable_journaling();
    let opened = editor.open_file("one".into());
    load(&mut editor, &opened);
    type_key(&mut editor, Key::Char('i'));
    type_key(&mut editor, Key::Char('X'));
    type_key(&mut editor, Key::Escape);
    let effects = editor.execute_ex("write");
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    let effect = editor.handle(Event::FileSaved {
        request: *request,
        result: Ok(rv_core::SavedMeta {
            version: snapshot.version(),
            meta: rv_core::FileMeta {
                modified: None,
                len: 4,
            },
            report: None,
            new_file: false,
        }),
    });
    assert!(matches!(effect.as_slice(), [Effect::ResetJournal { .. }]));
    type_key(&mut editor, Key::Char('i'));
    let effect = type_key(&mut editor, Key::Char('Y'));
    let [Effect::AppendJournal { notices, .. }] = effect.as_slice() else {
        panic!("{effect:?}")
    };
    assert_eq!(
        notices.to_vec()[0].baseline.as_ref().unwrap().text(),
        "Xabc"
    );
}
