use crate::{AddressBase, RangeSpec, Separator};

/// Exの1始まりの行番号。0の許可と既定範囲は各コマンドが判断する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedRange {
    pub first: usize,
    pub last: usize,
    pub current: usize,
}

/// markと検索は呼出元で解決する。semicolonによる現在行の変更も返す。
pub fn resolve_range(
    range: &RangeSpec<'_>,
    current: usize,
    last: usize,
    lookup: impl FnMut(&AddressBase<'_>, usize) -> Result<usize, String>,
) -> Result<ResolvedRange, String> {
    let mut current = current;
    resolve_range_with_current(range, &mut current, last, lookup)
}

/// semicolonで更新した現在行は、後続の範囲検証が失敗しても呼出元へ残す。
pub fn resolve_range_with_current(
    range: &RangeSpec<'_>,
    current: &mut usize,
    last: usize,
    mut lookup: impl FnMut(&AddressBase<'_>, usize) -> Result<usize, String>,
) -> Result<ResolvedRange, String> {
    resolve_range_addresses(range, current, last, |address, current| {
        lookup(&address.base, current)
    })
}
pub(super) fn resolve_jump_addresses(
    range: &RangeSpec<'_>,
    current: &mut i64,
    last: usize,
    lookup: impl FnMut(&crate::Address<'_>, i64) -> Result<usize, String>,
) -> Result<ResolvedRange, String> {
    resolve_context_addresses(range, current, last, false, lookup)
}
pub(super) fn resolve_context_addresses(
    range: &RangeSpec<'_>,
    current: &mut i64,
    last: usize,
    strict: bool,
    lookup: impl FnMut(&crate::Address<'_>, i64) -> Result<usize, String>,
) -> Result<ResolvedRange, String> {
    resolve_context_addresses_impl(range, current, last, strict, false, lookup)
}
pub(super) fn resolve_validation_addresses(
    range: &RangeSpec<'_>,
    current: &mut i64,
    last: usize,
    lookup: impl FnMut(&crate::Address<'_>, i64) -> Result<usize, String>,
) -> Result<ResolvedRange, String> {
    resolve_context_addresses_impl(range, current, last, false, true, lookup)
}
fn resolve_context_addresses_impl(
    range: &RangeSpec<'_>,
    current: &mut i64,
    last: usize,
    strict: bool,
    allow_negative: bool,
    mut lookup: impl FnMut(&crate::Address<'_>, i64) -> Result<usize, String>,
) -> Result<ResolvedRange, String> {
    let mut context = *current;
    let mut first = context;
    let mut destination = context;
    match range {
        RangeSpec::Default => {}
        RangeSpec::Whole => {
            first = 1;
            destination = last as i64;
        }
        RangeSpec::Addresses {
            addresses,
            separators,
        } => {
            for (index, address) in addresses.iter().enumerate() {
                if index > 0 && separators[index - 1] == Separator::Semicolon {
                    context = destination.min(last as i64);
                    *current = context;
                }
                let previous = destination;
                let base = match &address.base {
                    AddressBase::Current => context,
                    AddressBase::Last => last as i64,
                    // Native getdigits saturates at LONG_MAX, also the no-address sentinel.
                    AddressBase::Line(line) if *line >= i64::MAX as u64 => context,
                    AddressBase::Line(line) => *line as i64,
                    _ => lookup(address, context)? as i64,
                };
                destination = if let Some(initial) = address.search_offset {
                    let found = base.saturating_add(initial).clamp(1, last as i64);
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
    if strict
        && (first < 0 || first > destination || first > last as i64 || destination > last as i64)
    {
        return Err("E16: Invalid range".into());
    }
    if destination < 0 && !allow_negative {
        return Err("E16: Invalid range".into());
    }
    let destination = (destination.max(0) as usize).min(last);
    Ok(ResolvedRange {
        first: if strict { first as usize } else { destination },
        last: destination,
        current: (*current).max(0) as usize,
    })
}

pub(super) fn resolve_range_addresses(
    range: &RangeSpec<'_>,
    current: &mut usize,
    last: usize,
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
            result.last = last;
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
                    AddressBase::Last => last as i128,
                    AddressBase::Line(line) => i128::from(*line),
                    _ => lookup(address, result.current)? as i128,
                };
                let line = if let Some(initial) = address.search_offset {
                    (base + i128::from(initial)).clamp(1, last as i128) + i128::from(address.offset)
                        - i128::from(initial)
                } else {
                    base + i128::from(address.offset)
                };
                if line < 0 || line > last as i128 {
                    return Err("行番号が範囲外です".into());
                }
                result.first = if index == 0 {
                    line as usize
                } else {
                    result.last
                };
                result.last = line as usize;
            }
            if result.first > result.last {
                return Err("範囲の開始行が終了行より後です".into());
            }
        }
    }
    Ok(result)
}
