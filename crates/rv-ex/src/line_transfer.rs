use crate::{RangeSpec, Separator};
use rv_engine::{Editor, LineTransfer};
pub(super) fn execute(
    editor: &mut Editor,
    command: &crate::ParsedCommand<'_>,
) -> Result<(), String> {
    let range = crate::address::resolve(editor, &command.range)?;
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
        |base, current| crate::address::lookup(editor, base, current),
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
