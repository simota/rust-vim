use crate::{BarPolicy, CommandFlags, Cursor};
use rv_engine::{ByteText, CommandLineCompletion, Editor, OptionValue};

fn starts_with(name: &str, prefix: &str, ignorecase: bool) -> bool {
    if ignorecase {
        name.to_ascii_lowercase()
            .starts_with(&prefix.to_ascii_lowercase())
    } else {
        name.starts_with(prefix)
    }
}
fn matching_case(prefix: &str, ignorecase: bool, smartcase: bool) -> bool {
    ignorecase && !(smartcase && prefix.bytes().any(|byte| byte.is_ascii_uppercase()))
}

fn option_name_character(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '*')
}

fn completion_pattern(text: &str, magic: bool) -> String {
    let mut result = String::from(if magic { "\\m^" } else { "\\M^" });
    let mut chars = text.chars();
    while let Some(mut c) = chars.next() {
        if c == '\\' {
            let Some(next) = chars.next() else {
                break;
            };
            c = next;
        }
        match c {
            '*' => result.push_str(".*"),
            '?' => result.push('.'),
            '~' => result.push_str("\\~"),
            c => result.push(c),
        }
    }
    result
}

fn open_terminal_names(editor: &Editor, prefix: &str) -> Result<Vec<rv_engine::ByteText>, String> {
    let pattern = completion_pattern(prefix, editor.magic());
    let (codes, keys) = crate::options::terminal_codes::completion_names::names(editor, true)
        .into_iter()
        .partition(|name| name.as_str().starts_with("<t_"));
    let mut matches = editor.filter_completion_text_candidates(&pattern, codes)?;
    matches.extend(editor.filter_completion_text_candidates(&format!("\\c{pattern}"), keys)?);
    Ok(matches)
}

fn matches_option_pattern(name: &str, pattern: &str, ignorecase: bool) -> bool {
    let lowercase_name = ignorecase.then(|| name.to_ascii_lowercase());
    let lowercase_pattern = ignorecase.then(|| pattern.to_ascii_lowercase());
    let name = lowercase_name.as_deref().unwrap_or(name);
    let pattern = lowercase_pattern.as_deref().unwrap_or(pattern);
    let mut segments = pattern.split('*');
    let Some(mut remainder) = name.strip_prefix(segments.next().unwrap_or_default()) else {
        return false;
    };
    for segment in segments {
        let Some((_, tail)) = remainder.split_once(segment) else {
            return false;
        };
        remainder = tail;
    }
    true
}

fn wildcard_terminal_names(
    editor: &Editor,
    pattern: &str,
    ignorecase: bool,
) -> impl Iterator<Item = rv_engine::ByteText> {
    crate::options::terminal_codes::completion_names::names(editor, true)
        .into_iter()
        .filter_map(move |name| {
            let text = name.as_str();
            let bare = text
                .strip_prefix('<')
                .and_then(|text| text.strip_suffix('>'));
            let is_termcode = text.starts_with("<t_");
            if let Some(bare) =
                bare.filter(|bare| is_termcode && matches_option_pattern(bare, pattern, ignorecase))
            {
                return Some(bare.into());
            }
            matches_option_pattern(text, pattern, ignorecase || !is_termcode).then_some(name)
        })
}

fn commands(
    start: usize,
    prefix: &str,
    ignorecase: bool,
    smartcase: bool,
) -> CommandLineCompletion {
    let ignorecase = matching_case(prefix, ignorecase, smartcase);
    let vim_commands = include_str!("completion/commands.txt").lines();
    // Commands Vim lacks come from the command table. They are offered only
    // for a prefix that no Vim command starts with, so the list for every
    // other prefix stays the one the reference Vim shows.
    let editor_commands = vim_commands
        .clone()
        .all(|name| !starts_with(name, prefix, ignorecase))
        .then(|| {
            let mut names: Vec<_> = crate::COMMANDS
                .iter()
                .map(|command| command.name)
                .filter(|name| !vim_commands.clone().any(|vim| vim == *name))
                .collect();
            names.sort_unstable();
            names
        })
        .into_iter()
        .flatten();
    CommandLineCompletion::Matches {
        start,
        matches: vim_commands
            .chain(editor_commands)
            .filter(|name| starts_with(name, prefix, ignorecase))
            .map(Into::into)
            .collect(),
    }
}
fn setting_value(
    editor: &Editor,
    word: &ByteText,
    start: usize,
    boolean: bool,
    global: bool,
) -> CommandLineCompletion {
    if let Some(completion) =
        crate::options::terminal_codes::complete_value(editor, word, start, boolean)
    {
        return completion;
    }
    let word = word.as_str();
    let split = word
        .find(|c| !option_name_character(c))
        .unwrap_or(word.len());
    let name = &word[..split];
    let catalog = include_str!("completion/options.tsv")
        .lines()
        .find_map(|line| {
            let mut fields = line.split('\t');
            let full = fields.next()?;
            let short = fields.next()?;
            let is_bool = fields.next()? == "1";
            (name == full || (!short.is_empty() && name == short)).then_some(is_bool)
        });
    if catalog.is_none() || catalog == Some(true) || matches!(name, "all" | "termcap") {
        return CommandLineCompletion::Literal;
    }
    if boolean {
        return CommandLineCompletion::Unavailable;
    }
    let suffix = &word[split..];
    let value_start = if suffix.starts_with(['=', ':']) {
        1
    } else if ["+=", "^=", "-="]
        .iter()
        .any(|operator| suffix.starts_with(operator))
    {
        2
    } else {
        return CommandLineCompletion::Unavailable;
    };
    let Some(def) = rv_engine::option_definition(name) else {
        return CommandLineCompletion::Unavailable;
    };
    if suffix.len() > value_start {
        return if def.expands_environment {
            CommandLineCompletion::Files {
                start: start + split + value_start,
                pattern: word[split + value_start..].into(),
            }
        } else {
            CommandLineCompletion::Literal
        };
    }
    let value = if global {
        editor.global_option(name)
    } else {
        editor.option(name)
    };
    let candidate = match value {
        Some(OptionValue::Int(number)) if matches!(def.name, "wildchar" | "wildcharm") => {
            escape_option_value(&crate::options::terminal_codes::option_key_text(*number))
        }
        Some(OptionValue::Int(number)) => number.to_string().into(),
        Some(OptionValue::Str(value)) if def.name == "pastetoggle" => {
            use std::os::unix::ffi::OsStrExt;
            escape_option_value(&crate::options::terminal_codes::pastetoggle_text(
                value.as_bytes(),
            ))
        }
        Some(OptionValue::Str(value)) => {
            use std::os::unix::ffi::OsStrExt;
            let shortened;
            let value = if def.expands_environment {
                shortened = crate::options::replace_option_home(value, editor);
                shortened.as_os_str()
            } else {
                value.as_os_str()
            };
            let bytes = value.as_bytes();
            let end = bytes
                .iter()
                .position(|byte| *byte == 0)
                .unwrap_or(bytes.len())
                .min(4095);
            // #TODO(agent): UNVERIFIED finish the full raw input/display matrix before accepting rollout.
            escape_option_value(&bytes[..end])
        }
        _ => return CommandLineCompletion::Unavailable,
    };
    CommandLineCompletion::Matches {
        start: start + word.len(),
        matches: vec![candidate],
    }
}
pub(crate) fn escape_option_value(bytes: &[u8]) -> rv_engine::ByteText {
    let mut candidate = Vec::new();
    for &byte in bytes {
        if matches!(byte, b' ' | b'\t' | b'\\' | b'"' | b'|') {
            candidate.push(b'\\');
        }
        candidate.push(byte);
    }
    rv_engine::ByteText::from_bytes(&candidate)
}
fn settings(
    editor: &Editor,
    global: bool,
    arguments: &ByteText,
    offset: usize,
    ignorecase: bool,
    smartcase: bool,
) -> CommandLineCompletion {
    let mut start = 0;
    let mut escaped = false;
    for (i, c) in arguments.as_str().char_indices() {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == ' ' {
            start = i + c.len_utf8();
        }
    }
    let mut prefix = &arguments.as_str()[start..];
    let mut boolean = false;
    if let Some(rest) = prefix
        .strip_prefix("no")
        .filter(|_| !prefix.starts_with("novice"))
    {
        start += 2;
        prefix = rest;
        boolean = true;
    }
    if let Some(rest) = prefix.strip_prefix("inv") {
        start += 3;
        prefix = rest;
        boolean = true;
    }
    if prefix.starts_with('<') {
        if prefix.contains('>') {
            return setting_value(
                editor,
                &arguments.slice(start..arguments.len()),
                offset + start,
                boolean,
                global,
            );
        }
        let matches = if boolean {
            Vec::new()
        } else {
            match open_terminal_names(editor, prefix) {
                Ok(matches) => matches,
                Err(message) => return CommandLineCompletion::Diagnostic(message),
            }
        };
        return CommandLineCompletion::Matches {
            start: offset + start,
            matches,
        };
    }
    let ignorecase = matching_case(prefix, ignorecase, smartcase);
    let wildcard = prefix.contains('*');
    let terminal_name = prefix.starts_with("t_") && prefix.len() <= 4;
    if terminal_name && !wildcard {
        return CommandLineCompletion::Matches {
            start: offset + start,
            matches: crate::options::terminal_codes::completion_names::names(editor, false)
                .into_iter()
                .filter(|name| !boolean && starts_with(name.as_str(), prefix, ignorecase))
                .collect(),
        };
    }
    if !prefix.chars().all(option_name_character) && !terminal_name {
        return setting_value(
            editor,
            &arguments.slice(start..arguments.len()),
            offset + start,
            boolean,
            global,
        );
    }
    if wildcard && prefix.starts_with("t_") && prefix.len() > 3 {
        return CommandLineCompletion::Unavailable;
    }
    if wildcard && !editor.magic() {
        return CommandLineCompletion::Matches {
            start: offset + start,
            matches: Vec::new(),
        };
    }
    let matches_name = |name: &str| {
        if wildcard {
            matches_option_pattern(name, prefix, ignorecase)
        } else {
            starts_with(name, prefix, ignorecase)
        }
    };
    let mut matches: Vec<rv_engine::ByteText> = include_str!("completion/options.tsv")
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let name = fields.next()?;
            let short = fields.next()?;
            let is_bool = fields.next()? == "1";
            ((!boolean || is_bool)
                && (matches_name(name) || (!short.is_empty() && matches_name(short))))
            .then(|| name.into())
        })
        .collect();
    if !boolean {
        if wildcard {
            if matches.is_empty() {
                matches.extend(wildcard_terminal_names(editor, prefix, ignorecase));
            }
        } else {
            matches.extend(
                crate::options::terminal_codes::completion_names::names(editor, false)
                    .into_iter()
                    .filter(|name| matches_name(name.as_str())),
            );
        }
    }
    CommandLineCompletion::Matches {
        start: offset + start,
        matches,
    }
}

mod files;
mod mapping;

pub(super) fn query(editor: &Editor, input: &ByteText, list: bool) -> CommandLineCompletion {
    match complete_text(editor, input, list) {
        CommandLineCompletion::WithTerminalCode { completion, .. } => *completion,
        CommandLineCompletion::BufferNames { start, matches } => CommandLineCompletion::Matches {
            start,
            matches: matches.into_iter().map(|(_, name)| name).collect(),
        },
        completion => completion,
    }
}

pub(super) fn complete_text(
    editor: &Editor,
    input: &rv_engine::ByteText,
    list: bool,
) -> CommandLineCompletion {
    match complete_impl(editor, input, list) {
        CommandLineCompletion::Files { start, .. } => CommandLineCompletion::Files {
            start,
            pattern: input.slice(start..input.len()),
        },
        CommandLineCompletion::ShellFiles {
            start, executables, ..
        } => CommandLineCompletion::ShellFiles {
            start,
            pattern: input.slice(start..input.len()),
            executables,
        },
        CommandLineCompletion::EnvironmentNames { start, .. } => {
            CommandLineCompletion::EnvironmentNames {
                start,
                pattern: input.slice(start..input.len()),
            }
        }
        result => result,
    }
}

fn complete_impl(
    editor: &Editor,
    original: &rv_engine::ByteText,
    list: bool,
) -> CommandLineCompletion {
    let input = original.as_str();
    let ignorecase = editor.option("ignorecase") == Some(&OptionValue::Bool(true));
    let smartcase = editor.option("smartcase") == Some(&OptionValue::Bool(true));
    let mut offset = 0;
    let mut text = input;
    loop {
        let mut cursor = Cursor {
            text,
            at: 0,
            saturate_line_numbers: true,
            allow_unterminated_search: false,
            magic: editor.magic(),
        };
        while cursor
            .peek()
            .is_some_and(|c| matches!(c, ' ' | '\t' | ':' | '|'))
        {
            cursor.take();
        }
        if cursor.peek() == Some('"') {
            return CommandLineCompletion::Literal;
        }
        if cursor.range().is_err() {
            return CommandLineCompletion::Unavailable;
        }
        cursor.spaces();
        let start = cursor.at;
        let prefix = &text[start..];
        if prefix.chars().all(|c| c.is_ascii_alphanumeric()) {
            return commands(offset + start, prefix, ignorecase, smartcase);
        }
        if list
            && prefix
                .split_ascii_whitespace()
                .next()
                .is_some_and(|name| matches!(name, "number" | "mark"))
        {
            return CommandLineCompletion::Literal;
        }
        let Ok(Some((parsed, remaining))) = crate::parse_next_for_execution(text, editor.magic())
        else {
            return CommandLineCompletion::Unavailable;
        };
        if parsed.command.is_batch() {
            offset += text.len() - parsed.arguments.len();
            text = parsed.arguments;
            continue;
        }
        let file_arguments = if parsed.command.is_vimgrep() {
            crate::vimgrep_arguments(parsed.arguments, editor.magic()).and_then(|(_, files)| {
                let start = parsed.arguments.as_ptr() as usize - text.as_ptr() as usize + files;
                text[start..].starts_with([' ', '\t']).then_some(start)
            })
        } else {
            parsed
                .command
                .has(CommandFlags::XFILE)
                .then(|| parsed.arguments.as_ptr() as usize - text.as_ptr() as usize)
        };
        let plus_command =
            file_arguments.is_some_and(|at| files::has_plus_command(parsed.command, &text[at..]));
        let shell_context = file_arguments.is_some_and(|at| {
            files::is_shell_context(parsed.command.name, parsed.force, &text[at..])
        });
        if !plus_command && !shell_context {
            if matches!(parsed.terminator, Some('|' | '\n')) {
                offset += text.len() - remaining.len();
                text = remaining;
                continue;
            }
            if parsed.terminator == Some('"') {
                return CommandLineCompletion::Literal;
            }
        }
        if parsed.command.name == "colorscheme" {
            return CommandLineCompletion::Matches {
                start: offset + parsed.arguments.as_ptr() as usize - text.as_ptr() as usize,
                matches: rv_engine::SyntaxColors::schemes()
                    .chain(["default"])
                    .filter(|name| name.starts_with(parsed.arguments))
                    .map(Into::into)
                    .collect(),
            };
        }
        if matches!(parsed.command.name, "lspquickfix" | "lspquickfixadd") {
            let arguments = parsed.arguments;
            let start = offset + arguments.as_ptr() as usize - text.as_ptr() as usize;
            return CommandLineCompletion::Matches {
                start,
                matches: crate::LSP_DIAGNOSTIC_SEVERITIES
                    .into_iter()
                    .map(|severity| severity.label())
                    .filter(|label| label.starts_with(arguments))
                    .map(Into::into)
                    .collect(),
            };
        }
        if matches!(parsed.command.name, "set" | "setlocal" | "setglobal") {
            let argument_offset = parsed.arguments.as_ptr() as usize - text.as_ptr() as usize;
            return settings(
                editor,
                parsed.command.name == "setglobal",
                &original.slice(offset + argument_offset..offset + text.len()),
                offset + argument_offset,
                ignorecase,
                smartcase,
            );
        }
        if parsed.command.name.ends_with("map") {
            let argument_offset = parsed.arguments.as_ptr() as usize - text.as_ptr() as usize;
            return mapping::complete(
                editor,
                parsed.command.name,
                parsed.force,
                &text[argument_offset..],
                offset + argument_offset,
                mapping::Settings::for_editor(editor),
            );
        }
        let named_buffer = matches!(parsed.command.name, "buffer" | "sbuffer");
        if named_buffer
            || (parsed.command.is_argument_navigation()
                && !matches!(parsed.command.name, "next" | "snext"))
            || parsed.command.is_buffer_navigation()
        {
            let original_start =
                offset + parsed.arguments.as_ptr() as usize - text.as_ptr() as usize;
            let mut start = original_start;
            if parsed.arguments.starts_with('+') {
                let word = crate::plus_command_word_end(parsed.arguments);
                if word == parsed.arguments.len() {
                    offset = start + 1;
                    text = &input[offset..];
                    continue;
                }
                let suffix = crate::plus_command_tail(parsed.arguments, word);
                start += parsed.arguments.len() - suffix.len();
            }
            if !named_buffer {
                return CommandLineCompletion::Unavailable;
            }
            let pattern = original.slice(start..original.len());
            let matches = editor
                .complete_buffer_names(&pattern)
                .into_iter()
                .map(|(id, name)| (id, crate::filename::escape_completion_filename(&name)))
                .collect();
            return CommandLineCompletion::BufferNames { start, matches };
        }
        if let Some(at) = file_arguments {
            match files::complete(editor, parsed.command, parsed.force, original, offset + at) {
                files::Context::Completion(value) => return value,
                files::Context::Command(start) => {
                    debug_assert!(start > offset);
                    offset = start;
                    text = &input[start..];
                    continue;
                }
            }
        }
        if list && matches!(parsed.command.name, "global" | "vglobal") {
            let arguments = parsed.arguments;
            let delimiter = arguments.chars().next();
            let body_start = match delimiter {
                Some('\\')
                    if arguments
                        .as_bytes()
                        .get(1)
                        .is_some_and(|c| b"/?&".contains(c)) =>
                {
                    Some(2)
                }
                Some(c) if !c.is_alphanumeric() => rv_engine::search_pattern_end_with_magic(
                    arguments,
                    c.len_utf8(),
                    c,
                    editor.magic(),
                ),
                _ => None,
            };
            let Some(body_start) = body_start else {
                return CommandLineCompletion::Literal;
            };
            let argument_offset = arguments.as_ptr() as usize - text.as_ptr() as usize;
            let consumed = argument_offset + body_start;
            offset += consumed;
            text = &text[consumed..];
            continue;
        }
        if parsed.command.bar_policy == BarPolicy::Substitute
            || (list
                && (parsed.command.is_print()
                    || matches!(
                        parsed.command.name,
                        "delete"
                            | "yank"
                            | "move"
                            | "copy"
                            | "t"
                            | "normal"
                            | "quit"
                            | "undo"
                            | "undolist"
                            | "earlier"
                            | "later"
                            | "&"
                            | "~"
                    )))
        {
            return CommandLineCompletion::Literal;
        }
        return CommandLineCompletion::Unavailable;
    }
}
