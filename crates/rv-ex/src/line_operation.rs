use rv_engine::{Editor, Operator, RegisterName};

pub(super) fn execute(
    editor: &mut Editor,
    command: &crate::ParsedCommand<'_>,
) -> Result<(), String> {
    let mut current = editor.cursor().0 + 1;
    let range = crate::resolve_range_with_current(
        &command.range,
        &mut current,
        editor.buffer().line_count(),
        |base, _| match base {
            crate::AddressBase::Mark(name) => editor
                .mark(*name)
                .map(|pos| pos.line + 1)
                .ok_or("マークがありません".into()),
            _ => Err("検索アドレスは未実装です".into()),
        },
    );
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
    let range = range?;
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
    editor.execute_line_operator(
        if command.command.name == "delete" {
            Operator::Delete
        } else {
            Operator::Yank
        },
        first - 1..last,
        register,
    )
}
