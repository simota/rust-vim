use rust_vim::fileio::glob_component_matches;
use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
#[test]
fn component_globs_match_native_character_and_dot_rules() {
    for (pattern, name, expected) in [
        ("*", "日本", true),
        ("?", "日本", false),
        ("??", "日本", true),
        ("?", "é", true),
        ("[!a]", "a", true),
        ("[!a]", "b", false),
        ("[^a]", "b", true),
        ("[a-c]", "b", true),
        (r"[a\-c]", "b", false),
        (r"[a\-c]", "-", true),
        ("*", ".hidden", false),
        ("[.]hidden", ".hidden", false),
        (r"\.hidden", ".hidden", true),
        ("[", "[", true),
        (r"star\*", "star*", true),
    ] {
        assert_eq!(
            glob_component_matches(OsStr::new(pattern), OsStr::new(name)).unwrap(),
            expected,
            "{pattern} {name}"
        );
    }
    assert!(glob_component_matches(OsStr::new("**"), OsStr::new("x")).is_err());
    assert!(glob_component_matches(OsStr::new("{a,b}"), OsStr::new("a")).is_err());
}
#[test]
fn raw_bytes_are_distinct_from_unicode_in_globs() {
    assert!(
        glob_component_matches(OsStr::from_bytes(b"\xff"), OsStr::from_bytes(b"\xff")).unwrap()
    );
    assert!(!glob_component_matches(OsStr::new("ÿ"), OsStr::from_bytes(b"\xff")).unwrap());
    assert!(glob_component_matches(OsStr::new("?"), OsStr::from_bytes(b"\xff")).unwrap());
}
