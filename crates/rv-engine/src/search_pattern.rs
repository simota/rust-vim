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
) -> (Option<usize>, String) {
    let mut chars = text.char_indices().peekable();
    while chars.peek().is_some_and(|(at, _)| *at < start) {
        chars.next();
    }
    let mut magic = true;
    let mut output = String::new();
    while let Some((at, c)) = chars.next() {
        if Some(c) == delimiter {
            return (Some(at + c.len_utf8()), output);
        }
        output.push(c);
        if c == '[' && magic {
            class_end(&mut chars);
            let end = chars.peek().map_or(text.len(), |(at, _)| *at);
            output.push_str(&text[at + c.len_utf8()..end]);
        } else if c == '\\' {
            if let Some((next_at, next)) = chars.next() {
                if next == '?' && unquote_question {
                    output.pop();
                }
                output.push(next);
                if next == '[' && !magic {
                    class_end(&mut chars);
                    let end = chars.peek().map_or(text.len(), |(at, _)| *at);
                    output.push_str(&text[next_at + next.len_utf8()..end]);
                } else if next == 'v' {
                    magic = true;
                } else if next == 'V' {
                    magic = false;
                }
            }
        } else if c == '\u{16}'
            && let Some((_, next)) = chars.next()
        {
            output.push(next);
        }
    }
    (None, output)
}
pub fn search_pattern_end(text: &str, start: usize, delimiter: char) -> Option<usize> {
    scan(text, start, Some(delimiter), false).0
}
pub fn normalize_search_pattern(pattern: &str, forward: bool) -> String {
    if forward {
        pattern.to_owned()
    } else {
        scan(pattern, 0, None, true).1
    }
}
