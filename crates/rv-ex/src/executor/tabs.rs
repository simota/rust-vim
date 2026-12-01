use crate::{ParsedCommand, RangeSpec};
use rv_engine::Editor;

pub(super) fn execute(editor: &mut Editor, command: &ParsedCommand<'_>) -> Result<(), String> {
    let args = command.arguments.trim_matches([' ', '\t']);
    let tabs = editor.tab_count();
    let current = editor.active_tab_index();
    let name = command.command.name;
    match name {
        "tabfirst" | "tabrewind" | "tablast" => {
            if !args.is_empty() {
                return Err(format!("E488: Trailing characters: {args}"));
            }
            editor.select_tab(if name == "tablast" { tabs - 1 } else { 0 })
        }
        "tabprevious" | "tabNext" => {
            let count = if args.is_empty() {
                None
            } else {
                Some(
                    args.parse::<usize>()
                        .ok()
                        .filter(|&n| n > 0)
                        .ok_or("E474: Invalid argument")?,
                )
            };
            editor.navigate_tabs(false, count)
        }
        "tabnext" if args.is_empty() && command.range == RangeSpec::Default => {
            editor.navigate_tabs(true, None)
        }
        _ => {
            let moving = name == "tabmove";
            let position = addressed_position(&command.range, current, tabs, moving)?;
            let target = if args == "#" {
                let previous = editor
                    .previous_tab_index()
                    .ok_or("E475: Invalid value for argument #")?;
                previous + usize::from(moving && previous < current)
            } else {
                let default = if matches!(name, "tabclose" | "tabonly") {
                    Some(current + 1)
                } else {
                    None
                };
                target_index(position.or(default), args, current, tabs, moving)?
            };
            match name {
                "tabmove" => editor.move_current_tab(target),
                "tabclose" => editor.close_tab_at(target, command.force),
                "tabonly" => {
                    editor.select_tab(target)?;
                    editor.only_tab(command.force)
                }
                _ => editor.select_tab(target),
            }
        }
    }
}

fn target_index(
    address: Option<usize>,
    args: &str,
    current: usize,
    tabs: usize,
    moving: bool,
) -> Result<usize, String> {
    let invalid = || format!("E475: Invalid argument: {args}");
    if let Some(distance) = args.strip_prefix(['+', '-']) {
        let steps = if distance.is_empty() {
            1
        } else {
            decimal(distance).filter(|&n| n > 0).ok_or_else(invalid)?
        };
        let target = if args.starts_with('-') {
            current.checked_sub(steps)
        } else {
            current.checked_add(steps)
        };
        return target.filter(|&n| n < tabs).ok_or_else(invalid);
    }
    let position = if args.is_empty() {
        address.unwrap_or(tabs)
    } else if args == "$" {
        tabs
    } else {
        decimal(args)
            .filter(|&n| n <= tabs && (moving || n > 0))
            .ok_or_else(invalid)?
    };
    Ok(if moving {
        position - usize::from(position > current)
    } else {
        position - 1
    })
}

fn addressed_position(
    range: &RangeSpec<'_>,
    current: usize,
    tabs: usize,
    moving: bool,
) -> Result<Option<usize>, String> {
    if *range == RangeSpec::Default {
        return Ok(None);
    }
    let RangeSpec::Addresses { addresses, .. } = range else {
        return Err("E16: Invalid range".into());
    };
    let mut base = current as i64 + 1;
    let evaluated = crate::range::evaluate_range_addresses(range, &mut base, tabs, |_, _| {
        Err("E16: Invalid range".into())
    })?;
    let valid = i64::from(!moving)..=tabs as i64;
    if !valid.contains(&evaluated.first)
        || !valid.contains(&evaluated.last)
        || evaluated.first > evaluated.last
    {
        return Err("E16: Invalid range".into());
    }
    // Vim inserts before a destination reached through a negative offset,
    // and after an ordinary numbered destination.
    let before = moving && addresses.last().is_some_and(|a| a.offset < 0);
    (evaluated.last as usize)
        .checked_sub(usize::from(before))
        .map(Some)
        .ok_or_else(|| "E16: Invalid range".into())
}

fn decimal(text: &str) -> Option<usize> {
    if text.bytes().all(|c| c.is_ascii_digit()) {
        text.parse().ok()
    } else {
        None
    }
}
