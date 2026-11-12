use rv_core::{FileMeta, FileOptions, Loaded, SavedMeta};
use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use std::rc::Rc;

#[test]
fn a_saved_copy_keeps_the_modified_source_and_reports_both_quit_errors() {
    for answer in ["y", "Yy"] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = editor.open_file("file".into());
        let Effect::LoadFile { request, .. } = effects[0] else {
            panic!("load")
        };
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(Loaded {
                text: "alpha\n beta\nlast".into(),
                readonly: false,
                options: FileOptions::default(),
                meta: Some(FileMeta {
                    modified: None,
                    len: 17,
                }),
                recovery: None,
                roundtrip_warning: false,
            }),
        });
        for key in [Key::Char('i'), Key::Char('X'), Key::Escape] {
            editor.handle(Event::Key(key));
        }
        for ch in ":3,1wq copy | set nu".chars() {
            editor.handle(Event::Key(Key::Char(ch)));
        }
        editor.handle(Event::Key(Key::Enter));
        let mut effects = Vec::new();
        for ch in answer.chars() {
            effects = editor.handle(Event::Key(Key::Char(ch)));
        }
        let (request, version) = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::SaveFile {
                    request, snapshot, ..
                } => Some((*request, snapshot.version())),
                _ => None,
            })
            .expect("save");
        let effects = editor.handle(Event::FileSaved {
            request,
            result: Ok(SavedMeta {
                report: None,
                new_file: true,
                meta: FileMeta {
                    modified: None,
                    len: 18,
                },
                version,
            }),
        });
        assert!(!effects.contains(&Effect::Quit));
        assert!(editor.is_modified());
        assert_eq!(editor.buffer().text(), "Xalpha\n beta\nlast");
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
        let mut expected = Vec::new();
        if answer == "Yy" {
            expected.push("Backwards range given, OK to swap (y/n)?Y");
        }
        expected.extend([
            "Backwards range given, OK to swap (y/n)?y",
            "\"copy\" [New] 3L, 18B written",
            "E37: No write since last change",
            "E162: No write since last change for buffer \"file\"",
        ]);
        assert_eq!(
            editor
                .history_output()
                .expect("quit errors require Enter")
                .raw_lines(),
            expected
        );
    }
}
