use crate::{BarPolicy, Cursor};
use rv_engine::{CommandLineCompletion, Editor, OptionValue};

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
fn commands(
    start: usize,
    prefix: &str,
    ignorecase: bool,
    smartcase: bool,
) -> CommandLineCompletion {
    let ignorecase = matching_case(prefix, ignorecase, smartcase);
    CommandLineCompletion::Matches {
        start,
        matches: include_str!("completion/commands.txt")
            .lines()
            .filter(|name| starts_with(name, prefix, ignorecase))
            .map(str::to_owned)
            .collect(),
    }
}
fn settings(
    arguments: &str,
    offset: usize,
    ignorecase: bool,
    smartcase: bool,
) -> CommandLineCompletion {
    let mut start = 0;
    let mut escaped = false;
    for (i, c) in arguments.char_indices() {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if matches!(c, ' ' | '\t') {
            start = i + c.len_utf8();
        }
    }
    let mut prefix = &arguments[start..];
    let boolean = if let Some(rest) = prefix.strip_prefix("no") {
        start += 2;
        prefix = rest;
        true
    } else if let Some(rest) = prefix.strip_prefix("inv") {
        start += 3;
        prefix = rest;
        true
    } else {
        false
    };
    if !prefix
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return CommandLineCompletion::Unavailable;
    }
    let ignorecase = matching_case(prefix, ignorecase, smartcase);
    CommandLineCompletion::Matches {
        start: offset + start,
        matches: include_str!("completion/options.tsv")
            .lines()
            .filter_map(|line| {
                let mut fields = line.split('\t');
                let name = fields.next()?;
                let short = fields.next()?;
                let is_bool = fields.next()? == "1";
                ((!boolean || is_bool)
                    && (starts_with(name, prefix, ignorecase)
                        || (!short.is_empty() && starts_with(short, prefix, ignorecase))))
                .then(|| name.to_owned())
            })
            .collect(),
    }
}

pub(super) fn complete(editor: &Editor, input: &str) -> CommandLineCompletion {
    let ignorecase = editor.option("ignorecase") == Some(&OptionValue::Bool(true));
    let smartcase = editor.option("smartcase") == Some(&OptionValue::Bool(true));
    let mut offset = 0;
    let mut text = input;
    loop {
        let mut cursor = Cursor {
            text,
            at: 0,
            saturate_line_numbers: true,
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
        let Ok(Some((parsed, remaining))) = crate::parse_next_for_execution(text) else {
            return CommandLineCompletion::Unavailable;
        };
        if parsed.terminator == Some('|') {
            offset += text.len() - remaining.len();
            text = remaining;
            continue;
        }
        if parsed.terminator == Some('"') {
            return CommandLineCompletion::Literal;
        }
        if matches!(parsed.command.name, "set" | "setlocal" | "setglobal") {
            let argument_offset = parsed.arguments.as_ptr() as usize - text.as_ptr() as usize;
            return settings(
                &text[argument_offset..],
                offset + argument_offset,
                ignorecase,
                smartcase,
            );
        }
        if parsed.command.bar_policy == BarPolicy::Substitute {
            return CommandLineCompletion::Literal;
        }
        return CommandLineCompletion::Unavailable;
    }
}
