use rv_engine::{Editor, ExSilence, MessageLine, Operator, RegisterName};

pub(super) fn execute(
    editor: &mut Editor,
    command: &crate::ParsedCommand<'_>,
    range: crate::ResolvedRange,
    silence: ExSilence,
) -> Result<(bool, Option<MessageLine>), String> {
    if command.force {
        return Err("この行操作は!を受け付けません".into());
    }
    let mut arguments = command.arguments;
    let register = if let Some(c) = arguments.chars().next().filter(|c| !c.is_ascii_digit()) {
        let name = RegisterName::new(c)
            .filter(|_| !".:/%".contains(c))
            .ok_or("不正なレジスタ名です")?;
        arguments = arguments[c.len_utf8()..].trim_start_matches([' ', '\t']);
        Some(name)
    } else {
        None
    };
    let count_len = arguments.bytes().take_while(u8::is_ascii_digit).count();
    let count = if count_len > 0 {
        let number = arguments[..count_len]
            .bytes()
            .fold(0_usize, |number, byte| {
                number
                    .saturating_mul(10)
                    .saturating_add(usize::from(byte - b'0'))
            });
        if number == 0 {
            return Err("件数は正の数にしてください".into());
        }
        arguments = arguments[count_len..].trim_start_matches([' ', '\t']);
        Some(number)
    } else {
        None
    };
    if !arguments.is_empty() {
        return Err("行操作に余分な引数があります".into());
    }
    let mut first = range.first.max(1);
    let mut last = range.last.max(1);
    if let Some(count) = count {
        first = last;
        let last_count = (last as i64)
            .checked_add((count.min(i64::MAX as usize) - 1) as i64)
            .ok_or("行数の計算が範囲を超えました")?;
        last = (last_count as usize).min(editor.buffer().line_count());
    }
    let delete = command.command.name == "delete";
    let old_line_count = editor.buffer().line_count();
    let operator = if delete {
        Operator::Delete
    } else {
        Operator::Yank
    };
    editor.execute_line_operator_with_silence(operator, first - 1..last, register, silence)?;
    let redraw = delete && last < old_line_count && editor.buffer().line_count() < old_line_count;
    let report = if !delete && silence == ExSilence::Inherit {
        editor
            .yank_line_report(last - first + 1, register)
            .map(Into::into)
    } else {
        None
    };
    Ok((redraw, report))
}
