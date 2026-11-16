use rv_core::ByteText;
use rv_engine::Editor;
use serde_json::Value;

fn bytes(value: &Value) -> Vec<u8> {
    serde_json::from_value(value.clone()).unwrap()
}

#[test]
fn native_filename_patterns_and_replacements_preserve_string_mode_bytes_and_diagnostics() {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/native_filename_syntax.json")).unwrap();
    let cases = fixture["rows"].as_array().unwrap();
    assert_eq!(cases.len(), 136);
    let mut failures = Vec::new();
    for case in cases {
        let input = &case["input"];
        let name = bytes(&input["data"]);
        let pattern = ByteText::from_bytes(&bytes(&input["pattern"]));
        let replacement = ByteText::from_bytes(&bytes(&input["replacement"]));
        assert_eq!(case["native"]["substitute"], case["native"]["modifier"]);
        let result = Editor::substitute_filename_text(
            &name,
            &pattern,
            &replacement,
            input["global"].as_bool().unwrap(),
            input["ignore_case"].as_bool().unwrap(),
        )
        .unwrap();
        let expected = &case["native"]["modifier"];
        let expected_error = bytes(&expected["error"]);
        if result.value != bytes(&expected["bytes"])
            || result.diagnostic.is_some() == expected_error.is_empty()
            || result
                .native_diagnostic
                .as_deref()
                .unwrap_or_default()
                .as_bytes()
                != expected_error
        {
            failures.push(format!("{input}: {result:?}, expected {expected}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
