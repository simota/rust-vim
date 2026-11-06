//! 正規表現の独立したNative比較入口。
use serde_json::{Value, json};
use std::io::{self, Read};
fn run(case: &Value) -> Value {
    let text = case["text"].as_str().unwrap();
    let options = rv_regex::CompileOptions {
        keyword: match case["keyword"].as_str() {
            Some(value) => match rv_core::KeywordSet::parse(value) {
                Ok(keyword) => keyword,
                Err(_) => return json!({"error":true}),
            },
            None => rv_core::KeywordSet::default(),
        },
        ignore_case: case["ignore_case"].as_bool().unwrap_or(false),
        smart_case: case["smart_case"].as_bool().unwrap_or(false),
        ..rv_regex::CompileOptions::default()
    };
    let regex = match rv_regex::Regex::compile(case["pattern"].as_str().unwrap(), options) {
        Ok(regex) => regex,
        Err(_) => return json!({"error":true}),
    };
    let snapshot = rv_core::Buffer::new(text.into()).snapshot();
    let visual = case["visual"]
        .as_array()
        .map(|bounds| bounds[0].as_u64().unwrap() as usize..=bounds[1].as_u64().unwrap() as usize);
    if case["highlights"].as_bool() == Some(true) {
        return match regex.highlights(&snapshot, visual, || false) {
            Ok(Some(map)) => json!({
                "error": false,
                "painted": (0..=snapshot.len_bytes()).filter(|&byte| map.contains(byte)).collect::<Vec<_>>()
            }),
            Ok(None) => unreachable!("取消していない走査"),
            Err(_) => json!({"error": true}),
        };
    }
    match regex.find(
        &snapshot,
        case["start"].as_u64().unwrap_or(0) as usize,
        visual,
    ) {
        Err(_) => json!({"error":true}),
        Ok(None) => json!({"error":false,"match":null,"groups":[]}),
        Ok(Some(m)) => {
            let matched = snapshot
                .text_range(m.range.clone())
                .unwrap()
                .as_str()
                .to_owned();
            let groups = (0..10)
                .map(|index| {
                    m.groups
                        .get(index)
                        .and_then(|range| range.clone())
                        .map(|range| snapshot.text_range(range).unwrap().as_str().to_owned())
                        .unwrap_or_default()
                })
                .collect::<Vec<_>>();
            json!({"error":false,"match":[matched,m.range.start,m.range.end],"groups":groups})
        }
    }
}
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let cases: Vec<Value> = serde_json::from_str(&input).unwrap();
    println!("{}", json!(cases.iter().map(run).collect::<Vec<_>>()));
}
