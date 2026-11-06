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
