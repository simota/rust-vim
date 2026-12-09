//! `Regex::find_in_line` answers from one line's text what `Regex::find`
//! answers from the whole snapshot, or says it cannot.
use proptest::prelude::*;
use rv_regex::{CompileOptions, LineFind, Regex};

const PIECES: &[&str] = &[
    "a",
    "b",
    "A",
    "é",
    "x",
    ".",
    "[ab]",
    "[^a]",
    "a*",
    r"\(a\|b\)",
    r"\zs",
    r"\ze",
    "^",
    "$",
    r"\s",
    r"x\+",
    r"a\{2}",
    r"\<",
    r"\>",
    "\u{301}",
    r"\_.",
    r"\n",
    r"\%V",
    r"\(a\)\1",
    "~",
    r"\c",
    r"\C",
    r"a\@=",
    "[[:upper:]]",
    r"\d",
    r"\w\+",
    "k",
    "s",
    "K",
    "ſ",
    "\u{212a}",
    "ß",
];
const TEXT: &[&str] = &[
    "a", "b", "A", "é", "e\u{301}", " ", "x", "\t", "ab", "\n", "\n", "k", "K", "\u{212a}", "s",
    "S", "ſ", "ß", "É",
];

fn snapshot(text: &str) -> rv_core::Snapshot {
    rv_core::Buffer::with_empty_buffer(rv_core::ByteText::from(text), false).snapshot()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 3000, failure_persistence: None, ..ProptestConfig::default() })]
    #[test]
    fn line_answers_agree_with_snapshot_search(
        pattern in prop::collection::vec(prop::sample::select(PIECES), 1..5),
        text in prop::collection::vec(prop::sample::select(TEXT), 0..30),
        ignore_case in any::<bool>(),
        smart_case in any::<bool>(),
        magic in any::<bool>(),
    ) {
        let pattern = pattern.concat();
        let text = text.concat();
        let Ok(regex) = Regex::compile(&pattern, CompileOptions {
            ignore_case, smart_case, magic, ..Default::default()
        }) else {
            return Ok(());
        };
        let snapshot = snapshot(&text);
        let mut reader = snapshot.line_reader();
        for index in 0..snapshot.line_count() {
            let (start, line) = reader.line(index).unwrap();
            for at in (0..line.len()).filter(|&at| line.is_char_boundary(at)) {
                let expected = regex.find(&snapshot, start + at, None);
                let found = regex.find_in_line(&snapshot, start, line, at);
                let decided = match &found {
                    LineFind::Found(_) => Some(true),
                    LineFind::NotInLine => Some(false),
                    LineFind::Unknown => None,
                };
                prop_assert_eq!(regex.matches_in_line(&snapshot, line, at), decided);
                match found {
                    LineFind::Unknown => {}
                    LineFind::Found(found) => {
                        prop_assert_eq!(Ok(Some(found)), expected, "{:?} in {:?} at {}", pattern, text, start + at);
                    }
                    LineFind::NotInLine => {
                        let expected = expected.unwrap();
                        prop_assert!(
                            expected.as_ref().is_none_or(|found| found.consumed.start > start + line.len() - 1),
                            "{:?} in {:?} at {}: {:?}", pattern, text, start + at, expected
                        );
                    }
                }
            }
        }
    }
}

/// Plain patterns over plain lines are decided from the line.
#[test]
fn common_patterns_are_decided_from_the_line() {
    let text = "abc ABC\nxyz\n";
    let snapshot = snapshot(text);
    for pattern in ["ABC", "a", "[ab]c", r"\(a\)b", "x.z", "^x", "c$", "q"] {
        let regex = Regex::compile(pattern, CompileOptions::default()).unwrap();
        let mut reader = snapshot.line_reader();
        for index in 0..2 {
            let (start, line) = reader.line(index).unwrap();
            assert_ne!(
                regex.find_in_line(&snapshot, start, line, 0),
                LineFind::Unknown,
                "{pattern} on {line:?}"
            );
        }
    }
}
