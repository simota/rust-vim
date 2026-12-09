use crate::{Expr, Match, casefold};
use rv_core::Snapshot;

pub(super) struct LiteralSearch {
    characters: Vec<char>,
    /// Finds `characters` as one UTF-8 string.
    pub finder: memchr::memmem::Finder<'static>,
    pub ignore_case: bool,
}

// A literal-only NFA uses find_match_text, whose first step has the pattern's
// byte width. Its reported end can split a scalar or extend past the line.
impl LiteralSearch {
    pub fn new(expr: &Expr, ignore_case: bool) -> Option<Self> {
        fn append(expr: &Expr, output: &mut Vec<char>) -> Option<()> {
            match expr {
                Expr::Empty => (),
                Expr::Literal(c) if *c != '\0' && *c != '\n' => output.push(*c),
                Expr::Sequence(nodes) => {
                    for node in nodes {
                        append(node, output)?;
                    }
                }
                _ => return None,
            }
            Some(())
        }
        let mut characters = Vec::new();
        append(expr, &mut characters)?;
        (!characters.is_empty()).then(|| Self {
            finder: memchr::memmem::Finder::new(&characters.iter().collect::<String>())
                .into_owned(),
            characters,
            ignore_case,
        })
    }

    /// `limit`より後ろから始まる一致は探さない。
    pub fn find(&self, snapshot: &Snapshot, start: usize, limit: Option<usize>) -> Option<Match> {
        let first = self.characters[0];
        let mut at = start;
        while at < snapshot.len_bytes() && limit.is_none_or(|limit| at <= limit) {
            let (c, width) = if first.is_ascii() {
                scalar(snapshot, at)
            } else {
                match decoded(snapshot, at) {
                    Some(unit) => unit,
                    None => {
                        at += snapshot.raw_utf8_at(at).expect("non-scalar").1;
                        continue;
                    }
                }
            };
            // cstrchr compares ASCII regstart against bytes, not Unicode folds.
            let candidate = if !self.ignore_case {
                c == first
            } else if first.is_ascii() {
                c.is_ascii() && c.eq_ignore_ascii_case(&first)
            } else {
                casefold::fold(c) == casefold::fold(first)
            };
            if !candidate || c == '\n' {
                at += width;
                continue;
            }
            let mut end = native_advance(snapshot, at, first.len_utf8());
            let mut clipped = end.min(snapshot.len_bytes());
            for byte in at..clipped {
                let (chunk, offset) = snapshot.chunk_at_byte(byte).expect("literal byte");
                if chunk.as_bytes()[byte - offset] == b'\n' {
                    clipped = byte;
                    break;
                }
            }
            let mut matches = true;
            for &expected in &self.characters[1..] {
                if clipped < end || end >= snapshot.len_bytes() {
                    matches = false;
                    break;
                }
                let Some((actual, width)) = decoded(snapshot, end) else {
                    matches = false;
                    break;
                };
                if actual == '\n'
                    || if self.ignore_case {
                        casefold::fold(expected) != casefold::fold(actual)
                    } else {
                        expected != actual
                    }
                {
                    matches = false;
                    break;
                }
                end += width;
                clipped = end;
            }
            if matches
                && (clipped < end
                    || end >= snapshot.len_bytes()
                    || !decoded(snapshot, end).is_some_and(|(c, _)| rv_core::is_composing(c)))
            {
                return Some(Match {
                    range: at..end,
                    consumed: at..end,
                    groups: vec![Some(at..clipped)],
                });
            }
            at = native_advance(snapshot, at, first.len_utf8());
        }
        None
    }
}

fn scalar(snapshot: &Snapshot, at: usize) -> (char, usize) {
    let (chunk, offset) = snapshot.chunk_at_byte(at).expect("literal scalar");
    let local = at - offset;
    if chunk.is_char_boundary(local) {
        let c = chunk[local..].chars().next().expect("literal character");
        (c, c.len_utf8())
    } else {
        (char::from(chunk.as_bytes()[local]), 1)
    }
}

fn decoded(snapshot: &Snapshot, at: usize) -> Option<(char, usize)> {
    if let Some((value, length)) = snapshot.raw_utf8_at(at) {
        char::from_u32(value).map(|c| (c, length))
    } else {
        Some(scalar(snapshot, at))
    }
}
fn native_advance(snapshot: &Snapshot, mut at: usize, width: usize) -> usize {
    for _ in 0..width {
        at += if snapshot.raw_byte_at(at).is_some() {
            2
        } else {
            1
        };
    }
    at
}
