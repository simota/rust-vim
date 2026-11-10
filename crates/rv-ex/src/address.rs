use crate::{AddressBase, RangeSpec, ResolvedRange};
use rv_engine::Editor;
pub(super) fn lookup(
    editor: &mut Editor,
    base: &AddressBase<'_>,
    current: usize,
) -> Result<usize, String> {
    match base {
        AddressBase::Mark(name) => editor
            .mark(*name)
            .map(|pos| pos.line + 1)
            .ok_or("マークがありません".into()),
        AddressBase::Search { pattern, forward } => editor.search_address(
            &rv_engine::normalize_search_pattern(pattern, *forward),
            *forward,
            current,
        ),
        _ => unreachable!("literal addresses are resolved by the range parser"),
    }
}
pub(super) fn resolve(editor: &mut Editor, range: &RangeSpec<'_>) -> Result<ResolvedRange, String> {
    resolve_with_mode(editor, range, false)
}
pub(super) fn resolve_jump(
    editor: &mut Editor,
    range: &RangeSpec<'_>,
) -> Result<ResolvedRange, String> {
    resolve_with_mode(editor, range, true)
}
fn resolve_with_mode(
    editor: &mut Editor,
    range: &RangeSpec<'_>,
    jump: bool,
) -> Result<ResolvedRange, String> {
    let mut current = editor.cursor().0 + 1;
    let last = editor.buffer().line_count();
    let mut lookup = |address: &crate::Address<'_>, current| {
        let result = lookup(editor, &address.base, current).map_err(|error| {
            if jump
                && error == "検索パターンが見つかりません"
                && let crate::AddressBase::Search { pattern, .. } = &address.base
            {
                return format!("E486: Pattern not found: {pattern}");
            }
            error
        });
        if matches!(address.base, AddressBase::Search { .. }) {
            editor.remember_search_line_offset(address.search_offset);
        }
        result
    };
    let result = if jump {
        crate::range::resolve_jump_addresses(range, &mut current, last, &mut lookup)
    } else {
        crate::range::resolve_range_addresses(range, &mut current, last, &mut lookup)
    };
    if current != editor.cursor().0 + 1 {
        let mut cursor = editor
            .window(editor.active_window_id())
            .expect("active window")
            .cursor();
        cursor.line = current.max(1) - 1;
        let content = editor
            .buffer()
            .line_content(cursor.line)
            .expect("resolved current line");
        cursor.byte = cursor
            .byte
            .min(content.previous_boundary(content.len_bytes()).unwrap_or(0));
        editor.set_cursor(cursor);
    }
    result
}
