use rust_vim::fileio::{ExpansionControl, expand_option_environment_with_identifiers};
use rv_engine::{Editor, Effect, Event, OptionValue};
use std::{collections::VecDeque, os::unix::ffi::OsStrExt, rc::Rc};

#[test]
fn option_environment_expansion_uses_native_identifier_settings() {
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/identifier_expansion_native.json")).unwrap();
    let variables: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("fixtures/identifier_expansion_variables.json")).unwrap();
    let variables: std::collections::BTreeMap<std::ffi::OsString, std::ffi::OsString> = variables
        .into_iter()
        .map(|(name, value)| (name.into(), value.into()))
        .collect();
    assert_eq!(cases.len(), 216);
    let mut differences = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor
            .set_option(
                "isident",
                OptionValue::Str(case["isident"].as_str().unwrap().into()),
            )
            .unwrap();
        let mut command = String::from("set shell=");
        for c in case["input"].as_str().unwrap().chars() {
            if matches!(c, ' ' | '|' | '"') {
                command.push('\\');
            }
            command.push(c);
        }
        let mut effects: VecDeque<_> = editor.execute_ex(&command).into();
        while let Some(effect) = effects.pop_front() {
            match effect {
                Effect::ExpandOption {
                    request,
                    value,
                    identifiers,
                } => {
                    let result = expand_option_environment_with_identifiers(
                        &value,
                        &identifiers,
                        |name| variables.get(name).cloned(),
                        |_, _| panic!("unexpected user-home lookup"),
                        ExpansionControl::default(),
                    );
                    effects.extend(editor.handle(Event::OptionExpanded { request, result }));
                }
                other => panic!("unexpected effect {other:?}"),
            }
        }
        let expected: Vec<u8> =
            serde_json::from_value(case["native"]["set"]["bytes"].clone()).unwrap();
        assert_eq!(case["native"]["set"]["error"], "");
        let Some(OptionValue::Str(actual)) = editor.option("shell") else {
            panic!("string shell");
        };
        if actual.as_bytes() != expected || editor.message().is_some() {
            differences.push(format!(
                "{index} {command:?} setting={:?}: {:?} != {:?}; {:?}",
                case["isident"],
                actual.as_bytes(),
                expected,
                editor.message()
            ));
        }
    }
    assert!(
        differences.is_empty(),
        "{} differences: {}",
        differences.len(),
        differences.join("\n")
    );
}

#[test]
fn expansion_requests_own_the_identifier_table_from_issue_time() {
    for command in ["set shell=$RVEXP_A-B", "edit $RVEXP_A-B"] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor
            .set_option("isident", OptionValue::Str("@,48-57,_,192-255,45".into()))
            .unwrap();
        let effects = editor.execute_ex(command);
        editor
            .set_option("isident", OptionValue::Str("".into()))
            .unwrap();
        assert!(!editor.identifier_characters().contains(u32::from(b'-')));
        let [effect] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        let identifiers = match effect {
            Effect::ExpandOption { identifiers, .. }
            | Effect::ExpandFilename { identifiers, .. } => identifiers,
            other => panic!("unexpected effect {other:?}"),
        };
        assert!(identifiers.contains(u32::from(b'-')));
        assert!(identifiers.contains(u32::from(b'_')));
    }
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor
        .set_option("isident", OptionValue::Str("@,48-57,_,192-255,45".into()))
        .unwrap();
    let mut effects = Vec::new();
    for c in ":e $RVEXP_A-B/\t".chars() {
        effects.extend(editor.handle(Event::Key(rv_engine::Key::Char(c))));
    }
    editor
        .set_option("isident", OptionValue::Str("".into()))
        .unwrap();
    let [Effect::CompleteFilename { context, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert!(context.identifiers.contains(u32::from(b'-')));
    assert!(context.identifiers.contains(u32::from(b'_')));
}

#[test]
fn file_environment_expansion_matches_native_paths_bodies_and_errors() {
    use std::{ffi::OsString, fs, path::Path};
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/identifier_expansion_native.json")).unwrap();
    let variables: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("fixtures/identifier_expansion_variables.json")).unwrap();
    let args: Vec<_> = std::env::args().collect();
    if !args
        .windows(2)
        .any(|p| p == ["--skip", "RV_IDENTIFIER_EXPANSION_CHILD"])
    {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "file_environment_expansion_matches_native_paths_bodies_and_errors",
                "--skip",
                "RV_IDENTIFIER_EXPANSION_CHILD",
            ])
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8")
            .envs(variables)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "controlled file child failed: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }
    let variables: std::collections::BTreeMap<OsString, OsString> = variables
        .into_iter()
        .map(|(n, v)| (n.into(), v.into()))
        .collect();
    let entries: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/identifier_expansion_files.json")).unwrap();
    let fixture = tempfile::tempdir().unwrap();
    for (name, entry) in entries.as_object().unwrap() {
        let path = fixture.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let bytes: Vec<u8> = serde_json::from_value(entry["data"].clone()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    let mut differences = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor
            .set_option(
                "isident",
                OptionValue::Str(case["isident"].as_str().unwrap().into()),
            )
            .unwrap();
        let mut command = String::from("edit! ");
        for c in case["input"].as_str().unwrap().chars() {
            if matches!(c, ' ' | '|' | '"') {
                command.push('\\');
            }
            command.push(c);
        }
        let mut effects: VecDeque<_> = editor.execute_ex(&command).into();
        let mut failed = false;
        while let Some(effect) = effects.pop_front() {
            let event = match effect {
                Effect::ExpandFilename {
                    request,
                    pattern,
                    shell,
                    command_flag,
                    shell_xquote,
                    shell_xescape,
                    identifiers,
                } => {
                    let result =
                        rust_vim::fileio::resolve_ex_filename_pattern_diagnostics_with_identifiers(
                            &pattern,
                            fixture.path(),
                            rust_vim::fileio::ExpansionShell {
                                program: &shell,
                                command_flag: &command_flag,
                                xquote: &shell_xquote,
                                xescape: &shell_xescape,
                            },
                            |n| variables.get(n).cloned(),
                            ExpansionControl::default(),
                            &identifiers,
                        );
                    match result {
                        Ok(rust_vim::fileio::FilenameExpansion::Resolved(path)) => {
                            Event::FilenameResolved {
                                request,
                                result: Ok(path),
                            }
                        }
                        Ok(rust_vim::fileio::FilenameExpansion::Warned { path, warning }) => {
                            Event::FilenameExpansionWarned {
                                request,
                                path,
                                warning,
                            }
                        }
                        Ok(rust_vim::fileio::FilenameExpansion::Skipped) => {
                            Event::FilenameExpansionSkipped { request }
                        }
                        Err(error) => {
                            failed = true;
                            Event::FilenameResolved {
                                request,
                                result: Err(error),
                            }
                        }
                    }
                }
                Effect::ResolveFilename { request, path } => Event::FilenameResolved {
                    request,
                    result: Ok(rust_vim::fileio::absolute_filename(&path, fixture.path()).into()),
                },
                Effect::LoadFileConfigured {
                    request,
                    path,
                    options,
                } => {
                    let path = if path.is_absolute() {
                        path
                    } else {
                        fixture.path().join(path)
                    };
                    if let Some(format) =
                        rust_vim::fileio::file_read_initial_format(&path, options.clone())
                    {
                        effects
                            .extend(editor.handle(Event::FileReadInitialized { request, format }));
                    }
                    let event =
                        rust_vim::fileio::load_file_configured_event(request, &path, options);
                    failed |= matches!(&event, Event::FileLoadedConfigured { result: Err(_), .. });
                    event
                }
                Effect::LoadFile { request, path } => {
                    let path = if path.is_absolute() {
                        path
                    } else {
                        fixture.path().join(path)
                    };
                    let event = rust_vim::fileio::load_file_configured_event(
                        request,
                        &path,
                        Default::default(),
                    );
                    failed |= matches!(&event, Event::FileLoadedConfigured { result: Err(_), .. });
                    event
                }
                other => panic!("unexpected effect {other:?}"),
            };
            effects.extend(editor.handle(event));
        }
        let expected = &case["native"]["edit"];
        let expected_path: Vec<u8> = serde_json::from_value(expected["bytes"].clone()).unwrap();
        let actual_path = if failed {
            Vec::new()
        } else {
            editor
                .ex_filename('%')
                .map(|p| {
                    rust_vim::fileio::absolute_filename(p, fixture.path())
                        .as_os_str()
                        .as_bytes()
                        .to_vec()
                })
                .unwrap_or_default()
        };
        let expected_relative = Path::new(std::ffi::OsStr::from_bytes(&expected_path))
            .strip_prefix("/tmp/rust-vim-identifier-expansion-d12f322/fixture")
            .map(|p| p.as_os_str().as_bytes().to_vec())
            .unwrap_or(expected_path);
        let actual_relative = Path::new(std::ffi::OsStr::from_bytes(&actual_path))
            .strip_prefix(fixture.path())
            .map(|p| p.as_os_str().as_bytes().to_vec())
            .unwrap_or(actual_path);
        let body: Vec<Vec<u8>> = if failed {
            Vec::new()
        } else {
            editor
                .buffer()
                .snapshot()
                .byte_text()
                .to_bytes()
                .split(|b| *b == b'\n')
                .map(<[u8]>::to_vec)
                .collect()
        };
        let error = if failed {
            format!("Vim(edit):{}", editor.message().unwrap_or("missing error"))
        } else {
            String::new()
        };
        let actual =
            serde_json::json!({"bytes":actual_relative,"body":body,"error":error,"errmsg":""});
        let mut normalized = expected.clone();
        normalized["bytes"] = serde_json::json!(expected_relative);
        if actual != normalized {
            differences.push(format!(
                "{index} {command:?} setting={}: {actual} != {normalized}",
                case["isident"]
            ));
        }
    }
    assert_eq!(cases.len(), 216);
    assert!(
        differences.is_empty(),
        "{} file differences: {}",
        differences.len(),
        differences.join("\n")
    );
}

#[test]
fn an_edit_target_below_a_regular_file_is_empty_and_readonly() {
    let fixture = tempfile::tempdir().unwrap();
    let parent = fixture.path().join("parent");
    std::fs::write(&parent, b"body\n").unwrap();
    let (loaded, empty) = rust_vim::fileio::load_file_configured_state(
        &parent.join("child"),
        rv_engine::FileIoOptions::default(),
    )
    .unwrap();
    assert!(empty);
    assert!(loaded.readonly);
    assert!(loaded.meta.is_none());
    let path = parent.join("child");
    let mut editor = Editor::with_text("old".into());
    let effects = editor
        .execute_file_command(rv_engine::FileCommand::Edit {
            path: Some(path.clone()),
            force: true,
        })
        .unwrap();
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let event = rust_vim::fileio::load_file_configured_event(*request, &path, Default::default());
    assert!(
        matches!(&event, Event::FileLoadedDiagnosed { diagnostic, .. } if diagnostic == "[Permission Denied]")
    );
    editor.handle(event);
    assert!(editor.readonly());
    assert!(editor.buffer().is_empty_buffer());
    assert!(editor.message().unwrap().ends_with("[Permission Denied]"));
    assert!(editor.message_keeps_text_cursor());
}
