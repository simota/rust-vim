use rv_engine::{Editor, Effect, Event, OptionValue};
use std::{collections::VecDeque, path::Path, rc::Rc};

fn deliver(editor: &mut Editor, initial: Vec<Effect>, cwd: &Path) {
    let mut pending: VecDeque<_> = initial.into();
    while let Some(effect) = pending.pop_front() {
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
                        cwd,
                        rust_vim::fileio::ExpansionShell {
                            program: &shell,
                            command_flag: &command_flag,
                            xquote: &shell_xquote,
                            xescape: &shell_xescape,
                        },
                        |_| None,
                        Default::default(),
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
                    Err(error) => Event::FilenameResolved {
                        request,
                        result: Err(error),
                    },
                }
            }
            Effect::ResolveFilename { request, path } => Event::FilenameResolved {
                request,
                result: Ok(rust_vim::fileio::absolute_filename(&path, cwd).into()),
            },
            Effect::LoadFileConfigured {
                request,
                path,
                options,
            } => {
                let path = if path.is_absolute() {
                    path
                } else {
                    cwd.join(path)
                };
                if let Some(format) =
                    rust_vim::fileio::file_read_initial_format(&path, options.clone())
                {
                    pending.extend(editor.handle(Event::FileReadInitialized { request, format }));
                }
                rust_vim::fileio::load_file_configured_event(request, &path, options)
            }
            Effect::LoadFile { request, path } => {
                let path = if path.is_absolute() {
                    path
                } else {
                    cwd.join(path)
                };
                rust_vim::fileio::load_file_configured_event(request, &path, Default::default())
            }
            Effect::WarnReadonly { request } => Event::ReadonlyWarningDone {
                request,
                interrupted: false,
            },
            other => panic!("unexpected effect {other:?}"),
        };
        pending.extend(editor.handle(event));
    }
}

#[test]
fn native_open_failures_preserve_command_state_and_read_diagnostics() {
    use std::os::unix::{
        fs::{MetadataExt, PermissionsExt, symlink},
        process::CommandExt,
    };
    const MARKER: &str = "RV_OPEN_FAILURE_CHILD";
    if !std::env::args()
        .collect::<Vec<_>>()
        .windows(2)
        .any(|args| args == ["--skip", MARKER])
    {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command.args([
            "--exact",
            "native_open_failures_preserve_command_state_and_read_diagnostics",
            "--skip",
            MARKER,
        ]);
        command
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("LC_ALL", "C.UTF-8");
        if std::fs::metadata("/proc/self").unwrap().uid() == 0 {
            command.gid(65534).uid(65534);
        }
        let result = command.output().unwrap();
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let fixture = root.path().join("fixture");
    std::fs::create_dir(&fixture).unwrap();
    let entries: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/file_open_failures_files.json")).unwrap();
    for (name, entry) in entries.as_object().unwrap() {
        let path = fixture.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        if let Some(target) = entry["target"].as_str() {
            symlink(target, path).unwrap();
        } else if entry["data"].is_null() {
            std::fs::create_dir_all(path).unwrap();
        } else {
            let data: Vec<u8> = serde_json::from_value(entry["data"].clone()).unwrap();
            std::fs::write(path, data).unwrap();
        }
    }
    struct Restore(Vec<std::path::PathBuf>);
    impl Drop for Restore {
        fn drop(&mut self) {
            use std::os::unix::fs::PermissionsExt;
            for path in &self.0 {
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
            }
        }
    }
    let _restore = Restore(vec![fixture.join("blocked"), fixture.join("search-only")]);
    for directories in [false, true] {
        for (name, entry) in entries.as_object().unwrap() {
            if entry["target"].is_null() && entry["data"].is_null() == directories {
                std::fs::set_permissions(
                    fixture.join(name),
                    std::fs::Permissions::from_mode(
                        entry["mode"].as_u64().unwrap() as u32 & 0o7777,
                    ),
                )
                .unwrap();
            }
        }
    }
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/file_open_failures_native.json")).unwrap();
    assert_eq!(cases.len(), 99);
    let mut differences = Vec::new();
    for (index, native) in cases.iter().enumerate() {
        let input = &native["input"];
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = editor.open_file("fixture/current".into());
        deliver(&mut editor, effects, root.path());
        let setup = input["setup"].as_str().unwrap();
        if !setup.is_empty() {
            let effects = editor.execute_ex(setup);
            deliver(&mut editor, effects, root.path());
        }
        let command = format!(
            "{} fixture/{}",
            input["verb"].as_str().unwrap(),
            input["path"].as_str().unwrap()
        );
        let effects = editor.execute_ex(&command);
        deliver(&mut editor, effects, root.path());
        let (line, byte) = editor.cursor();
        let global_ro = matches!(editor.global_option("ro"), Some(OptionValue::Bool(true)));
        let actual = serde_json::json!({"body":editor.buffer().text().split('\n').collect::<Vec<_>>(),"cursor":[line+1,byte+1],"readonly":[i64::from(editor.readonly()),i64::from(global_ro)],"modified":i64::from(editor.is_modified()),"name":editor.ex_filename('%').unwrap().to_string_lossy()});
        for field in ["body", "cursor", "readonly", "modified", "name"] {
            if actual[field] != native[field] {
                differences.push(format!(
                    "{index} {command} {field}: {} != {}",
                    actual[field], native[field]
                ));
            }
        }
        let exception = native["exception"].as_str().unwrap();
        let expected = if exception.is_empty() {
            native["errmsg"].as_str().unwrap()
        } else {
            exception.split_once(':').unwrap().1
        };
        if !expected.is_empty() && editor.message() != Some(expected) {
            differences.push(format!(
                "{index} {command} diagnostic: {:?} != {expected:?}",
                editor.message()
            ));
        }
    }
    assert!(
        differences.is_empty(),
        "{} differences:\n{}",
        differences.len(),
        differences.join("\n")
    );
}
