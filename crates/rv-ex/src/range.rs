use crate::{AddressBase, RangeSpec, Separator};

/// Exの1始まりの行番号。0の許可と既定範囲は各コマンドが判断する。
/// `first`/`last`は範囲の両端で、`current`はsemicolonが残した現在行。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedRange {
    pub first: usize,
    pub last: usize,
    pub current: usize,
}

/// markと検索は呼出元で解決する。semicolonによる現在行の変更も返す。
///
/// `current`は1始まりの現在行、`line_count`はバッファの行数（Exの`$`）。
pub fn resolve_range(
    range: &RangeSpec<'_>,
    current: usize,
    line_count: usize,
    mut lookup: impl FnMut(&AddressBase<'_>, usize) -> Result<usize, String>,
) -> Result<ResolvedRange, String> {
    let mut current = current;
    resolve_range_addresses(range, &mut current, line_count, |address, current| {
        lookup(&address.base, current)
    })
}
pub(super) fn resolve_jump_addresses(
    range: &RangeSpec<'_>,
    current: &mut i64,
    line_count: usize,
    lookup: impl FnMut(&crate::Address<'_>, i64) -> Result<usize, String>,
) -> Result<ResolvedRange, String> {
    resolve_context_addresses(range, current, line_count, false, lookup)
}
pub(super) fn resolve_context_addresses(
    range: &RangeSpec<'_>,
    current: &mut i64,
    line_count: usize,
    strict: bool,
    lookup: impl FnMut(&crate::Address<'_>, i64) -> Result<usize, String>,
) -> Result<ResolvedRange, String> {
    resolve_context_addresses_impl(range, current, line_count, strict, false, lookup)
}
pub(super) fn resolve_validation_addresses(
    range: &RangeSpec<'_>,
    current: &mut i64,
    line_count: usize,
    lookup: impl FnMut(&crate::Address<'_>, i64) -> Result<usize, String>,
) -> Result<ResolvedRange, String> {
    resolve_context_addresses_impl(range, current, line_count, false, true, lookup)
}
/// `strict`でない経路（行への移動と事前検証）は範囲の終端だけを使うため、
/// 結果の`first`も終端へ揃える。`line_count`はバッファの行数。
fn resolve_context_addresses_impl(
    range: &RangeSpec<'_>,
    current: &mut i64,
    line_count: usize,
    strict: bool,
    allow_negative: bool,
    lookup: impl FnMut(&crate::Address<'_>, i64) -> Result<usize, String>,
) -> Result<ResolvedRange, String> {
    let EvaluatedRange {
        first,
        last: destination,
    } = evaluate_range_addresses(range, current, line_count, lookup)?;
    if strict
        && (first < 0
            || first > destination
            || first > line_count as i64
            || destination > line_count as i64)
    {
        return Err("E16: Invalid range".into());
    }
    if destination < 0 && !allow_negative {
        return Err("E16: Invalid range".into());
    }
    let destination = (destination.max(0) as usize).min(line_count);
    Ok(ResolvedRange {
        first: if strict { first as usize } else { destination },
        last: destination,
        current: (*current).max(0) as usize,
    })
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct EvaluatedRange {
    pub first: i64,
    pub last: i64,
}

pub(super) fn evaluate_range_addresses(
    range: &RangeSpec<'_>,
    current: &mut i64,
    line_count: usize,
    mut lookup: impl FnMut(&crate::Address<'_>, i64) -> Result<usize, String>,
) -> Result<EvaluatedRange, String> {
    let mut context = *current;
    let mut first = context;
    let mut destination = context;
    match range {
        RangeSpec::Default => {}
        RangeSpec::Whole => {
            first = 1;
            destination = line_count as i64;
        }
        RangeSpec::Addresses {
            addresses,
            separators,
        } => {
            for (index, address) in addresses.iter().enumerate() {
                if index > 0 && separators[index - 1] == Separator::Semicolon {
                    context = destination.min(line_count as i64);
                    *current = context;
                }
                let previous = destination;
                let base = match &address.base {
                    AddressBase::Current => context,
                    AddressBase::Last => line_count as i64,
                    // Native getdigits saturates at LONG_MAX, also the no-address sentinel.
                    AddressBase::Line(line) if *line >= i64::MAX as u64 => context,
                    AddressBase::Line(line) => *line as i64,
                    _ => lookup(address, context)? as i64,
                };
                destination = if let Some(initial) = address.search_offset {
                    let found = base.saturating_add(initial).clamp(1, line_count as i64);
                    found.saturating_add(address.offset.saturating_sub(initial))
                } else {
                    // Vim's signed LONG_MAX-lnum check also rejects positive offsets
                    // from a negative semicolon context on the reference Linux build.
                    if address.offset > 0 && address.offset >= i64::MAX.wrapping_sub(base) {
                        return Err("E1247: Line number out of range".into());
                    }
                    base.saturating_add(address.offset)
                };
                first = if index == 0 { destination } else { previous };
            }
        }
    }
    Ok(EvaluatedRange {
        first,
        last: destination,
    })
}

pub(super) fn resolve_range_addresses(
    range: &RangeSpec<'_>,
    current: &mut usize,
    line_count: usize,
    mut lookup: impl FnMut(&crate::Address<'_>, usize) -> Result<usize, String>,
) -> Result<ResolvedRange, String> {
    let mut result = ResolvedRange {
        first: *current,
        last: *current,
        current: *current,
    };
    match range {
        RangeSpec::Default => {}
        RangeSpec::Whole => {
            result.first = 1;
            result.last = line_count;
        }
        RangeSpec::Addresses {
            addresses,
            separators,
        } => {
            for (index, address) in addresses.iter().enumerate() {
                if index > 0 && separators[index - 1] == Separator::Semicolon {
                    result.current = result.last;
                    *current = result.current;
                }
                let base = match &address.base {
                    AddressBase::Current => result.current as i128,
                    AddressBase::Last => line_count as i128,
                    AddressBase::Line(line) => i128::from(*line),
                    _ => lookup(address, result.current)? as i128,
                };
                let line = if let Some(initial) = address.search_offset {
                    (base + i128::from(initial)).clamp(1, line_count as i128)
                        + i128::from(address.offset)
                        - i128::from(initial)
                } else {
                    base + i128::from(address.offset)
                };
                if line < 0 || line > line_count as i128 {
                    return Err(crate::LINE_OUT_OF_RANGE.into());
                }
                result.first = if index == 0 {
                    line as usize
                } else {
                    result.last
                };
                result.last = line as usize;
            }
            if result.first > result.last {
                return Err(crate::BACKWARDS_RANGE.into());
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evaluation_keeps_reversed_endpoints_before_validation() {
        let commands = crate::parse_line("3,1delete").unwrap();
        let mut current = 1;
        assert_eq!(
            evaluate_range_addresses(&commands[0].range, &mut current, 3, |_, _| unreachable!())
                .unwrap(),
            EvaluatedRange { first: 3, last: 1 }
        );
        assert_eq!(
            resolve_context_addresses(
                &commands[0].range,
                &mut current,
                3,
                true,
                |_, _| unreachable!()
            ),
            Err("E16: Invalid range".into())
        );
    }
    #[test]
    fn evaluation_finishes_lookup_after_an_oversized_semicolon_address() {
        let commands = crate::parse_line("99;/last/delete").unwrap();
        let mut current = 1;
        let mut origins = Vec::new();
        let range = evaluate_range_addresses(&commands[0].range, &mut current, 3, |_, origin| {
            origins.push(origin);
            Ok(1)
        })
        .unwrap();
        assert_eq!(range, EvaluatedRange { first: 99, last: 1 });
        assert_eq!(current, 3);
        assert_eq!(origins, [3]);
    }
    #[test]
    fn evaluation_keeps_negative_endpoints_for_post_confirmation_validation() {
        let commands = crate::parse_line("1,0-2delete").unwrap();
        let mut current = 1;
        assert_eq!(
            evaluate_range_addresses(&commands[0].range, &mut current, 3, |_, _| unreachable!())
                .unwrap(),
            EvaluatedRange { first: 1, last: -2 }
        );
    }
}
