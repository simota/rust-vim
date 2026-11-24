use rv_engine::{Editor, FilenameCharacters, IdentifierCharacters, OptionValue};
use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
fn cases() -> Vec<serde_json::Value> {
    serde_json::from_str(include_str!("fixtures/isfname_native.json")).unwrap()
}
#[test]
fn filename_character_parser_matches_all_native_byte_classes_and_invalid_values() {
    for (index, case) in cases().iter().enumerate() {
        let value = case["value"].as_str().unwrap();
        let bytes: Vec<u8> = case["native"]["value"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_u64().unwrap() as u8)
            .collect();
        let valid = value.as_bytes() == bytes;
        let parsed = FilenameCharacters::parse(OsStr::new(value));
        assert_eq!(parsed.is_ok(), valid, "case {index}: {value:?}");
        if let Ok(table) = parsed {
            assert!(!table.contains(0));
            for n in 1..=255 {
                assert_eq!(
                    table.contains(n),
                    case["native"]["members"][(n - 1) as usize]
                        .as_i64()
                        .unwrap()
                        != 0,
                    "case {index}: {value:?}, character {n}"
                );
            }
            for (at, n) in [256, 233, 255, 160, 159, 8364, 1114111]
                .into_iter()
                .enumerate()
            {
                assert_eq!(
                    table.contains(n),
                    case["native"]["extra"][at].as_i64().unwrap() != 0,
                    "case {index}: character {n}"
                );
            }
        }
    }
}
#[test]
fn isfname_alias_is_global_and_invalid_updates_preserve_the_previous_value() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = Editor::default();
        let value = case["value"].as_str().unwrap();
        let bytes: Vec<u8> = case["native"]["value"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_u64().unwrap() as u8)
            .collect();
        let result = e.set_option("isf", OptionValue::Str(value.into()));
        assert_eq!(result.is_ok(), value.as_bytes() == bytes, "case {index}");
        let OptionValue::Str(actual) = e.option("isfname").unwrap() else {
            panic!("string option")
        };
        assert_eq!(actual.as_bytes(), bytes, "case {index}");
        assert_eq!(e.global_option("isfname"), e.option("isf"));
    }
}

#[test]
fn native_option_endpoints_select_the_expected_ascii_members() {
    for (setting, expected) in [
        (&b"\xc0\xb7"[..], &b"7"[..]),
        (b"\xc0\xac", b","),
        (b"a\xcc\x81", b"a"),
        (b"4294967393-4294967395", b"abc"),
        (b"50-4294967295", b"2"),
    ] {
        let setting = OsStr::from_bytes(setting);
        let filenames = FilenameCharacters::parse(setting).unwrap();
        let identifiers = IdentifierCharacters::parse(setting).unwrap();
        for byte in 1..=127 {
            let wanted = expected.contains(&byte);
            assert_eq!(
                filenames.contains(u32::from(byte)),
                wanted,
                "{setting:?}, {byte}"
            );
            assert_eq!(
                identifiers.contains(u32::from(byte)),
                wanted,
                "{setting:?}, {byte}"
            );
        }
    }
}
