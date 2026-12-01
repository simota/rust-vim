//! Parse error files with an `errorformat` and print the entries as JSON,
//! for comparison with Vim's `getqflist()` (scripts/differential-errorformat.py).
//! Input: a JSON array of {"efm", "text", "directory"}; output: one result per case.
use serde_json::{Value, json};
use std::io::{self, Read};

fn run(case: &Value) -> Value {
    let efm = case["efm"].as_str().unwrap();
    let text = case["text"].as_str().unwrap();
    let fs = rust_vim::quickfix::DirectoryFs {
        directory: case["directory"].as_str().unwrap().into(),
    };
    let format = match rv_engine::quickfix::ErrorFormat::new(efm) {
        Ok(format) => format,
        Err(error) => return json!({"error": error}),
    };
    match rv_engine::quickfix::parse_lines(
        rv_engine::quickfix::split_error_lines(text),
        &format,
        &fs,
    ) {
        Ok(entries) => Value::Array(
            entries
                .into_iter()
                .map(|entry| {
                    json!({
                        "filename": entry.filename.map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(),
                        "module": entry.module,
                        "lnum": entry.lnum,
                        "end_lnum": entry.end_lnum,
                        "col": entry.col,
                        "end_col": entry.end_col,
                        "vcol": u8::from(entry.vcol),
                        "pattern": entry.pattern,
                        "nr": entry.nr,
                        "type": if entry.kind == 0 { String::new() } else { char::from(entry.kind).to_string() },
                        "text": entry.text,
                        "valid": u8::from(entry.valid),
                    })
                })
                .collect(),
        ),
        Err(error) => json!({"error": error}),
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let cases: Vec<Value> = serde_json::from_str(&input).unwrap();
    let results: Vec<Value> = cases.iter().map(run).collect();
    println!("{}", serde_json::to_string(&results).unwrap());
}
