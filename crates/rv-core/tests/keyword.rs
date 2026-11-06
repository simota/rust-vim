use rv_core::KeywordSet;

#[test]
fn keyword_lists_apply_ranges_exclusions_and_reinclusions_in_order() {
    let set = KeywordSet::parse("@,48-57,_,^a-z,b,#").unwrap();
    assert!(set.contains('A'));
    assert!(!set.contains('a'));
    assert!(set.contains('b'));
    assert!(set.contains('9'));
    assert!(set.contains('_'));
    assert!(set.contains('#'));
    assert!(set.contains('µ'));
    assert!(!set.contains('ª'));
    assert!(!set.contains('º'));
}

#[test]
fn punctuation_characters_are_parsed_without_splitting_literal_commas() {
    for value in [",", "a,,", ",,a", "44", "44-44"] {
        assert!(KeywordSet::parse(value).unwrap().contains(','), "{value}");
    }
    assert!(KeywordSet::parse("^").unwrap().contains('^'));
    assert!(!KeywordSet::parse("^,").unwrap().contains(','));
    assert!(KeywordSet::parse("-").unwrap().contains('-'));
    assert!(KeywordSet::parse("@-@").unwrap().contains('@'));
    assert!(!KeywordSet::parse("@-@").unwrap().contains('a'));
    assert!(KeywordSet::parse("97, b").unwrap().contains('b'));
}

#[test]
fn invalid_lists_are_rejected_at_the_item_boundary() {
    for value in [
        "0",
        "256",
        "a-",
        "z-a",
        "1-256",
        "1-0",
        "a,",
        ",,",
        "a, ",
        "日本",
        "-1",
        "1a",
        "a-b-c",
        "999999999999999999999999",
    ] {
        assert!(KeywordSet::parse(value).is_err(), "{value}");
    }
    assert_eq!(KeywordSet::parse("a,256").unwrap_err().offset, 2);
    assert_eq!(KeywordSet::parse("é,日").unwrap_err().offset, 3);
}

#[test]
fn unicode_classes_are_fixed_and_blank_class_is_independent_of_keyword_membership() {
    let empty = KeywordSet::parse("").unwrap();
    assert!(!empty.contains('a'));
    assert!(empty.contains('漢'));
    assert!(empty.contains('😀'));
    assert!(!empty.contains('。'));
    assert_ne!(empty.class('漢'), empty.class('あ'));
    let all = KeywordSet::parse("1-255").unwrap();
    assert!(all.contains(' '));
    assert_eq!(all.class(' '), 0);
    assert_eq!(all.class('\t'), 0);
    assert_eq!(all.class('\u{a0}'), 0);
    assert_eq!(all.class('#'), 2);
    assert_eq!(empty.class('#'), 1);
    assert_eq!(std::mem::size_of::<KeywordSet>(), 32);
    for code in 0..=255 {
        let c = char::from_u32(code).unwrap();
        assert_eq!(KeywordSet::default().class(c), rv_core::word_class(c));
    }
}
