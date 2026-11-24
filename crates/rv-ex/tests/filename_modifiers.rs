use std::rc::Rc;

use rv_core::{FileMeta, SavedMeta};
use rv_engine::{Editor, Effect, Event};

fn expand(name: &str, argument: &str) -> Result<String, String> {
    let mut editor = Editor::with_text("text".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.execute_ex(&format!("w {name}"));
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileSaved {
        request: *request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            version: snapshot.version(),
            meta: FileMeta {
                modified: None,
                len: 5,
            },
        }),
    });
    let effects = editor.execute_ex(&format!("w {argument}"));
    let [Effect::SaveFile { path, .. }] = effects.as_slice() else {
        assert!(effects.is_empty(), "{effects:?}");
        return Err(editor.message().unwrap().into());
    };
    Ok(path.to_str().unwrap().into())
}

#[test]
fn lexical_filename_modifiers_match_native_corpus() {
    for row in include_str!("fixtures/filename-modifiers.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, modifiers, expected] = fields.as_slice() else {
            panic!("{row}")
        };
        let actual = expand(name, &format!("%{modifiers}.copy"));
        if expected.is_empty() {
            assert!(actual.is_err(), "{row}: {actual:?}");
        } else {
            assert_eq!(actual.unwrap(), format!("{expected}.copy"), "{row}");
        }
    }
}

#[test]
fn escaped_percent_keeps_literal_modifiers() {
    assert_eq!(expand("dir/name.tar.gz", r"\%:t.copy").unwrap(), "%:t.copy");
}

#[test]
fn unknown_modifier_text_remains_part_of_a_filename() {
    for (argument, expected) in [
        ("%:unknown", "name.tar.gz:unknown"),
        ("%:", "name.tar.gz:"),
        ("%:zz:h", "name.tar.gz:zz:h"),
        ("%:zz%:t", "name.tar.gz:zzname.tar.gz"),
    ] {
        assert_eq!(expand("name.tar.gz", argument).unwrap(), expected);
    }
}
