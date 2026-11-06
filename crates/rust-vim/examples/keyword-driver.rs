//! iskeywordの文字表と文字種をNativeへ照合する入口。
use serde_json::{Value, json};
use std::io::{self, Read};
fn main() {
    let mut text = String::new();
    io::stdin().read_to_string(&mut text).unwrap();
    let input: Value = serde_json::from_str(&text).unwrap();
    let result: Vec<Value> = input["values"].as_array().unwrap().iter().map(|value| {
        match rv_core::KeywordSet::parse(value.as_str().unwrap()) {
            Err(_) => json!({"error":true}),
            Ok(set) => {
                let chars: Vec<char> = input["codes"].as_array().unwrap().iter().map(|n| char::from_u32(n.as_u64().unwrap() as u32).unwrap()).collect();
                json!({"error":false,"selected":chars.iter().map(|c| set.contains(*c)).collect::<Vec<_>>(),"classes":chars.iter().map(|c| set.class(*c)).collect::<Vec<_>>()})
            }
        }
    }).collect();
    println!("{}", json!(result));
}
