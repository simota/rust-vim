//! 原byteを保持したSnapshotの検索結果を固定Nativeへ照合する入口。
use rv_core::{Buffer, ByteText};
use rv_regex::{CompileOptions, Regex};
use serde_json::json;
use std::{collections::HashMap, env, fs};
struct Case {
    bytes: Vec<u8>,
    pattern: ByteText,
    start: usize,
    keyword: Option<String>,
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = env::args().nth(1).ok_or("input JSON path")?;
    let cases: Vec<serde_json::Value> = serde_json::from_slice(&fs::read(input)?)?;
    let mut patterns = HashMap::new();
    let mut output = Vec::new();
    for value in cases {
        let case = Case {
            bytes: value["bytes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|b| b.as_u64().unwrap() as u8)
                .collect(),
            pattern: if let Some(bytes) = value.get("pattern_bytes") {
                ByteText::from_bytes(&serde_json::from_value::<Vec<u8>>(bytes.clone())?)
            } else {
                value["pattern"].as_str().unwrap().into()
            },
            start: value["start"].as_u64().unwrap() as usize,
            keyword: value["keyword"].as_str().map(str::to_owned),
        };
        let options = CompileOptions {
            keyword: case
                .keyword
                .as_deref()
                .map(str::parse)
                .transpose()?
                .unwrap_or_default(),
            ..CompileOptions::default()
        };
        let string_mode = value["string_mode"].as_bool() == Some(true);
        let regex = patterns
            .entry((case.pattern.to_bytes(), case.keyword.clone(), string_mode))
            .or_insert_with(|| {
                if string_mode {
                    Regex::compile_string_text(&case.pattern, options)
                } else {
                    Regex::compile_text(&case.pattern, options)
                }
            });
        let Ok(regex) = regex else {
            output.push(json!({"error": true}));
            continue;
        };
        let text = ByteText::from_bytes(&case.bytes);
        let start = text
            .as_str()
            .char_indices()
            .map(|(at, _)| at)
            .chain(std::iter::once(text.len()))
            .find(|&at| text.native_offset(at) == case.start)
            .unwrap();
        let buffer = Buffer::with_empty_buffer(text.clone(), false);
        let start = if value["cursor_start"].as_bool() == Some(true) {
            let mut offset = 0;
            let mut normalized = start;
            for row in 0..buffer.line_count() {
                let line = buffer.line_content(row).unwrap();
                if start <= offset + line.len_bytes() {
                    normalized = offset + line.floor_boundary(start - offset);
                    break;
                }
                offset += buffer.line(row).unwrap().len();
            }
            normalized
        } else {
            start
        };
        let snapshot = buffer.snapshot();
        let found = regex.find(&snapshot, start, None);
        if value["buffer_search"].as_bool() == Some(true) {
            output.push(match found {
                Err(_) => json!({"error":true}),
                Ok(found) => {
                    json!({"error":false,"start":found.map(|m|text.native_offset(m.range.start))})
                }
            });
            continue;
        }
        output.push(match found {
            Err(_) => json!({"error": true}),
            Ok(None) => json!({"error": false, "range": null, "bytes": []}),
            Ok(Some(found)) => json!({"error": false,
                "range": [text.native_offset(found.range.start), text.native_offset(found.range.end)],
                "bytes": found.capture(&snapshot,0).unwrap().to_bytes()}),
        });
    }
    println!("{}", serde_json::to_string(&output)?);
    Ok(())
}
