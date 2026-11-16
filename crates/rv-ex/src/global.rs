use crate::{ParsedCommand, RangeSpec};
use rv_engine::{Editor, Effect, search_pattern_end};
pub(super) fn execute(
    editor: &mut Editor,
    command: &ParsedCommand<'_>,
    source: &rv_engine::ByteText,
) -> Result<Vec<Effect>, String> {
    if command.command.name == "vglobal" && command.force {
        return Err("vglobalは!を受け付けません".into());
    }
    let range = crate::address::resolve(
        editor,
        if command.range == RangeSpec::Default {
            &RangeSpec::Whole
        } else {
            &command.range
        },
        source,
    )?;
    if editor.global_is_active() && (range.first != 1 || range.last != editor.buffer().line_count())
    {
        return Err("範囲付きglobalは再帰実行できません".into());
    }
    let input = command.arguments;
    let delimiter = input.chars().next().ok_or("globalに検索式がありません")?;
    let (pattern, body, previous_substitute) = if delimiter == '\\' {
        let which = input
            .chars()
            .nth(1)
            .filter(|c| "/?&".contains(*c))
            .ok_or("globalのバックスラッシュの後には/、?、&が必要です")?;
        ("", &input[2..], which == '&')
    } else {
        if delimiter.is_alphanumeric() {
            return Err("globalの区切り文字が不正です".into());
        }
        let end = search_pattern_end(input, delimiter.len_utf8(), delimiter);
        let finish = end.map_or(input.len(), |end| end - delimiter.len_utf8());
        (
            &input[delimiter.len_utf8()..finish],
            end.map_or("", |end| &input[end..]),
            false,
        )
    };
    if crate::text_part(source, pattern).has_raw_bytes() {
        return Err("globalの原バイト検索式は未対応です".into());
    }
    editor.execute_global_text(
        range.first.max(1) - 1..range.last.max(1),
        pattern,
        previous_substitute,
        command.command.name == "vglobal" || command.force,
        &crate::text_part(source, body),
    )
}
