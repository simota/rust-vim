use crate::{Expr, Match, casefold};
use rv_core::Snapshot;

pub(super) struct LiteralSearch {
    characters: Vec<char>,
}

// A literal-only NFA uses find_match_text, whose first step has the pattern's
// byte width. Its reported end can split a scalar or extend past the line.
impl LiteralSearch {
    pub fn new(expr: &Expr) -> Option<Self> {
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
        (!characters.is_empty()).then_some(Self { characters })
    }

    pub fn find(&self, snapshot: &Snapshot, start: usize) -> Option<Match> {
        let first = self.characters[0];
        let mut at = start;
        while at < snapshot.len_bytes() {
            let (c, width) = scalar(snapshot, at);
            // cstrchr compares ASCII regstart against bytes, not Unicode folds.
            let candidate = if first.is_ascii() {
                c.is_ascii() && c.eq_ignore_ascii_case(&first)
            } else {
                casefold::fold(c) == casefold::fold(first)
            };
            if !candidate || c == '\n' {
                at += width;
                continue;
            }
            let mut end = at + first.len_utf8();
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
                let (actual, width) = snapshot
                    .overlong_ascii_at(end)
                    .map(|value| (char::from(value), 4))
                    .unwrap_or_else(|| scalar(snapshot, end));
                if actual == '\n' || casefold::fold(expected) != casefold::fold(actual) {
                    matches = false;
                    break;
                }
                end += width;
                clipped = end;
            }
            if matches
                && (clipped < end
                    || end >= snapshot.len_bytes()
                    || !rv_core::is_composing(scalar(snapshot, end).0))
            {
                return Some(Match {
                    range: at..end,
                    consumed: at..end,
                    groups: vec![Some(at..clipped)],
                });
            }
            at += first.len_utf8();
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
