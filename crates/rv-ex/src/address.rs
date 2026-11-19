use crate::{AddressBase, RangeSpec, ResolvedRange};
use rv_engine::Editor;
fn lookup(
    editor: &mut Editor,
    base: &AddressBase<'_>,
    current: i64,
    source: &rv_engine::ByteText,
    messages: bool,
) -> Result<usize, String> {
    match base {
        AddressBase::Mark(name) => editor
            .mark(*name)
            .map(|pos| pos.line + 1)
            .ok_or("マークがありません".into()),
        AddressBase::Search { pattern, forward } => {
            let pattern = rv_engine::normalize_search_pattern_text_with_magic(
                &crate::text_part(source, pattern),
                *forward,
                editor.magic(),
            );
            let result = if messages {
                editor.search_address_with_messages_text(&pattern, *forward, current)
            } else {
                editor.search_address_text(&pattern, *forward, current.max(0) as usize)
            };
            result.map_err(|error| {
                if error != "検索パターンが見つかりません" {
                    return error;
                }
                use std::os::unix::ffi::OsStrExt;
                let pattern = editor
                    .register(rv_engine::RegisterName::new('/').unwrap())
                    .expect("failed search saved its pattern")
                    .text
                    .to_bytes();
                let mut bytes = b"E486: Pattern not found: ".to_vec();
                bytes.extend(pattern);
                let formatted = crate::options::display_string_option(
                    std::ffi::OsStr::from_bytes(&bytes),
                    false,
                );
                let text = rv_engine::ByteText::from_bytes(formatted.bytes());
                let display = if text.as_str().char_indices().any(|(at, _)| {
                    text.raw_utf8_at(at)
                        .is_some_and(|(value, _)| value >= 0x200000)
                }) {
                    let background =
                        if editor.option("wrapscan") == Some(&rv_engine::OptionValue::Bool(true)) {
                            crate::executor::search_wrap_message(*forward)
                        } else {
                            editor.presentation_message().unwrap_or("")
                        };
                    rv_engine::CommandLineEcho::message_display(
                        &text,
                        background,
                        editor.dimensions().0,
                        editor.ambiwidth(),
                    )
                } else {
                    formatted.display().to_owned()
                };
                let line = rv_engine::MessageLine::new(bytes, display);
                let message = line.text().to_owned();
                editor.report_text_cursor_message_lines(vec![line]);
                message
            })
        }
        _ => unreachable!("literal addresses are resolved by the range parser"),
    }
}
pub(super) fn report_error(editor: &mut Editor, message: &str) {
    if editor.message() != Some(message) {
        editor.report_text_cursor_message(message.to_owned());
    }
}
pub(super) fn raw_outside_search_patterns(
    source: &rv_engine::ByteText,
    range: &RangeSpec<'_>,
    part: &str,
) -> bool {
    let text = crate::text_part(source, part);
    if !text.has_raw_bytes() {
        return false;
    }
    let start = part.as_ptr() as usize - source.as_str().as_ptr() as usize;
    let spans: Vec<_> = match range {
        RangeSpec::Addresses { addresses, .. } => addresses
            .iter()
            .filter_map(|address| {
                if let AddressBase::Search { pattern, .. } = &address.base {
                    let at = pattern.as_ptr() as usize - source.as_str().as_ptr() as usize;
                    Some(at..at + pattern.len())
                } else {
                    None
                }
            })
            .collect(),
        _ => Vec::new(),
    };
    text.as_str().char_indices().any(|(at, _)| {
        text.raw_byte_at(at).is_some() && !spans.iter().any(|span| span.contains(&(start + at)))
    })
}
pub(super) fn resolve(
    editor: &mut Editor,
    range: &RangeSpec<'_>,
    source: &rv_engine::ByteText,
) -> Result<ResolvedRange, String> {
    resolve_with_mode(editor, range, false, None, false, source)
}
pub(super) fn resolve_jump(
    editor: &mut Editor,
    range: &RangeSpec<'_>,
    source: &rv_engine::ByteText,
) -> Result<ResolvedRange, String> {
    resolve_with_mode(editor, range, true, None, true, source)
}
pub(super) fn resolve_validation(
    editor: &mut Editor,
    range: &RangeSpec<'_>,
    command: &crate::CommandDef,
    source: &rv_engine::ByteText,
) -> Result<ResolvedRange, String> {
    resolve_with_mode(editor, range, true, Some(command), true, source)
}
pub(super) fn resolve_file(
    editor: &mut Editor,
    range: &RangeSpec<'_>,
    source: &rv_engine::ByteText,
) -> Result<ResolvedRange, String> {
    resolve_with_mode(editor, range, false, None, true, source)
}
fn resolve_with_mode(
    editor: &mut Editor,
    range: &RangeSpec<'_>,
    jump: bool,
    validation: Option<&crate::CommandDef>,
    messages: bool,
    source: &rv_engine::ByteText,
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
        let result = lookup(editor, &address.base, current, source, messages);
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
        report_error(editor, message);
    }
    result
}

pub(super) fn evaluate(
    editor: &mut Editor,
    range: &RangeSpec<'_>,
    source: &rv_engine::ByteText,
) -> Result<crate::range::EvaluatedRange, String> {
    let mut current = editor.ex_current_line();
    let last = editor.buffer().line_count();
    let result =
        crate::range::evaluate_range_addresses(range, &mut current, last, |address, origin| {
            let result = lookup(editor, &address.base, origin, source, true);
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
