use crate::{RangeSpec, Separator};
use rv_engine::{Editor, ExSilence, LineTransfer};
pub(super) fn execute(
    editor: &mut Editor,
    command: &crate::ParsedCommand<'_>,
    source: &rv_engine::ByteText,
    range: crate::ResolvedRange,
    silence: ExSilence,
) -> Result<(), String> {
    if command.force {
        return Err("この行操作は!を受け付けません".into());
    }
    let (address, rest) = crate::parse_address_with_magic(command.arguments, editor.magic())
        .map_err(|error| error.to_string())?;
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
    let destination = RangeSpec::Addresses {
        addresses: vec![address],
        separators: Vec::<Separator>::new(),
    };
    if crate::address::raw_outside_search_patterns(source, &destination, command.arguments) {
        return Err("このEx引数の原バイト処理は未対応です".into());
    }
    let destination = crate::address::resolve(editor, &destination, source)?.last;
    editor.transfer_lines_with_silence(
        if command.command.name == "move" {
            LineTransfer::Move
        } else {
            LineTransfer::Copy
        },
        range.first.max(1) - 1..range.last.max(1),
        destination,
        silence,
    )?;
    if silence == ExSilence::Inherit && print && !editor.defer_readonly_line_print(numbered, list) {
        editor.report_current_line(numbered, list);
    }
    Ok(())
}
