use rv_engine::{Editor, Effect, Event, Key};
use std::rc::Rc;
#[test]
fn shell_completion_requests_cover_every_native_context() {
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/shell_completion_native.json")).unwrap();
    assert_eq!(cases.len(), 408);
    let mut missing = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let mut editor =
            Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        for c in format!(":{}", case["command"].as_str().unwrap()).chars() {
            if c == '\t' {
                editor.handle(Event::Key(Key::Char('\u{16}')));
            }
            editor.handle(Event::Key(Key::Char(c)));
        }
        let effects = editor.handle(Event::Key(Key::Char('\t')));
        if !effects
            .iter()
            .any(|effect| matches!(effect, Effect::CompleteFilename { .. }))
        {
            missing.push((index, case["command"].clone()));
        }
    }
    assert!(
        missing.is_empty(),
        "missing shell completion requests: {missing:?}"
    );
}

fn fixture() -> tempfile::TempDir {
    use std::{
        fs,
        os::unix::{ffi::OsStringExt, fs::PermissionsExt},
    };
    let entries: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/shell_completion_files.json")).unwrap();
    let dir = tempfile::tempdir().unwrap();
    for (name, entry) in entries.as_object().unwrap() {
        let bytes: Vec<_> = name
            .as_bytes()
            .chunks_exact(2)
            .map(|s| u8::from_str_radix(std::str::from_utf8(s).unwrap(), 16).unwrap())
            .collect();
        let path = dir.path().join(std::ffi::OsString::from_vec(bytes));
        if entry["directory"].as_bool().unwrap() {
            fs::create_dir_all(&path).unwrap();
        } else {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            if let Some(target) = entry["symlink"].as_str() {
                std::os::unix::fs::symlink(target, &path).unwrap();
            } else {
                let bytes: Vec<u8> = entry["data"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|n| n.as_u64().unwrap() as u8)
                    .collect();
                fs::write(&path, bytes).unwrap();
                fs::set_permissions(
                    &path,
                    fs::Permissions::from_mode(entry["mode"].as_u64().unwrap() as u32 & 0o7777),
                )
                .unwrap();
            }
        }
    }
    dir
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
#[test]
fn shell_path_candidates_match_all_native_bytes_and_diagnostics() {
    use rust_vim::fileio::{ExpansionControl, complete_filename_candidates};
    use rv_engine::{CommandLineCompletion, ExHandler, FilenameCompletionKind};
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/shell_completion_native.json")).unwrap();
    assert_eq!(cases.len(), 408);
    let dir = fixture();
    let editor = Editor::default();
    let mut differences = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let command = case["command"].as_str().unwrap();
        let CommandLineCompletion::ShellFiles {
            pattern,
            executables,
            ..
        } = rv_ex::Executor.complete_command_line_text(&editor, &command.into())
        else {
            differences.push(format!("missing shell context {index}"));
            continue;
        };
        for (mode, filtered) in [("all", false), ("filtered", true)] {
            let context = rv_engine::FilenameCompletionContext {
                identifiers: rv_engine::IdentifierCharacters::default(),
                filename_characters: Default::default(),
                kind: if executables {
                    FilenameCompletionKind::ShellCommand
                } else {
                    FilenameCompletionKind::ShellArgument
                },
                search_path: Some(
                    case["path"]
                        .as_str()
                        .unwrap()
                        .replace(
                            "/tmp/rust-vim-shell-completion-ed700fd/fixture",
                            dir.path().to_str().unwrap(),
                        )
                        .into(),
                ),
                current_file: None,
                alternate_file: None,
                shell: "/bin/sh".into(),
                command_flag: "-c".into(),
                shell_xquote: "".into(),
                shell_xescape: "".into(),
                wildignore: if filtered {
                    case["wildignore"].as_str().unwrap()
                } else {
                    ""
                }
                .into(),
                suffixes: if filtered {
                    case["suffixes"].as_str().unwrap()
                } else {
                    ""
                }
                .into(),
                wildignorecase: false,
                fileignorecase: false,
                expression: None,
                home_directory: None,
                ignore_case: false,
            };
            let actual = complete_filename_candidates(
                &pattern,
                dir.path(),
                &context,
                ExpansionControl::default(),
            );
            let native = &case["native"][mode];
            let error = native["error"].as_str().unwrap();
            if error.is_empty() {
                let expected: Vec<Vec<u8>> =
                    serde_json::from_value(native["bytes"].clone()).unwrap();
                match actual {
                    Ok(values) => {
                        let bytes: Vec<_> = values.iter().map(|v| unquote(&v.to_bytes())).collect();
                        if bytes != expected {
                            differences.push(format!(
                                "{index}/{mode} {command:?}: actual={bytes:?} expected={expected:?}"
                            ));
                        }
                    }
                    Err(e) => differences.push(format!("{index}/{mode}: unexpected error {e:?}")),
                }
            } else if !matches!(actual,Err(ref e) if error.strip_prefix("Vim(let):")==Some(e.0.as_str()))
            {
                differences.push(format!(
                    "{index}/{mode}: diagnostic {actual:?} expected={error}"
                ));
            }
        }
    }
    assert!(
        differences.is_empty(),
        "{} differences: {}",
        differences.len(),
        differences.join("\n")
    );
}

use rust_vim::fileio::ExpansionControl;
use rust_vim::fileio::complete_filename_candidates_with_diagnostics;
use rv_view::{Frame, Renderer};
use std::{collections::VecDeque, path::Path};
fn key(byte: u8) -> Key {
    if byte == 27 {
        Key::Escape
    } else {
        Key::Char(char::from(byte))
    }
}
fn input(e: &mut Editor, byte: u8, cwd: &Path, search_path: &std::ffi::OsStr) {
    let mut effects: VecDeque<_> = e.handle(Event::Key(key(byte))).into();
    while let Some(effect) = effects.pop_front() {
        let event = match effect {
            Effect::CompleteFilename {
                request,
                pattern,
                mut context,
            } => {
                context.search_path = Some(search_path.to_os_string());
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

#[test]
fn shell_completion_matches_all_native_physical_screens() {
    let dir = fixture();
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/shell_completion_screens.json")).unwrap();
    assert_eq!(cases.len(), 24);
    let mut differences = Vec::new();
    for case in cases {
        let path = std::ffi::OsString::from(case["path"].as_str().unwrap().replace(
            "/tmp/rust-vim-shell-completion-ed700fd/fixture",
            dir.path().to_str().unwrap(),
        ));
        let mut e =
            Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        let mut renderer = Renderer::default();
        let mut frame = Frame::new(80, 24);
        screen(&mut e, &mut renderer, &mut frame);
        for value in case["prelude"].as_array().unwrap() {
            input(&mut e, value.as_u64().unwrap() as u8, dir.path(), &path);
            screen(&mut e, &mut renderer, &mut frame);
        }
        for value in case["command"].as_array().unwrap() {
            input(&mut e, value.as_u64().unwrap() as u8, dir.path(), &path);
            screen(&mut e, &mut renderer, &mut frame);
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
                input(&mut e, value.as_u64().unwrap() as u8, dir.path(), &path);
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
