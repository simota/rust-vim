use rust_vim::fileio::{ExpansionControl, complete_filename_candidates_with_diagnostics};
use rv_engine::{Editor, Effect, Event, Key};
use rv_view::{Frame, Renderer};
use std::{collections::VecDeque, fs, os::unix::ffi::OsStringExt, path::Path, rc::Rc};
fn key(byte: u8) -> Key {
    if byte == 27 {
        Key::Escape
    } else {
        Key::Char(char::from(byte))
    }
}
fn input(e: &mut Editor, byte: u8, cwd: &Path) {
    let mut effects: VecDeque<_> = e.handle(Event::Key(key(byte))).into();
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
#[test]
fn plus_command_candidates_and_literal_tab_transitions_match_native_screens() {
    let files: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/plus_command_files.json")).unwrap();
    let dir = tempfile::tempdir().unwrap();
    for (name, entry) in files.as_object().unwrap() {
        let bytes: Vec<_> = name
            .as_bytes()
            .chunks_exact(2)
            .map(|s| u8::from_str_radix(std::str::from_utf8(s).unwrap(), 16).unwrap())
            .collect();
        let path = dir.path().join(std::ffi::OsString::from_vec(bytes));
        if entry["directory"].as_bool().unwrap() {
            fs::create_dir_all(path).unwrap();
        } else {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let data: Vec<u8> = entry["data"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n.as_u64().unwrap() as u8)
                .collect();
            fs::write(path, data).unwrap();
        }
    }
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/plus_command_native.json")).unwrap();
    assert_eq!(cases.len(), 14);
    let mut differences = Vec::new();
    for case in &cases {
        assert!(case["prelude"].as_array().unwrap().is_empty());
        let mut e =
            Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        let mut renderer = Renderer::default();
        let mut frame = Frame::new(80, 24);
        screen(&mut e, &mut renderer, &mut frame);
        for value in case["command"].as_array().unwrap() {
            input(&mut e, value.as_u64().unwrap() as u8, dir.path());
            screen(&mut e, &mut renderer, &mut frame);
        }
        let actual = screen(&mut e, &mut renderer, &mut frame);
        if actual != case["post"] {
            differences.push((
                case["name"].clone(),
                "post".to_owned(),
                actual,
                case["post"].clone(),
            ));
        }
        for (index, step) in case["following"].as_array().unwrap().iter().enumerate() {
            for value in step["keys"].as_array().unwrap() {
                input(&mut e, value.as_u64().unwrap() as u8, dir.path());
                screen(&mut e, &mut renderer, &mut frame);
            }
            let actual = screen(&mut e, &mut renderer, &mut frame);
            if actual != step["screen"] {
                differences.push((
                    case["name"].clone(),
                    format!("step {index}"),
                    actual,
                    step["screen"].clone(),
                ));
            }
        }
        assert_eq!(
            e.buffer().snapshot().byte_text().to_bytes(),
            b"alpha\nnext\nlast"
        );
    }
    assert!(differences.is_empty(), "{differences:#?}");
}
