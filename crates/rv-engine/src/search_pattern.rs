use std::{iter::Peekable, str::CharIndices};

fn class_end(chars: &mut Peekable<CharIndices<'_>>) {
    if chars.peek().is_some_and(|(_, c)| *c == '^') {
        chars.next();
    }
    if chars.peek().is_some_and(|(_, c)| matches!(c, ']' | '-')) {
        chars.next();
    }
    while let Some((_, c)) = chars.next() {
        match c {
            ']' => break,
            '\\' => {
                chars.next();
            }
            '-' => {
                if chars.peek().is_some_and(|(_, c)| *c != ']') {
                    chars.next();
                }
            }
            '[' if chars
                .peek()
                .is_some_and(|(_, c)| matches!(c, ':' | '.' | '=')) =>
            {
                let (_, closing) = chars.next().expect("class marker");
                while let Some((_, c)) = chars.next() {
                    if c == closing && chars.peek().is_some_and(|(_, c)| *c == ']') {
                        chars.next();
                        break;
                    }
                }
            }
            _ => {}
        }
    }
}

// Native skip_regexp_exと同じく、区切りの走査ではv/Vによる集合の有効性を追う。
fn scan(
    text: &str,
    start: usize,
    delimiter: Option<char>,
    unquote_question: bool,
    mut magic: bool,
) -> (Option<usize>, Vec<usize>, char) {
    let mut chars = text.char_indices().peekable();
    while chars.peek().is_some_and(|(at, _)| *at < start) {
        chars.next();
    }
    let mut final_magic = 'm';
    let mut removed = Vec::new();
    while let Some((at, c)) = chars.next() {
        if Some(c) == delimiter {
            return (Some(at + c.len_utf8()), removed, final_magic);
        }
        if c == '[' && magic {
            class_end(&mut chars);
        } else if c == '\\' {
            if let Some((_, next)) = chars.next() {
                if next == '?' && unquote_question {
                    removed.push(at);
                }
                if matches!(next, 'v' | 'V') {
                    final_magic = next;
                }
                if next == '[' && !magic {
                    class_end(&mut chars);
                } else if next == 'v' {
                    magic = true;
                } else if next == 'V' {
                    magic = false;
                }
            }
        } else if c == '\u{16}' {
            chars.next();
        }
    }
    (None, removed, final_magic)
}
pub(super) fn suppress_preview_highlights(query: &str, forward: bool, magic: bool) -> bool {
    let magic = scan(
        query,
        0,
        Some(if forward { '/' } else { '?' }),
        false,
        magic,
    )
    .2;
    let mut tail = query;
    while tail.len() >= 2 {
        let bytes = tail.as_bytes();
        if bytes[bytes.len() - 2] != b'\\' || !b"mMvVcCZ".contains(&bytes[bytes.len() - 1]) {
            break;
        }
        tail = &tail[..tail.len() - 2];
    }
    tail.is_empty()
        || (magic == 'm' && tail.ends_with(r"\|"))
        || (magic == 'v'
            && tail.len() > 1
            && tail.ends_with('|')
            && tail.as_bytes()[tail.len() - 2] != b'\\')
}
pub fn search_pattern_end(text: &str, start: usize, delimiter: char) -> Option<usize> {
    search_pattern_end_with_magic(text, start, delimiter, true)
}
pub fn search_pattern_end_with_magic(
    text: &str,
    start: usize,
    delimiter: char,
    magic: bool,
) -> Option<usize> {
    scan(text, start, Some(delimiter), false, magic).0
}
pub fn normalize_search_pattern(pattern: &str, forward: bool) -> String {
    if forward {
        pattern.to_owned()
    } else {
        normalize_search_pattern_text(&pattern.into(), false)
            .as_str()
            .to_owned()
    }
}
pub fn normalize_search_pattern_text(
    pattern: &rv_core::ByteText,
    forward: bool,
) -> rv_core::ByteText {
    normalize_search_pattern_text_with_magic(pattern, forward, true)
}
pub fn normalize_search_pattern_text_with_magic(
    pattern: &rv_core::ByteText,
    forward: bool,
    magic: bool,
) -> rv_core::ByteText {
    if forward {
        return pattern.clone();
    }
    let mut output = rv_core::ByteText::default();
    let mut start = 0;
    for at in scan(pattern.as_str(), 0, None, true, magic).1 {
        output.push_text(&pattern.slice(start..at));
        start = at + 1;
    }
    output.push_text(&pattern.slice(start..pattern.len()));
    output
}
