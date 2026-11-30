use rv_core::Buffer;
use rv_regex::{CompileOptions, Regex};
use std::time::{Duration, Instant};

fn find(pattern: &str, text: String) -> Option<std::ops::Range<usize>> {
    let snapshot = Buffer::new(text).snapshot();
    Regex::compile(pattern, CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .map(|found| found.range)
}

#[test]
fn backreferences_compare_in_place_on_long_lines() {
    // Each check used to compile a pattern and scan the line from its start,
    // so a doubled-character search over a few kilobytes took seconds even
    // in release builds; the bound here only guards against that regression.
    let started = Instant::now();
    assert_eq!(find(r"\(.\)\1", "ab".repeat(5000)), None);
    assert_eq!(find(r"\c\(.\)\1", "aB".repeat(5000)), None);
    let mut doubled = "ab".repeat(5000);
    doubled.push_str("cc");
    assert_eq!(find(r"\(.\)\1", doubled.clone()), Some(10000..10002));
    assert_eq!(
        find(r"\c\(.\)\1", doubled.replace("cc", "cC")),
        Some(10000..10002)
    );
    assert!(
        started.elapsed() < Duration::from_secs(20),
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn case_folded_backreferences_keep_their_byte_length() {
    // fancy compares exactly the capture's byte length, so a fold to a
    // character with a different UTF-8 length does not match.
    assert_eq!(find(r"\c\(k\)\1", "kK".into()), Some(0..2));
    assert_eq!(find(r"\c\(k\)\1", "k\u{212a}".into()), None);
    assert_eq!(find(r"\c\(é\)\1", "éÉ".into()), Some(0..4));
    assert_eq!(find(r"\C\(é\)\1", "éÉ".into()), None);
}
