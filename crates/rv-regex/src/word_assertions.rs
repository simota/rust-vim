use rv_core::KeywordSet;
use std::{collections::BTreeMap, sync::LazyLock};
type Classes = BTreeMap<u32, Vec<(u32, u32)>>;
static UNICODE: LazyLock<Classes> = LazyLock::new(|| {
    let mut classes = BTreeMap::<u32, Vec<(u32, u32)>>::new();
    for code in 256..=0x10ffff {
        let Some(c) = char::from_u32(code) else {
            continue;
        };
        let class = rv_core::word_class(c);
        if class <= 1 {
            continue;
        }
        let ranges = classes.entry(class).or_default();
        if let Some((_, end)) = ranges.last_mut()
            && *end + 1 == code
        {
            *end = code;
        } else {
            ranges.push((code, code));
        }
    }
    classes
});
static COMPOSING: LazyLock<String> = LazyLock::new(|| {
    let mut ranges = Vec::new();
    for code in 0..=0x10ffff {
        if char::from_u32(code).is_some_and(rv_core::is_composing) {
            if let Some((_, end)) = ranges.last_mut()
                && *end + 1 == code
            {
                *end = code;
            } else {
                ranges.push((code, code));
            }
        }
    }
    character_class(&ranges)
});
pub(super) fn composing_class() -> &'static str {
    &COMPOSING
}
fn character_class(ranges: &[(u32, u32)]) -> String {
    let mut class = String::from("[");
    for &(start, end) in ranges {
        class.push_str(&format!(r"\x{{{start:x}}}"));
        if start != end {
            class.push_str(&format!(r"-\x{{{end:x}}}"));
        }
    }
    class.push(']');
    class
}
pub(super) struct WordAssertions {
    pub start: String,
    pub end: String,
}
impl WordAssertions {
    pub fn new(keyword: KeywordSet) -> Self {
        let mut classes = UNICODE.clone();
        let latin = classes.entry(2).or_default();
        for code in 1..=255 {
            if keyword.class(char::from_u32(code).expect("Latin1")) == 2 {
                latin.push((code, code));
            }
        }
        let mut starts = Vec::new();
        let mut ends = Vec::new();
        for ranges in classes.values() {
            if ranges.is_empty() {
                continue;
            }
            let class = character_class(ranges);
            let composing = &*COMPOSING;
            let previous = format!(r"(?:[{class}--{composing}]|\A{class}){composing}*");
            let position = format!(r"(?:(?<=\A)|(?!{composing}))");
            starts.push(format!("{position}(?<!{previous})(?={class})"));
            ends.push(format!("{position}(?<={previous})(?!{class})"));
        }
        Self {
            start: format!("(?-i:(?:{}))", starts.join("|")),
            end: format!("(?-i:(?:{}))", ends.join("|")),
        }
    }
}
