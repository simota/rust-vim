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
            if case.get("pattern_bytes").is_some() || case.get("replacement_bytes").is_some() {
                let field = |plain: &str, raw: &str| {
                    case.get(raw).map_or_else(
                        || rv_engine::ByteText::from(case[plain].as_str().unwrap()),
                        |value| {
                            let bytes: Vec<u8> = serde_json::from_value(value.clone()).unwrap();
                            rv_engine::ByteText::from_bytes(&bytes)
                        },
                    )
                };
                return match rv_engine::Editor::substitute_filename_text(
                    &bytes,
                    &field("pattern", "pattern_bytes"),
                    &field("replacement", "replacement_bytes"),
                    case["global"].as_bool().unwrap(),
                    case["ignore_case"].as_bool().unwrap_or(false),
                ) {
                    Ok(result) => serde_json::json!({"bytes":result.value,"error":result.diagnostic,"native_error":result.native_diagnostic}),
                    Err(error) => serde_json::json!({"bytes":null,"error":error,"native_error":null}),
                };
            }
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
