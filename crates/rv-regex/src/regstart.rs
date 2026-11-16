use crate::Expr;

#[derive(Clone, Copy)]
enum Part<'a> {
    Expr(&'a Expr),
    Repeat(&'a Expr, u32, Option<u32>),
}

// These states are skipped by nfa_get_regstart without entering a split.
fn transparent(expr: &Expr) -> bool {
    match expr {
        Expr::StartLine
        | Expr::WordStart
        | Expr::WordEnd
        | Expr::StartMatch
        | Expr::EndMatch
        | Expr::Visual => true,
        Expr::Sequence(nodes) => nodes.iter().all(transparent),
        Expr::Repeat {
            expr,
            min,
            max: Some(max),
            ..
        } => *min > 0 && min == max && transparent(expr),
        _ => false,
    }
}

fn first(mut tail: Vec<Part<'_>>, depth: usize) -> Option<rv_core::NativeCodepoint> {
    if depth > 4 {
        return None;
    }
    while let Some(part) = tail.pop() {
        match part {
            Part::Expr(Expr::Literal(c)) => return Some((*c).into()),
            Part::Expr(Expr::NativeAtom {
                value, marks: None, ..
            }) => return Some(*value),
            Part::Expr(expr) if transparent(expr) => {}
            Part::Expr(Expr::Sequence(nodes)) => {
                tail.extend(nodes.iter().rev().map(Part::Expr));
            }
            Part::Expr(Expr::Group { expr, .. }) => {
                // Native skips the opening state, but stops at its closing state.
                tail.clear();
                tail.push(Part::Expr(expr));
            }
            Part::Expr(Expr::Alternative(nodes)) => {
                let mut common = None;
                for (i, node) in nodes.iter().enumerate() {
                    let branches = (nodes.len() - 1).min(nodes.len() - i);
                    let mut branch = tail.clone();
                    branch.push(Part::Expr(node));
                    let c = first(branch, depth + branches)?;
                    if common.is_some_and(|previous| previous != c) {
                        return None;
                    }
                    common = Some(c);
                }
                return common;
            }
            Part::Expr(Expr::Repeat { max: Some(0), .. }) => return None,
            Part::Expr(Expr::Repeat { expr, min, max, .. }) => {
                tail.push(Part::Repeat(expr, *min, *max));
            }
            Part::Repeat(_, _, Some(0)) => {}
            Part::Repeat(expr, min, max) if min > 0 => {
                if transparent(expr) {
                    tail.push(Part::Repeat(expr, 0, max.map(|max| max - min)));
                } else {
                    tail.push(Part::Repeat(expr, min - 1, max.map(|max| max - 1)));
                    tail.push(Part::Expr(expr));
                }
            }
            Part::Repeat(expr, _, max) => {
                // Optional copies are splits; unbounded copies loop through this split.
                let mut branch = tail.clone();
                branch.push(Part::Repeat(expr, 0, max.map(|max| max - 1)));
                branch.push(Part::Expr(expr));
                if let Some(max) = max {
                    tail.push(Part::Repeat(expr, 0, Some(max - 1)));
                }
                let taken = first(branch, depth + 1)?;
                return (first(tail, depth + 1)? == taken).then_some(taken);
            }
            Part::Expr(_) => return None,
        }
    }
    None
}

pub(super) fn hint(expr: &Expr, ignore_case: bool) -> Option<char> {
    if !ignore_case {
        return None;
    }
    let c = first(vec![Part::Expr(expr)], 0)?.as_char()?;
    // Only ASCII folds with non-ASCII members differ between cstrchr and NFA
    // scalar comparison. All other starting characters need no extra condition.
    (c.is_ascii_alphabetic() && crate::casefold::has_non_ascii_equivalent(c)).then_some(c)
}

pub(super) fn native_hint(expr: &Expr) -> Option<rv_core::NativeCodepoint> {
    first(vec![Part::Expr(expr)], 0).filter(|c| c.value() != 10 && c.value() != 0)
}
