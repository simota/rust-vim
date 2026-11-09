use rust_vim::fileio::{load_file, load_file_configured_state};
use rv_engine::{Editor, Effect, Event, FileCommand, FileIoOptions};

#[test]
fn read_owns_existing_bom_context_but_edit_and_read_edit_reset_detection() {
    let directory = tempfile::tempdir().unwrap();
    let current = directory.path().join("current");
    let source = directory.path().join("source");
    std::fs::write(&source, b"\xef\xbb\xbfbody\n").unwrap();
    for bom in [false, true] {
        std::fs::write(
            &current,
            if bom {
                b"\xef\xbb\xbfbase\n".as_slice()
            } else {
                b"base\n"
            },
        )
        .unwrap();
        for edit in [false, true] {
            for read_edit in [false, true] {
                let mut editor = Editor::default();
                let effects = editor.open_file(current.clone());
                let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
                    panic!("{effects:?}")
                };
                editor.handle(Event::FileLoaded {
                    request: *request,
                    result: load_file(&current),
                });
                let command = if edit {
                    FileCommand::Edit {
                        path: Some(source.clone()),
                        force: true,
                    }
                } else {
                    FileCommand::Read {
                        path: Some(source.clone()),
                        after: 1,
                    }
                };
                let effects = editor
                    .execute_file_command_configured(
                        command,
                        FileIoOptions {
                            read_edit,
                            ..Default::default()
                        },
                    )
                    .unwrap();
                let options = match effects.as_slice() {
                    [Effect::LoadFileConfigured { options, .. }] => options.clone(),
                    [Effect::LoadFile { .. }] => FileIoOptions::default(),
                    _ => panic!("{effects:?}"),
                };
                let (loaded, empty) = load_file_configured_state(&source, options).unwrap();
                let keep = bom && !edit && !read_edit;
                assert_eq!(
                    loaded.text.as_str(),
                    if keep { "\u{feff}body" } else { "body" },
                    "{bom} {edit} {read_edit}"
                );
                assert!(!empty);
                assert_eq!(loaded.options.bom, !keep);
            }
        }
    }
}
