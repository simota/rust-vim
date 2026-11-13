use rv_engine::{Editor, OptionValue};
use std::os::unix::ffi::OsStrExt;

#[test]
fn isident_alias_is_global_and_invalid_updates_preserve_the_previous_value() {
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/isident_native.json")).unwrap();
    assert_eq!(cases.len(), 62);
    for (index, case) in cases.iter().enumerate() {
        let mut e = Editor::default();
        assert_eq!(
            e.option("isident"),
            Some(&OptionValue::Str("@,48-57,_,192-255".into()))
        );
        let value = case["value"].as_str().unwrap();
        let bytes: Vec<u8> = serde_json::from_value(case["native"]["value"].clone()).unwrap();
        let result = e.set_option("isi", OptionValue::Str(value.into()));
        assert_eq!(result.is_ok(), value.as_bytes() == bytes, "case {index}");
        let OptionValue::Str(actual) = e.option("isident").unwrap() else {
            panic!("string option")
        };
        assert_eq!(actual.as_bytes(), bytes, "case {index}");
        assert_eq!(e.global_option("isident"), e.option("isi"));
    }
}

#[test]
fn identifier_character_parser_matches_all_native_byte_classes_and_invalid_values() {
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/isident_native.json")).unwrap();
    for (index, case) in cases.iter().enumerate() {
        let value = case["value"].as_str().unwrap();
        let expected: Vec<u8> = serde_json::from_value(case["native"]["value"].clone()).unwrap();
        let parsed = rv_engine::IdentifierCharacters::parse(std::ffi::OsStr::new(value));
        assert_eq!(parsed.is_ok(), value.as_bytes() == expected, "case {index}");
        if let Ok(table) = parsed {
            assert!(!table.contains(0));
            for n in 1..=255 {
                assert_eq!(
                    table.contains(n),
                    case["native"]["members"][(n - 1) as usize]
                        .as_i64()
                        .unwrap()
                        != 0,
                    "case {index} character {n}"
                );
            }
            for (at, n) in [256, 233, 255, 160, 159, 8364, 1114111]
                .into_iter()
                .enumerate()
            {
                assert_eq!(
                    table.contains(n),
                    case["native"]["extra"][at].as_i64().unwrap() != 0,
                    "case {index} extra {n}"
                );
            }
        }
    }
}
