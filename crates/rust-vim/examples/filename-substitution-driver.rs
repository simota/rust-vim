use std::io::Read;
fn main() {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).unwrap();
    let cases: serde_json::Value = serde_json::from_str(&text).unwrap();
    let rows: Vec<_> = cases
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            let mut editor = rv_engine::Editor::default();
            editor
                .set_option(
                    "ignorecase",
                    rv_engine::OptionValue::Bool(case["ignore_case"].as_bool().unwrap_or(false)),
                )
                .unwrap();
            let bytes: Vec<u8> = serde_json::from_value(case["bytes"].clone()).unwrap();
            match editor.substitute_filename(
                &bytes,
                case["pattern"].as_str().unwrap(),
                case["replacement"].as_str().unwrap(),
                case["global"].as_bool().unwrap(),
            ) {
                Ok(bytes) => serde_json::json!({"bytes":bytes,"error":null}),
                Err(error) => serde_json::json!({"bytes":null,"error":error}),
            }
        })
        .collect();
    println!("{}", serde_json::to_string(&rows).unwrap());
}
