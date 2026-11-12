//! 履歴表示を制御clockと即時I/O応答で描画し、全セルを観測するdriver。
use rv_engine::{Editor, Effect, Event, Key};
use std::{collections::VecDeque, io::Read, rc::Rc};
fn deliver(editor: &mut Editor, effects: Vec<Effect>) {
    let mut queue = VecDeque::from(effects);
    while let Some(effect) = queue.pop_front() {
        let event = match effect {
            Effect::ContinueInput => Event::ContinueInput,
            Effect::FormatHistoryTimes {
                request,
                now,
                timestamps,
            } => Event::HistoryTimesFormatted {
                request,
                result: rust_vim::format_history_times(now, &timestamps),
            },
            Effect::SaveFile {
                request, snapshot, ..
            } => Event::FileSaved {
                request,
                result: Ok(rv_core::SavedMeta {
                    report: None,
                    new_file: false,
                    meta: rv_core::FileMeta {
                        modified: None,
                        len: snapshot.text().len() as u64,
                    },
                    version: snapshot.version(),
                }),
            },
            effect => panic!("unexpected screen-driver effect: {effect:?}"),
        };
        queue.extend(editor.handle(event));
    }
}
fn input(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        let effects = editor.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
        deliver(editor, effects);
    }
}
fn screen(editor: &mut Editor) -> serde_json::Value {
    let mut renderer = rv_view::Renderer::default();
    renderer.prepare(editor);
    let mut frame = rv_view::Frame::new(80, 24);
    renderer.render(editor, &mut frame);
    let grid: Vec<Vec<String>> = (0..24)
        .map(|row| {
            (0..80)
                .map(|col| frame.cell(col, row).unwrap().text.clone())
                .collect()
        })
        .collect();
    serde_json::json!({"grid":grid,"footer":grid[23],"cursor":frame.cursor().map(|(col,row)|[col,row])})
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text)?;
    let program: serde_json::Value = serde_json::from_str(&text)?;
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.set_time(1000);
    let Effect::LoadFile { request, .. } = editor.open_file("input".into()).remove(0) else {
        panic!("load")
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            recovery: None,
            text: "abcdef\nnext\nthird\nfourth\nfifth".into(),
            options: rv_core::FileOptions::default(),
            roundtrip_warning: false,
            meta: None,
        }),
    });
    input(&mut editor, ":set ttimeout ttimeoutlen=20\r");
    input(&mut editor, program["setup"].as_str().unwrap_or(""));
    input(&mut editor, program["prelude"].as_str().unwrap_or(""));
    if let Some(clock) = program["clock"].as_i64() {
        editor.set_time(clock as isize);
    }
    input(&mut editor, "\x0c");
    let mut output = Vec::new();
    let mut before = screen(&mut editor);
    before["stage"] = "before".into();
    output.push(before);
    input(
        &mut editor,
        if program["setup"].as_str().unwrap_or("").is_empty() {
            program["query"].as_str().unwrap_or(":undolist\r")
        } else {
            "Q"
        },
    );
    let mut listed = screen(&mut editor);
    listed["stage"] = "listed".into();
    output.push(listed);
    if program["name"] == "paged" {
        input(&mut editor, " ");
        let mut page = screen(&mut editor);
        page["stage"] = "page-space".into();
        output.push(page);
    }
    if let Some(steps) = program["steps"].as_array() {
        for (index, keys) in steps.iter().enumerate() {
            input(&mut editor, keys.as_str().unwrap());
            let mut step = screen(&mut editor);
            step["stage"] = format!("step-{index}").into();
            output.push(step);
        }
    }
    input(&mut editor, "\r");
    let mut enter = screen(&mut editor);
    enter["stage"] = "enter".into();
    output.push(enter);
    input(&mut editor, "j");
    let mut motion = screen(&mut editor);
    motion["stage"] = "motion".into();
    output.push(motion);
    println!("{}", serde_json::to_string(&output)?);
    Ok(())
}
