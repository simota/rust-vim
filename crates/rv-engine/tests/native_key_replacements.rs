use rv_core::ByteText;
use rv_engine::{Editor, SubstituteOptions};
use serde_json::Value;
fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/native_key_replacements.json")).unwrap()
}
fn bytes(value: &Value) -> Vec<u8> {
    serde_json::from_value(value.clone()).unwrap()
}
#[test]
fn native_key_packets_are_opaque_in_literal_string_replacements() {
    let fixture = fixture();
    let cases = fixture["literals"].as_array().unwrap();
    assert_eq!(cases.len(), 20);
    for case in cases {
        let replacement = ByteText::from_bytes(&bytes(&case["replacement"]));
        let result =
            Editor::substitute_filename_text(b"foo", &"o".into(), &replacement, false, false)
                .unwrap();
        assert_eq!(result.value, bytes(&case["string"]), "{case}");
    }
}
#[test]
fn native_key_packets_keep_the_buffer_finishing_rules() {
    let fixture = fixture();
    for case in fixture["literals"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case.get("buffer").is_some())
    {
        let mut editor = Editor::with_text("foo".into());
        let replacement = ByteText::from_bytes(&bytes(&case["replacement"]));
        editor
            .substitute_bytes(
                0..1,
                Some(&"o".into()),
                Some(&replacement),
                SubstituteOptions::default(),
            )
            .unwrap();
        assert_eq!(
            editor.buffer().snapshot().byte_text().to_bytes(),
            bytes(&case["buffer"]),
            "{case}"
        );
    }
}
#[test]
fn capture_values_are_normalized_instead_of_treated_as_literal_key_packets() {
    let fixture = fixture();
    let cases = fixture["captures"].as_array().unwrap();
    assert_eq!(cases.len(), 12);
    for case in cases {
        let replacement = ByteText::from_bytes(&bytes(&case["replacement"]));
        let result = Editor::substitute_filename_text(
            &bytes(&case["data"]),
            &".*".into(),
            &replacement,
            false,
            false,
        )
        .unwrap();
        assert_eq!(result.value, bytes(&case["string"]), "{case}");
    }
}
