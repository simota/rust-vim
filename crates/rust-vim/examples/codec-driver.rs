//! 固定Vimと復号結果を比較するバッチ用の入口。
use rust_vim::fileio::{decode, encode};
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args().nth(1).ok_or("input JSON path")?;
    let inputs: Vec<Vec<u8>> = serde_json::from_slice(&fs::read(path)?)?;
    let roundtrip = env::args().nth(2).as_deref() == Some("--roundtrip");
    let results: Vec<_> = inputs
        .iter()
        .map(|input| {
            let decoded = decode(input);
            let mut result = serde_json::json!({
                "text": decoded.text,
            "bytes": decoded.text.as_bytes(),
                "encoding": format!("{:?}", decoded.options.encoding),
                "format": format!("{:?}", decoded.options.format),
                "endofline": decoded.options.endofline,
                "bom": decoded.options.bom,
            });
            if roundtrip {
                result["encoded"] = serde_json::json!(encode(&decoded.text, decoded.options).ok());
            }
            result
        })
        .collect();
    println!("{}", serde_json::to_string(&results)?);
    Ok(())
}
