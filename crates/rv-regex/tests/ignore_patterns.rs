use rv_core::Buffer;
use rv_regex::{CompileOptions, Regex};
type Case = (
    &'static str,
    &'static str,
    Option<(usize, usize)>,
    Option<&'static str>,
);
const CASES: &[Case] = include!("fixtures/ignore_patterns.rs");
#[test]
fn unknown_posix_collection_spellings_match_native_literal_sets() {
    assert_eq!(CASES.len(), 25);
    for &(pattern, text, expected, error) in CASES.iter().filter(|case| case.3.is_none()) {
        assert_eq!(error, None);
        let regex = Regex::compile_string(pattern, CompileOptions::default()).unwrap();
        assert_eq!(
            regex
                .find(&Buffer::new(text.into()).snapshot(), 0, None)
                .unwrap()
                .map(|found| (found.range.start, found.range.end)),
            expected,
            "{pattern}: {text:?}"
        );
    }
}
#[test]
fn unmatched_closer_retains_the_native_diagnostic() {
    for &(pattern, _, _, expected) in CASES.iter().filter(|case| case.3.is_some()) {
        let error = Regex::compile_string(pattern, CompileOptions::default())
            .err()
            .unwrap();
        assert_eq!(error.native_message(), expected);
    }
}
