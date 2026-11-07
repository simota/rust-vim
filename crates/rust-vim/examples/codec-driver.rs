//! 固定Vimと復号結果を比較するバッチ用の入口。
use rust_vim::fileio::{decode, encode, load_file};
use rv_engine::{Editor, Effect, Event};
use std::{env, fs, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let path = args.get(1).ok_or("input JSON path")?;
    let inputs: Vec<Vec<u8>> = serde_json::from_slice(&fs::read(path)?)?;
    let roundtrip = args.iter().any(|arg| arg == "--roundtrip");
    let loaded = args.iter().any(|arg| arg == "--loaded");
    let read_state = args.iter().any(|arg| arg == "--read-state");
    let mut results = Vec::new();
    for (index, input) in inputs.iter().enumerate() {
        let (text, options, warning, empty) = if loaded {
            let source = Path::new(path).parent().unwrap().join(index.to_string());
            let value = load_file(&source).map_err(|error| std::io::Error::other(error.0))?;
            let mut editor = Editor::default();
            let Effect::LoadFile { request, .. } = editor.open_file(source)[0] else {
                unreachable!()
            };
            editor.handle(Event::FileLoaded {
                request,
                result: Ok(value),
            });
            let state = editor.file_state().unwrap();
            (
                editor.buffer().snapshot().byte_text(),
                state.options,
                state.roundtrip_warning,
                editor.buffer().is_empty_buffer(),
            )
        } else {
            let value = decode(input);
            (value.text, value.options, value.roundtrip_warning, false)
        };
        let mut result = serde_json::json!({
            "text": text.buffer_text(), "bytes": text.to_bytes(),
            "encoding": format!("{:?}", options.encoding),
            "format": format!("{:?}", options.format),
            "endofline": options.endofline, "bom": options.bom,
        });
        if roundtrip {
            let mut saving = options;
            if empty {
                saving.endofline = false;
            }
            result["encoded"] = serde_json::json!(encode(&text, saving).ok());
        }
        if read_state {
            result["warning"] = serde_json::json!(warning);
            result["empty_buffer"] = serde_json::json!(empty);
        }
        results.push(result);
    }
    println!("{}", serde_json::to_string(&results)?);
    Ok(())
}
