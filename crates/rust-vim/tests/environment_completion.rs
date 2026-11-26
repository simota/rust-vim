use rust_vim::fileio::{
    ExpansionControl, complete_filename_candidates, complete_filename_candidates_with_diagnostics,
};
use rv_engine::{Editor, Effect, Event, Key};
use rv_view::{Frame, Renderer};
use std::{
    collections::VecDeque,
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
    rc::Rc,
};
fn controlled(test: &str) -> bool {
    controlled_variables(
        test,
        include_str!("fixtures/environment_completion_variables.json"),
    )
}
fn controlled_variables(test: &str, variables: &str) -> bool {
    let args: Vec<_> = std::env::args().collect();
    if args
        .windows(2)
        .any(|pair| pair == ["--skip", "RV_ENV_COMPLETION_CHILD"])
    {
        return true;
    }
    let variables: std::collections::BTreeMap<String, String> =
        serde_json::from_str(variables).unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--skip", "RV_ENV_COMPLETION_CHILD"])
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("TERM", "xterm-256color")
        .env("LC_ALL", "C.UTF-8")
        .env("VIM", "/tmp/rv-controlled-vim")
        .env("VIMRUNTIME", "/tmp/rv-controlled-vim")
        .envs(variables)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "controlled child failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    false
}
fn fixture() -> tempfile::TempDir {
    let entries: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/environment_completion_files.json")).unwrap();
    let dir = tempfile::tempdir().unwrap();
    for (name, entry) in entries.as_object().unwrap() {
        let path = dir.path().join(name);
        if entry["directory"].as_bool().unwrap() {
            fs::create_dir_all(path).unwrap();
        } else {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let bytes: Vec<u8> = entry["data"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n.as_u64().unwrap() as u8)
                .collect();
            fs::write(path, bytes).unwrap();
        }
    }
    dir
}
fn key(byte: u8) -> Key {
    if byte == 27 {
        Key::Escape
    } else {
        Key::Char(char::from(byte))
    }
}
fn input(e: &mut Editor, byte: u8, cwd: &Path) {
    input_key(e, key(byte), cwd);
}
fn input_key(e: &mut Editor, key: Key, cwd: &Path) {
    let mut effects: VecDeque<_> = e.handle(Event::Key(key)).into();
    while let Some(effect) = effects.pop_front() {
        let event = match effect {
            Effect::CompleteFilename {
                request,
                pattern,
                context,
            } => {
                let result = complete_filename_candidates_with_diagnostics(
                    &pattern,
                    cwd,
                    &context,
                    ExpansionControl::default(),
                )
                .unwrap();
                if result.diagnostics.is_empty() {
                    Event::FilenameCompletionDone {
                        request,
                        result: Ok(result.candidates),
                    }
                } else {
                    Event::FilenameCompletionWarned {
                        request,
                        candidates: result.candidates,
                        diagnostics: result.diagnostics,
                    }
                }
            }
            Effect::ContinueInput => Event::ContinueInput,
            other => panic!("unexpected completion effect: {other:?}"),
        };
        effects.extend(e.handle(event));
    }
}
fn screen(e: &mut Editor, renderer: &mut Renderer, frame: &mut Frame) -> serde_json::Value {
    renderer.prepare_interactive(e);
    renderer.render(e, frame);
    let rows: Vec<_> = (0..24)
        .map(|y| {
            (0..80)
                .map(|x| frame.cell(x, y).unwrap().text.as_str())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect();
    serde_json::json!({"rows":rows,"cursor":frame.cursor().map(|(x,y)|vec![x,y])})
}

fn compare_native_screens(cases: &[serde_json::Value]) {
    let dir = fixture();
    let mut differences = Vec::new();
    for case in cases {
        let mut e =
            Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        let mut renderer = Renderer::default();
        let mut frame = Frame::new(80, 24);
        screen(&mut e, &mut renderer, &mut frame);
        for field in ["prelude", "command"] {
            let bytes: Vec<u8> = case[field]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n.as_u64().unwrap() as u8)
                .collect();
            for value in std::str::from_utf8(&bytes).unwrap().chars() {
                input_key(
                    &mut e,
                    if value == '\u{1b}' {
                        Key::Escape
                    } else {
                        Key::Char(value)
                    },
                    dir.path(),
                );
                screen(&mut e, &mut renderer, &mut frame);
            }
        }
        let actual = screen(&mut e, &mut renderer, &mut frame);
        if actual != case["post"] {
            differences.push(format!(
                "{} post: {actual} != {}",
                case["name"], case["post"]
            ));
        }
        for (index, step) in case["following"].as_array().unwrap().iter().enumerate() {
            for value in step["keys"].as_array().unwrap() {
                input(&mut e, value.as_u64().unwrap() as u8, dir.path());
                screen(&mut e, &mut renderer, &mut frame);
            }
            let actual = screen(&mut e, &mut renderer, &mut frame);
            if actual != step["screen"] {
                differences.push(format!(
                    "{} step {index}: {actual} != {}",
                    case["name"], step["screen"]
                ));
            }
        }
        assert_eq!(
            e.buffer().snapshot().byte_text().to_bytes(),
            b"alpha\nnext\nlast"
        );
    }
    assert!(
        differences.is_empty(),
        "{} differences: {}",
        differences.len(),
        differences.join("\n")
    );
}

fn unquote(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'\\' && at + 1 < bytes.len() {
            at += 1;
        }
        out.push(bytes[at]);
        at += 1;
    }
    out
}
fn compare_native_candidates(cases: &[serde_json::Value]) {
    use rv_engine::{
        CommandLineCompletion, ExHandler, FilenameCompletionContext, FilenameCompletionKind,
        OptionValue,
    };
    let dir = fixture();
    // Preserve the executable inventory used to capture the Vim candidates.
    let commands = tempfile::tempdir().unwrap();
    let executable = commands.path().join("executable");
    fs::File::create(&executable).unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    let search_path = commands.path().join("bin");
    fs::create_dir(&search_path).unwrap();
    for name in include_str!("fixtures/environment_completion_path.txt").lines() {
        fs::hard_link(&executable, search_path.join(name)).unwrap();
    }
    symlink(".", search_path.join("X11")).unwrap();
    let mut differences = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let mut editor = Editor::default();
        editor
            .set_option(
                "ignorecase",
                OptionValue::Bool(case["ignorecase"].as_bool().unwrap()),
            )
            .unwrap();
        editor
            .set_option(
                "smartcase",
                OptionValue::Bool(case["smartcase"].as_bool().unwrap()),
            )
            .unwrap();
        if let Some(setting) = case["isident"].as_str() {
            editor
                .set_option("isident", OptionValue::Str(setting.into()))
                .unwrap();
        }
        let command = case["command"].as_str().unwrap();
        let result = rv_ex::Executor.complete_command_line_text(&editor, &command.into());
        let request = match result {
            CommandLineCompletion::Files { pattern, .. } => {
                Some((pattern, FilenameCompletionKind::Files))
            }
            CommandLineCompletion::ShellFiles {
                pattern,
                executables,
                ..
            } => Some((
                pattern,
                if executables {
                    FilenameCompletionKind::ShellCommand
                } else {
                    FilenameCompletionKind::ShellArgument
                },
            )),
            CommandLineCompletion::EnvironmentNames { start, pattern } => {
                assert_eq!(command.as_bytes()[start - 1], b'$');
                assert_eq!(pattern.to_bytes(), command.as_bytes()[start..]);
                Some((pattern, FilenameCompletionKind::Environment))
            }
            _ => None,
        };
        let actual = if let Some((pattern, kind)) = request {
            let context = FilenameCompletionContext {
                identifiers: editor.identifier_characters(),
                filename_characters: Default::default(),
                kind,
                search_path: Some(search_path.as_os_str().to_owned()),
                current_file: None,
                alternate_file: None,
                shell: "/bin/sh".into(),
                command_flag: "-c".into(),
                shell_xquote: "".into(),
                shell_xescape: "".into(),
                suffixes: ".bak,~,.o,.h,.info,.swp,.obj".into(),
                wildignore: "".into(),
                wildignorecase: false,
                fileignorecase: false,
                expression: None,
                home_directory: None,
                ignore_case: case["ignorecase"].as_bool().unwrap(),
            };
            complete_filename_candidates(
                &pattern,
                dir.path(),
                &context,
                ExpansionControl::default(),
            )
            .map(|values| {
                values
                    .into_iter()
                    .map(|v| {
                        if kind == FilenameCompletionKind::Environment {
                            v.to_bytes()
                        } else {
                            unquote(&v.to_bytes())
                        }
                    })
                    .collect::<Vec<_>>()
            })
        } else {
            Ok(Vec::new())
        };
        let expected: Vec<Vec<u8>> =
            serde_json::from_value(case["native"]["result"]["bytes"].clone()).unwrap();
        assert_eq!(case["native"]["result"]["error"], "");
        if actual.as_ref().ok() != Some(&expected) {
            differences.push(format!(
                "{index} {command:?}: {actual:?} expected={expected:?}"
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
fn environment_candidates_and_file_fallback_match_native_bytes() {
    if !controlled("environment_candidates_and_file_fallback_match_native_bytes") {
        return;
    }
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/environment_completion_native.json")).unwrap();
    assert_eq!(cases.len(), 324);
    compare_native_candidates(&cases);
}
#[test]
fn environment_non_ascii_identifier_bytes_match_native() {
    if !controlled_variables(
        "environment_non_ascii_identifier_bytes_match_native",
        include_str!("fixtures/environment_identifier_variables.json"),
    ) {
        return;
    }
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/environment_identifier_native.json")).unwrap();
    assert_eq!(cases.len(), 25);
    compare_native_candidates(&cases);
}

#[test]
fn environment_names_and_context_transitions_match_native_screens() {
    if !controlled("environment_names_and_context_transitions_match_native_screens") {
        return;
    }
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/environment_completion_screens.json")).unwrap();
    assert_eq!(cases.len(), 24);
    compare_native_screens(&cases);
}
#[test]
fn environment_micro_sign_input_matches_native_screens() {
    if !controlled_variables(
        "environment_micro_sign_input_matches_native_screens",
        include_str!("fixtures/environment_identifier_variables.json"),
    ) {
        return;
    }
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/environment_micro_screens.json")).unwrap();
    assert_eq!(cases.len(), 2);
    compare_native_screens(&cases);
}

#[test]
fn configured_identifiers_match_native_completion_candidates() {
    if !controlled_variables(
        "configured_identifiers_match_native_completion_candidates",
        include_str!("fixtures/environment_identifier_variables.json"),
    ) {
        return;
    }
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/isident_completion_native.json")).unwrap();
    assert_eq!(cases.len(), 480);
    compare_native_candidates(&cases);
}
#[test]
fn configured_identifiers_match_native_input_screens() {
    if !controlled_variables(
        "configured_identifiers_match_native_input_screens",
        include_str!("fixtures/environment_identifier_variables.json"),
    ) {
        return;
    }
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/isident_completion_screens.json")).unwrap();
    assert_eq!(cases.len(), 14);
    compare_native_screens(&cases);
}
