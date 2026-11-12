//! Ex実行入口からモード別のASCII定義と照会文字列を観測する。
use rv_engine::{Editor, ExHandler, Key, MappingMode, MappingScope};
use serde_json::{Value, json};
use std::io::{self, Read};
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let input: Value = serde_json::from_str(&input).unwrap();
    let mut editor = Editor::default();
    let mut failed = false;
    for command in input["commands"].as_array().unwrap() {
        match rv_ex::Executor.execute(&mut editor, command.as_str().unwrap()) {
            Ok(effects) => assert!(effects.is_empty(), "unexpected effects: {effects:?}"),
            Err(_) => failed = true,
        }
    }
    if let Some(query) = input["query"].as_str() {
        match rv_ex::Executor.execute(&mut editor, query) {
            Ok(effects) => assert!(effects.is_empty(), "unexpected effects: {effects:?}"),
            Err(_) => failed = true,
        }
        let listing = editor
            .history_output()
            .map(|output| output.raw_lines().join("\n"))
            .or_else(|| editor.message().map(str::to_string));
        println!("{}", json!({"failed": failed, "listing": listing}));
        return;
    }
    let mut mappings = serde_json::Map::new();
    for (name, mode) in [
        ("n", MappingMode::Normal),
        ("x", MappingMode::Visual),
        ("s", MappingMode::Select),
        ("o", MappingMode::Operator),
        ("i", MappingMode::Insert),
        ("c", MappingMode::Command),
    ] {
        let mut values = serde_json::Map::new();
        for lhs in input["lhs"].as_array().unwrap() {
            let lhs = lhs.as_str().unwrap();
            let keys: Vec<_> = lhs.chars().map(Key::Char).collect();
            let mut value = Value::Null;
            for scope in [MappingScope::Buffer, MappingScope::Global] {
                if let Some((_, rhs, remap)) = editor
                    .mapping_definitions_in_scope(scope, mode)
                    .into_iter()
                    .find(|(from, _, _)| *from == keys)
                {
                    let rhs: String = rhs
                        .into_iter()
                        .map(|key| match key {
                            Key::Char(c) if c.is_ascii() => c,
                            _ => panic!("non-ASCII fixture key: {key:?}"),
                        })
                        .collect();
                    value = json!({"rhs": rhs, "remap": remap,
                        "script": editor.mapping_is_script_only(scope, mode, &keys),
                        "buffer": scope == MappingScope::Buffer});
                    break;
                }
            }
            values.insert(lhs.into(), value);
        }
        mappings.insert(name.into(), Value::Object(values));
    }
    println!("{}", json!({"failed": failed, "mappings": mappings}));
}
