use crate::{AddressBase, RangeSpec, Separator};
use rv_engine::{Editor, LineTransfer};
fn lookup(editor: &Editor, base: &AddressBase<'_>) -> Result<usize, String> {
    match base {
        AddressBase::Mark(name) => editor
            .mark(*name)
            .map(|pos| pos.line + 1)
            .ok_or("マークがありません".into()),
        _ => Err("検索アドレスは未実装です".into()),
    }
}
pub(super) fn execute(
    editor: &mut Editor,
    command: &crate::ParsedCommand<'_>,
) -> Result<(), String> {
    let mut current = editor.cursor().0 + 1;
    let range = crate::resolve_range_with_current(
        &command.range,
        &mut current,
        editor.buffer().line_count(),
        |base, _| lookup(editor, base),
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
            .expect("current line");
        cursor.byte = cursor
            .byte
            .min(content.previous_boundary(content.len_bytes()).unwrap_or(0));
        editor.set_cursor(cursor);
    }
    let range = range?;
    if command.force {
        return Err("この行操作は!を受け付けません".into());
    }
    let (address, rest) =
        crate::parse_address(command.arguments).map_err(|error| error.to_string())?;
    let mut flags = rest;
    let mut print = false;
    let mut list = false;
    let mut numbered = false;
    while let Some(flag) = flags.chars().next().filter(|flag| "lp#".contains(*flag)) {
        print = true;
        list |= flag == 'l';
        numbered |= flag == '#';
        flags = flags[1..].trim_start_matches([' ', '\t']);
    }
    let destination = crate::resolve_range(
        &RangeSpec::Addresses {
            addresses: vec![address],
            separators: Vec::<Separator>::new(),
        },
        editor.cursor().0 + 1,
        editor.buffer().line_count(),
        |base, _| lookup(editor, base),
    )?
    .last;
    editor.transfer_lines(
        if command.command.name == "move" {
            LineTransfer::Move
        } else {
            LineTransfer::Copy
        },
        range.first.max(1) - 1..range.last.max(1),
        destination,
    )?;
    if print {
        editor.report_current_line(numbered, list);
    }
    Ok(())
}
