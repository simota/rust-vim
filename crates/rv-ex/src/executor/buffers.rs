use crate::RangeSpec;
use rv_engine::{BufferId, BufferStep, ByteText, Editor};

pub(super) fn argument_target(
    editor: &Editor,
    name: &str,
    range: &RangeSpec,
    arguments: &ByteText,
) -> Result<usize, ByteText> {
    let text = arguments.as_str().trim_end_matches([' ', '\t']);
    let digits = if matches!(name, "argument" | "previous" | "Next") {
        text.bytes().take_while(u8::is_ascii_digit).count()
    } else {
        0
    };
    let tail = text[digits..].trim_start_matches([' ', '\t']);
    if !tail.is_empty() {
        return Err(diagnostic(
            "E488: Trailing characters: ",
            &crate::text_part(arguments, tail),
        ));
    }
    let len = editor.argument_list().len();
    let index = editor.argument_index();
    let address = if range == &RangeSpec::Default {
        None
    } else {
        let mut current = index as i64 + 1;
        let addresses = crate::range::evaluate_range_addresses(range, &mut current, len, |_, _| {
            Err("E16: Invalid range".into())
        })
        .map_err(ByteText::from)?;
        if addresses.first < 0 || (name == "argument" && addresses.last > len as i64) {
            return Err("E16: Invalid range".into());
        }
        if addresses.first > addresses.last {
            return Err("E493: Backwards range given".into());
        }
        Some(addresses.last as usize)
    };
    if len == 0 || (len == 1 && matches!(name, "next" | "previous" | "Next")) {
        return Err("E163: There is only one file to edit".into());
    }
    let count = if digits == 0 {
        address
    } else {
        Some(text[..digits].parse::<usize>().unwrap_or(usize::MAX))
    };
    match name {
        "next" => index
            .checked_add(count.unwrap_or(1).max(1))
            .filter(|&target| target < len)
            .ok_or_else(|| "E165: Cannot go beyond last file".into()),
        "previous" | "Next" => index
            .checked_sub(count.unwrap_or(1).max(1))
            .ok_or_else(|| "E164: Cannot go before first file".into()),
        "first" | "rewind" => Ok(0),
        "last" => Ok(len - 1),
        "argument" => count.map_or(Ok(index), |count| {
            (count <= len)
                .then(|| count.saturating_sub(1))
                .ok_or_else(|| "E16: Invalid range".into())
        }),
        _ => unreachable!("argument navigation command"),
    }
}

pub(super) fn argument_range(
    editor: &Editor,
    range: &RangeSpec,
    minimum: i64,
) -> Result<std::ops::RangeInclusive<usize>, String> {
    let len = editor.argument_list().len();
    let mut current = (editor.argument_index() + 1).min(len) as i64;
    let addresses = crate::range::evaluate_range_addresses(range, &mut current, len, |_, _| {
        Err("E16: Invalid range".into())
    })?;
    if addresses.first < minimum || addresses.last > len as i64 {
        return Err("E16: Invalid range".into());
    }
    if addresses.first > addresses.last {
        return Err("E493: Backwards range given".into());
    }
    Ok(addresses.first as usize..=addresses.last as usize)
}

pub(super) fn step_target(
    editor: &Editor,
    name: &str,
    range: &RangeSpec,
    arguments: &ByteText,
) -> Result<BufferId, ByteText> {
    let step = match name {
        "bnext" => BufferStep::Next,
        "bprevious" | "bNext" => BufferStep::Previous,
        "bfirst" | "brewind" => BufferStep::First,
        "blast" => BufferStep::Last,
        "bmodified" => BufferStep::Modified,
        _ => unreachable!("buffer navigation command"),
    };
    let argument = arguments.as_str();
    let takes_count = !matches!(step, BufferStep::First | BufferStep::Last);
    let digits = if takes_count {
        argument.bytes().take_while(u8::is_ascii_digit).count()
    } else {
        0
    };
    let tail = argument[digits..].trim_start_matches([' ', '\t']);
    if !tail.is_empty() {
        return Err(diagnostic(
            "E488: Trailing characters: ",
            &crate::text_part(arguments, tail),
        ));
    }
    let count = if digits != 0 {
        let count = argument[..digits].parse::<usize>().unwrap_or(usize::MAX);
        if count == 0 {
            return Err("E939: Positive count required".into());
        }
        count
    } else if takes_count && range != &RangeSpec::Default {
        let mut current = editor.ex_current_line();
        let last = editor.buffer().line_count();
        let range = crate::range::evaluate_range_addresses(range, &mut current, last, |_, _| {
            Err("E16: Invalid range".into())
        })
        .map_err(ByteText::from)?;
        range.first.max(range.last).max(1) as usize
    } else {
        1
    };
    editor
        .buffer_step_target(step, count)
        .map_err(ByteText::from)
}

pub(super) fn target(
    editor: &Editor,
    range: &RangeSpec,
    arguments: &ByteText,
) -> Result<BufferId, ByteText> {
    let arguments_str = arguments.as_str();
    let argument = arguments_str.trim_end_matches([' ', '\t']);
    let digits = argument.bytes().take_while(u8::is_ascii_digit).count();
    let has_count = digits != 0
        && (digits == argument.len() || argument.as_bytes()[digits].is_ascii_whitespace());
    let trailing = if has_count {
        argument[digits..].trim_start_matches([' ', '\t'])
    } else {
        argument
    };
    let current = editor.ex_filename_buffer('%').expect("current buffer");
    if range != &RangeSpec::Default || has_count {
        let count = if has_count {
            let count = argument[..digits].parse::<u32>().unwrap_or(u32::MAX);
            if count == 0 {
                return Err("E939: Positive count required".into());
            }
            Some(count)
        } else {
            None
        };
        let number = if range == &RangeSpec::Default {
            count.expect("buffer count")
        } else {
            let highest = editor.highest_buffer_number();
            let mut current = i64::from(editor.buffer_number(current).expect("current number"));
            let mut addresses = crate::range::evaluate_range_addresses(
                range,
                &mut current,
                highest as usize,
                |_, _| Err("E16: Invalid range".into()),
            )
            .map_err(ByteText::from)?;
            if let Some(count) = count {
                addresses.last = i64::from(count);
            }
            if addresses.first > addresses.last {
                return Err("E493: Backwards range given".into());
            }
            if addresses.first < 1 || addresses.last > i64::from(highest) {
                return Err("E16: Invalid range".into());
            }
            addresses.last as u32
        };
        if !trailing.is_empty() {
            return Err(diagnostic(
                "E488: Trailing characters: ",
                &crate::text_part(arguments, trailing),
            ));
        }
        return editor
            .buffer_id_by_number(number)
            .ok_or_else(|| format!("E86: Buffer {number} does not exist").into());
    }
    match argument {
        "" | "%" => Ok(current),
        "#" => Ok(editor.ex_filename_buffer('#').unwrap_or(current)),
        _ => editor.match_buffer_name(&crate::text_part(arguments, argument)),
    }
}

fn diagnostic(prefix: &str, pattern: &ByteText) -> ByteText {
    let mut result = ByteText::from(prefix);
    result.push_text(pattern);
    result
}

pub(super) fn execute_batch(
    editor: &mut Editor,
    command: &crate::ParsedCommand<'_>,
    source: &ByteText,
    silence: rv_engine::ExSilence,
) -> Result<Vec<rv_engine::Effect>, String> {
    use rv_engine::ExBatchKind;
    if command.arguments.is_empty() {
        return Err("E471: Argument required".into());
    }
    let body = crate::text_part(source, command.arguments);
    if matches!(command.command.name, "cdo" | "cfdo") {
        let files = command.command.name == "cfdo";
        let (last, current) = editor.quickfix_batch_addresses(files);
        let range = batch_range(&command.range, current as i64, last, 0)?;
        return editor.start_quickfix_batch(files, range, body, command.force, silence);
    }
    let (kind, last, current) = match command.command.name {
        "argdo" => {
            let len = editor.argument_list().len();
            (
                ExBatchKind::Arguments,
                len,
                (editor.argument_index() + 1).min(len) as i64,
            )
        }
        "bufdo" => {
            let current = editor
                .ex_filename_buffer('%')
                .and_then(|id| editor.buffer_number(id));
            (
                ExBatchKind::Buffers,
                editor.highest_buffer_number() as usize,
                i64::from(current.expect("current buffer number")),
            )
        }
        "windo" => {
            let windows = editor.window_areas();
            let current = windows
                .iter()
                .position(|area| area.window == editor.active_window_id())
                .expect("active window in layout");
            (ExBatchKind::Windows, windows.len(), (current + 1) as i64)
        }
        "tabdo" => (
            ExBatchKind::Tabs,
            editor.tab_count(),
            (editor.active_tab_index() + 1) as i64,
        ),
        _ => unreachable!("batch command"),
    };
    let empty_arguments = kind == ExBatchKind::Arguments && last == 0;
    if empty_arguments && command.range == RangeSpec::Default {
        return Err("E163: There is only one file to edit".into());
    }
    let range = batch_range(
        &command.range,
        current,
        last,
        i64::from(kind == ExBatchKind::Buffers),
    )?;
    if empty_arguments {
        return Ok(Vec::new());
    }
    editor.start_ex_batch(kind, range, body, command.force, silence)
}

fn batch_range(
    range: &RangeSpec,
    mut current: i64,
    last: usize,
    minimum: i64,
) -> Result<std::ops::RangeInclusive<usize>, String> {
    let last = last.max(1);
    if *range == RangeSpec::Default {
        return Ok(1..=last);
    }
    let addresses = crate::range::evaluate_range_addresses(range, &mut current, last, |_, _| {
        Err("E16: Invalid range".into())
    })?;
    if addresses.first < minimum || addresses.last > last as i64 {
        return Err("E16: Invalid range".into());
    }
    if addresses.first > addresses.last {
        return Err("E493: Backwards range given".into());
    }
    Ok(addresses.first.max(1) as usize..=addresses.last.max(1) as usize)
}
