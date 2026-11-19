use crate::{ParsedCommand, RangeSpec};
use rv_engine::{Editor, Effect, ExSilence, GlobalOptions, search_pattern_end_with_magic};
pub(super) fn execute(
    editor: &mut Editor,
    command: &ParsedCommand<'_>,
    source: &rv_engine::ByteText,
    messages: Vec<rv_engine::MessageLine>,
    silence: ExSilence,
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
        return Err(if silence == ExSilence::Inherit {
            "範囲付きglobalは再帰実行できません".into()
        } else {
            "E147: Cannot do :global recursive with a range".into()
        });
    }
    let input = command.arguments;
    let delimiter = input
        .chars()
        .next()
        .ok_or(if silence == ExSilence::Inherit {
            "globalに検索式がありません"
        } else {
            "E148: Regular expression missing from :global"
        })?;
    let (pattern, body, previous_substitute) = if delimiter == '\\' {
        let which = input.chars().nth(1).filter(|c| "/?&".contains(*c)).ok_or(
            if silence == ExSilence::Inherit {
                "globalのバックスラッシュの後には/、?、&が必要です"
            } else {
                r"E10: \ should be followed by /, ? or &"
            },
        )?;
        ("", &input[2..], which == '&')
    } else {
        if delimiter.is_alphanumeric() {
            return Err(
                if silence != ExSilence::Inherit && delimiter.is_ascii_alphabetic() {
                    "E146: Regular expressions can't be delimited by letters".into()
                } else {
                    "globalの区切り文字が不正です".into()
                },
            );
        }
        let end =
            search_pattern_end_with_magic(input, delimiter.len_utf8(), delimiter, editor.magic());
        let finish = end.map_or(input.len(), |end| end - delimiter.len_utf8());
        (
            &input[delimiter.len_utf8()..finish],
            end.map_or("", |end| &input[end..]),
            false,
        )
    };
    editor.execute_global_with_options(
        range.first.max(1) - 1..range.last.max(1),
        &crate::text_part(source, pattern),
        &crate::text_part(source, body),
        GlobalOptions {
            previous_substitute,
            invert: command.command.name == "vglobal" || command.force,
            silence,
        },
        messages,
    )
}
