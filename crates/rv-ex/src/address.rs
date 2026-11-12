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
    resolve_with_mode(editor, range, false, None, false)
}
pub(super) fn resolve_jump(
    editor: &mut Editor,
    range: &RangeSpec<'_>,
) -> Result<ResolvedRange, String> {
    resolve_with_mode(editor, range, true, None, true)
}
pub(super) fn resolve_validation(
    editor: &mut Editor,
    range: &RangeSpec<'_>,
    command: &crate::CommandDef,
) -> Result<ResolvedRange, String> {
    resolve_with_mode(editor, range, true, Some(command), true)
}
pub(super) fn resolve_file(
    editor: &mut Editor,
    range: &RangeSpec<'_>,
) -> Result<ResolvedRange, String> {
    resolve_with_mode(editor, range, false, None, true)
}
fn resolve_with_mode(
    editor: &mut Editor,
    range: &RangeSpec<'_>,
    jump: bool,
    validation: Option<&crate::CommandDef>,
    messages: bool,
) -> Result<ResolvedRange, String> {
    let mut current = editor.ex_current_line();
    let inherited_context = current <= 0;
    let last = editor.buffer().line_count();
    let mut lookup = |address: &crate::Address<'_>, current: i64| {
        if let Some(command) = validation {
            if !command.accepts_range() {
                return Err("E481: No range allowed".into());
            }
            if command.name == "undo" {
                return Err("E16: Invalid range".into());
            }
        }
        let result = match &address.base {
            AddressBase::Search { pattern, forward } if messages => editor
                .search_address_with_messages(
                    &rv_engine::normalize_search_pattern(pattern, *forward),
                    *forward,
                    current,
                ),
            _ => lookup(editor, &address.base, current.max(0) as usize),
        }
        .map_err(|error| {
            if (messages || inherited_context)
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
    let result = if validation.is_some() {
        crate::range::resolve_validation_addresses(range, &mut current, last, &mut lookup)
    } else if jump {
        crate::range::resolve_jump_addresses(range, &mut current, last, &mut lookup)
    } else if inherited_context || messages {
        crate::range::resolve_context_addresses(range, &mut current, last, true, &mut lookup)
    } else {
        let mut unsigned = current as usize;
        let result =
            crate::range::resolve_range_addresses(range, &mut unsigned, last, |address, line| {
                lookup(address, line as i64)
            });
        current = unsigned as i64;
        result
    };
    if current != editor.ex_current_line() {
        editor.set_ex_current_line(current);
    }
    if inherited_context && let Err(message) = &result {
        editor.report_text_cursor_message(message.clone());
    }
    result
}

pub(super) fn evaluate(
    editor: &mut Editor,
    range: &RangeSpec<'_>,
) -> Result<crate::range::EvaluatedRange, String> {
    let mut current = editor.ex_current_line();
    let last = editor.buffer().line_count();
    let result =
        crate::range::evaluate_range_addresses(range, &mut current, last, |address, origin| {
            let result = match &address.base {
                AddressBase::Search { pattern, forward } => editor.search_address_with_messages(
                    &rv_engine::normalize_search_pattern(pattern, *forward),
                    *forward,
                    origin,
                ),
                _ => lookup(editor, &address.base, origin.max(0) as usize),
            }
            .map_err(|error| {
                if error == "検索パターンが見つかりません"
                    && let AddressBase::Search { pattern, .. } = &address.base
                {
                    format!("E486: Pattern not found: {pattern}")
                } else {
                    error
                }
            });
            if matches!(address.base, AddressBase::Search { .. }) {
                editor.remember_search_line_offset(address.search_offset);
            }
            result
        });
    if current != editor.ex_current_line() {
        editor.set_ex_current_line(current);
    }
    result
}
