use std::iter::Peekable;

fn class_end(chars: &mut Peekable<impl Iterator<Item = (usize, char)>>) {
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
    chars: impl Iterator<Item = (usize, char)>,
    is_delimiter: impl Fn(usize, char) -> bool,
    unquote_question: bool,
    mut magic: bool,
) -> (Option<usize>, Vec<usize>, char) {
    let mut chars = chars.peekable();
    let mut final_magic = 'm';
    let mut removed = Vec::new();
    while let Some((at, c)) = chars.next() {
        if is_delimiter(at, c) {
            return (Some(at), removed, final_magic);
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
        query.char_indices(),
        |_, c| c == if forward { '/' } else { '?' },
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

pub(super) fn has_uppercase_pattern(pattern: &str, magic: bool) -> bool {
    let very_magic = scan(pattern.char_indices(), |_, _| false, false, magic).2 == 'v';
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        if c == '\\' && !very_magic {
            if matches!(chars.next(), Some('_' | '%')) {
                chars.next();
            }
        } else if very_magic && matches!(c, '_' | '%') {
            chars.next();
        } else if c.is_uppercase() {
            return true;
        }
    }
    false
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
    scan(
        text.char_indices().skip_while(|(at, _)| *at < start),
        |_, c| c == delimiter,
        false,
        magic,
    )
    .0
    .map(|at| at + delimiter.len_utf8())
}

/// Returns the native byte offset of a delimiter tested at each character start.
pub fn search_pattern_byte_delimiter(
    text: &rv_core::ByteText,
    delimiter: u8,
    magic: bool,
) -> Option<usize> {
    scan(
        native_pattern_units(text),
        |at, c| first_byte(text, at, c) == delimiter,
        false,
        magic,
    )
    .0
    .map(|at| text.native_offset(at))
}

pub fn replacement_byte_delimiter(text: &rv_core::ByteText, delimiter: u8) -> Option<usize> {
    let mut at = 0;
    while let Some(c) = text.as_str()[at..].chars().next() {
        if first_byte(text, at, c) == delimiter {
            return Some(text.native_offset(at));
        }
        if c == '\\' && at + 1 < text.len() {
            at += 1;
        }
        at = crate::substitute::native_string_step(text, at).expect("nonempty character");
    }
    None
}

fn first_byte(text: &rv_core::ByteText, at: usize, c: char) -> u8 {
    text.raw_byte_at(at)
        .unwrap_or_else(|| c.encode_utf8(&mut [0; 4]).as_bytes()[0])
}

fn native_pattern_units(text: &rv_core::ByteText) -> impl Iterator<Item = (usize, char)> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let c = text.as_str()[at..].chars().next()?;
        let start = at;
        at = if matches!(c, '\\' | '[') {
            at + 1
        } else {
            crate::substitute::native_string_step(text, at).expect("nonempty character")
        };
        Some((start, c))
    })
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
    for at in scan(pattern.as_str().char_indices(), |_, _| false, true, magic).1 {
        output.push_text(&pattern.slice(start..at));
        start = at + 1;
    }
    output.push_text(&pattern.slice(start..pattern.len()));
    output
}
