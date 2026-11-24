use rv_core::{FileMeta, SavedMeta};
use rv_engine::{Editor, Effect, Event, RequestId};
use std::{path::PathBuf, rc::Rc};

fn editor() -> Editor {
    let mut editor = Editor::with_text("text".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.execute_ex("w relative/name.tar.gz");
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    editor.handle(saved(*request, snapshot.version()));
    editor
}
fn saved(request: RequestId, version: u64) -> Event {
    Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            version,
            meta: FileMeta {
                modified: None,
                len: 5,
            },
        }),
    }
}
fn resolve(effects: &[Effect]) -> RequestId {
    let [Effect::ResolveFilename { request, path }] = effects else {
        panic!("{effects:?}")
    };
    assert_eq!(path, &PathBuf::from("relative/name.tar.gz"));
    *request
}
#[test]
fn absolute_expansion_then_lexical_modifiers_waits_for_save_before_quit() {
    let mut e = editor();
    let request = resolve(&e.execute_ex("w %:p:h/output | q!"));
    let effects = e.handle(Event::FilenameResolved {
        request,
        result: Ok("/root/relative/name.tar.gz".into()),
    });
    let [
        Effect::SaveFile {
            request,
            path,
            snapshot,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(path, &PathBuf::from("/root/relative/output"));
    assert_eq!(snapshot.text(), "text");
    assert_eq!(
        e.handle(saved(*request, snapshot.version())),
        vec![Effect::Quit]
    );
}
#[test]
fn multiple_absolute_expansions_preserve_prior_results_as_data() {
    let mut e = editor();
    let first = resolve(&e.execute_ex("w %:p:t-%:p:t.copy"));
    let second = resolve(&e.handle(Event::FilenameResolved {
        request: first,
        result: Ok("/root/a|b".into()),
    }));
    assert_ne!(first, second);
    let effects = e.handle(Event::FilenameResolved {
        request: second,
        result: Ok("/root/c%d".into()),
    });
    let [Effect::SaveFile { path, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(path, &PathBuf::from("a|b-c%d.copy"));
}
#[test]
fn read_and_edit_use_the_resolved_filename() {
    for command in ["r %:p", "e %:p"] {
        let mut e = editor();
        let request = resolve(&e.execute_ex(command));
        let effects = e.handle(Event::FilenameResolved {
            request,
            result: Ok("/root/a|b".into()),
        });
        let [Effect::LoadFile { path, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        assert_eq!(path, &PathBuf::from("/root/a|b"));
    }
}
#[test]
fn failed_resolution_does_not_save_or_execute_the_tail() {
    let mut e = editor();
    let request = resolve(&e.execute_ex("w %:p | q!"));
    assert!(
        e.handle(Event::FilenameResolved {
            request,
            result: Err(rv_core::IoError("cwd unavailable".into()))
        })
        .is_empty()
    );
    assert_eq!(e.message(), Some("cwd unavailable"));
    assert!(
        e.handle(Event::FilenameResolved {
            request,
            result: Ok("late".into())
        })
        .is_empty()
    );
}

#[test]
fn reading_current_file_sets_current_name_as_alternate() {
    let mut e = editor();
    assert!(!e.execute_ex("r %").is_empty());
    assert_eq!(
        e.register(rv_engine::RegisterName::new('#').unwrap())
            .unwrap()
            .text
            .as_str(),
        "relative/name.tar.gz"
    );
}

#[test]
fn resolved_current_name_keeps_metadata_and_clears_dirty_on_save() {
    let mut e = editor();
    for key in [
        rv_engine::Key::Char('i'),
        rv_engine::Key::Char('X'),
        rv_engine::Key::Escape,
    ] {
        e.handle(Event::Key(key));
    }
    let request = resolve(&e.execute_ex("w %:p | q"));
    let effects = e.handle(Event::FilenameResolved {
        request,
        result: Ok("/root/relative/name.tar.gz".into()),
    });
    let [
        Effect::SaveFile {
            request,
            options,
            snapshot,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(options.expected.as_ref().unwrap().len, 5);
    assert_eq!(
        e.handle(saved(*request, snapshot.version())),
        vec![Effect::Quit]
    );
    assert!(!e.is_modified());
    assert_eq!(
        e.register(rv_engine::RegisterName::new('%').unwrap())
            .unwrap()
            .text
            .as_str(),
        "relative/name.tar.gz"
    );
}

#[test]
fn relative_modifier_chain_is_sent_to_worker_before_lexical_suffix() {
    for modifiers in [":.", ":~:.", ":p:.:~:."] {
        let mut e = editor();
        let effects = e.execute_ex(&format!("w %{modifiers}:t.copy"));
        let [
            Effect::ModifyFilename {
                request,
                path,
                modifiers: actual,
                ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}")
        };
        assert_eq!(actual, modifiers);
        assert_eq!(path, &PathBuf::from("relative/name.tar.gz"));
        let effects = e.handle(Event::FilenameResolved {
            request: *request,
            result: Ok(rv_engine::ResolvedFilename {
                value: "relative/name.tar.gz".into(),
                absolute: "/root/relative/name.tar.gz".into(),
            }),
        });
        let [Effect::SaveFile { path, .. }] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        assert_eq!(path, &PathBuf::from("name.tar.gz.copy"));
    }
}

#[test]
fn absolute_modifier_on_a_generated_tilde_name_uses_the_modifier_worker() {
    let mut e = editor();
    let effects = e.execute_ex("w %:t:s@name.tar.gz@~0/result@:p");
    let [
        Effect::ModifyFilename {
            request,
            path,
            modifiers,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(path, &PathBuf::from("~0/result"));
    assert_eq!(modifiers, ":p");
    let effects = e.handle(Event::FilenameResolved {
        request: *request,
        result: Ok(rv_engine::ResolvedFilename {
            value: "/work/result".into(),
            absolute: "/work/~0/result".into(),
        }),
    });
    let [Effect::SaveFile { path, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(path, &PathBuf::from("/work/result"));
}

#[test]
fn remaining_home_form_is_expanded_before_saving() {
    let mut e = editor();
    let effects = e.execute_ex("w %:~.copy");
    let [Effect::ModifyFilename { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let effects = e.handle(Event::FilenameResolved {
        request: *request,
        result: Ok(rv_engine::ResolvedFilename {
            value: "~/name".into(),
            absolute: "/home/test/name".into(),
        }),
    });
    let [Effect::ExpandFilenameEnvironment { request, path, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(path, &PathBuf::from("~/name"));
    let effects = e.handle(Event::FilenameResolved {
        request: *request,
        result: Ok("/home/test/name".into()),
    });
    let [Effect::SaveFile { path, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(path, &PathBuf::from("/home/test/name.copy"));
}

#[test]
fn relative_result_is_an_alias_of_the_original_buffer() {
    let mut e = editor();
    let effects = e.execute_ex("w %:.");
    let [Effect::ModifyFilename { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let effects = e.handle(Event::FilenameResolved {
        request: *request,
        result: Ok(rv_engine::ResolvedFilename {
            value: "name.tar.gz".into(),
            absolute: "/root/relative/name.tar.gz".into(),
        }),
    });
    let [Effect::SaveFile { options, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(options.expected.as_ref().unwrap().len, 5);
}

#[test]
fn numbered_filename_expansion_keeps_modifiers_and_suffixes() {
    for (argument, expected) in [
        ("#1.copy", "relative/name.tar.gz.copy"),
        ("#01:t.copy", "name.tar.gz.copy"),
        ("#1:r.copy", "relative/name.tar.copy"),
    ] {
        let mut e = editor();
        let effects = e.execute_ex(&format!("w {argument}"));
        let [Effect::SaveFile { path, .. }] = effects.as_slice() else {
            panic!("{argument}: {effects:?}")
        };
        assert_eq!(path, &PathBuf::from(expected));
    }
}
#[test]
fn zero_uses_alternate_and_unknown_numbers_abort_before_saving() {
    let mut other = editor();
    let effects = other.execute_ex("w second");
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    other.handle(saved(*request, snapshot.version()));
    for argument in ["#0.copy", "#3.copy"] {
        let effects = other.execute_ex(&format!("w {argument}"));
        let [
            Effect::SaveFile {
                request,
                snapshot,
                path,
                ..
            },
        ] = effects.as_slice()
        else {
            panic!("{effects:?}")
        };
        assert_eq!(path, &PathBuf::from("second.copy"));
        other.handle(saved(*request, snapshot.version()));
    }
    for argument in ["#2", "#3", "#999999999999999999999999"] {
        let mut editor = editor();
        assert!(editor.execute_ex(&format!("w {argument} | q!")).is_empty());
        assert!(editor.message().is_some());
    }
}

#[test]
fn glob_request_preserves_escapes_and_failure_aborts_tail() {
    let mut e = editor();
    let effects = e.execute_ex(r"w name\*?.rs | q!");
    let [
        Effect::ExpandFilename {
            request, pattern, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(pattern, &PathBuf::from(r"name\*?.rs"));
    assert!(
        e.handle(Event::FilenameResolved {
            request: *request,
            result: Err(rv_core::IoError("multiple names".into()))
        })
        .is_empty()
    );
}
#[test]
fn environment_result_is_used_as_path_without_ex_reparsing() {
    let mut e = editor();
    let effects = e.execute_ex("w $RV_FILENAME_TEST | q!");
    let [Effect::ExpandFilename { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let effects = e.handle(Event::FilenameResolved {
        request: *request,
        result: Ok("literal|name".into()),
    });
    let [
        Effect::SaveFile {
            request,
            snapshot,
            path,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(path, &PathBuf::from("literal|name"));
    assert_eq!(
        e.handle(saved(*request, snapshot.version())),
        vec![Effect::Quit]
    );
}
