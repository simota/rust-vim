use rv_core::{ByteText, Pos};
use rv_engine::{Editor, RegisterName, SubstituteOptions};
use serde_json::Value;

fn bytes(value: &Value) -> Vec<u8> {
    serde_json::from_value(value.clone()).unwrap()
}
fn cases() -> Vec<Value> {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/native_replacements.json")).unwrap();
    assert_eq!(fixture["cases"].as_array().unwrap().len(), 252);
    fixture["cases"].as_array().unwrap().clone()
}
fn check(case: &Value, typed: bool) {
    let mut editor = Editor::with_text("x y".into());
    let pattern = ByteText::from_bytes(&bytes(&case["pattern"]));
    let replacement = ByteText::from_bytes(&bytes(&case["replacement"]));
    let options = SubstituteOptions {
        global: case["mode"] == "capture",
        ..Default::default()
    };
    if typed {
        editor.substitute_bytes(0..1, Some(&pattern), Some(&replacement), options)
    } else {
        editor.substitute_text(0..1, Some(&pattern), Some(replacement.as_str()), options)
    }
    .unwrap();
    if case["mode"] == "history" {
        let line = editor.cursor().0;
        editor
            .substitute_text(
                line..line + 1,
                Some(&ByteText::from("y")),
                Some("~"),
                SubstituteOptions::default(),
            )
            .unwrap();
    }
    assert_eq!(
        editor.buffer().snapshot().byte_text().to_bytes(),
        bytes(&case["expected"]),
        "{} {} buffer",
        case["name"],
        case["mode"]
    );
    let (line, byte) = editor.cursor();
    let column = editor
        .buffer()
        .native_byte_column(Pos { line, byte })
        .unwrap();
    assert_eq!(
        serde_json::json!([line + 1, column + 1]),
        case["cursor"],
        "{} {} cursor",
        case["name"],
        case["mode"]
    );
    assert_eq!(
        editor
            .register(RegisterName::new('/').unwrap())
            .unwrap()
            .text
            .to_bytes(),
        bytes(&case["register"]),
        "{} {} register",
        case["name"],
        case["mode"]
    );
}
#[test]
fn native_replacement_bytes_match_the_fixed_native_buffer_cursor_and_register() {
    for case in cases() {
        check(&case, true);
    }
}
#[test]
fn utf8_replacements_keep_the_existing_string_entry() {
    let cases: Vec<_> = cases()
        .into_iter()
        .filter(|case| !ByteText::from_bytes(&bytes(&case["replacement"])).has_raw_bytes())
        .collect();
    assert_eq!(cases.len(), 14);
    for case in cases {
        check(&case, false);
    }
}
