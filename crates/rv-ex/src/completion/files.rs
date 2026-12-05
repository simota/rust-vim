use crate::{CommandDef, CommandFlags};
use rv_engine::{
    ByteText, CommandLineCompletion, Editor, FilenameCharacters, IdentifierCharacters, OptionValue,
};

pub(super) enum Context {
    Completion(CommandLineCompletion),
    Command(usize),
}
/// `+cmd` before the filenames (Vim's `EX_CMDARG`). `:badd` and `:balt` take
/// `+lnum` instead, handled in [`complete`].
fn takes_plus_command(command: &CommandDef) -> bool {
    command.has(CommandFlags::CMDARG) && !command.is_buffer_add()
}
pub(super) fn has_plus_command(command: &CommandDef, text: &str) -> bool {
    takes_plus_command(command) && skip_initial_option(text).starts_with('+')
}
pub(super) fn is_shell_context(command: &str, force: bool, text: &str) -> bool {
    command == "!"
        || (command == "read" && force)
        || (matches!(command, "write" | "read") && skip_initial_option(text).starts_with('!'))
}
fn skip_initial_option(text: &str) -> &str {
    if text.starts_with("++") {
        let end = text
            .find(|c: char| matches!(c, '\t'..='\r' | ' '))
            .unwrap_or(text.len());
        text[end..].trim_start_matches([' ', '\t'])
    } else {
        text
    }
}

pub(super) fn complete(
    editor: &Editor,
    definition: &CommandDef,
    force: bool,
    original: &ByteText,
    mut start: usize,
) -> Context {
    let command = definition.name;
    let arguments = &original.as_str()[start..];
    let shell = is_shell_context(command, force, arguments);
    if command == "!" {
        start += arguments.len() - arguments.trim_start_matches([' ', '\t']).len();
    } else if definition.has(CommandFlags::ARGOPT) {
        start += arguments.len() - skip_initial_option(arguments).len();
    }
    let mut text = original.slice(start..original.len());
    if matches!(command, "badd" | "balt") && text.as_str().starts_with('+') {
        let end = crate::plus_command_word_end(text.as_str());
        if end == text.len() {
            return Context::Completion(CommandLineCompletion::Literal);
        }
        skip_prefix(&mut text, &mut start, end);
    }
    // Vim consumes a second bang here for completion. Execution may use it for shell history.
    let skip_bang = command != "!" || original.as_str()[..start].ends_with('!');
    if shell && skip_bang && text.as_str().starts_with('!') {
        skip_prefix(&mut text, &mut start, 1);
    }
    if !shell && command == "write" && text.as_str().starts_with('>') {
        let end = if text.as_str().starts_with(">>") {
            2
        } else {
            1
        };
        skip_prefix(&mut text, &mut start, end);
    }
    let plus_command = takes_plus_command(definition) && text.as_str().starts_with('+');
    if plus_command {
        let end = crate::plus_command_word_end(text.as_str());
        if end == text.len() {
            return Context::Command(start + 1);
        }
        skip_prefix(&mut text, &mut start, end);
        if let Some((at, terminator)) = crate::file_argument_separator(text.as_str()) {
            return if terminator == '"' {
                Context::Completion(CommandLineCompletion::Literal)
            } else {
                Context::Command(start + at + 1)
            };
        }
    }
    let OptionValue::Str(setting) = editor.option("isfname").expect("isfname option") else {
        unreachable!("isfname type")
    };
    let table = FilenameCharacters::parse(setting).expect("validated isfname");
    let mut units = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let (value, length) = text.raw_utf8_at(at).unwrap_or_else(|| {
            let c = text.as_str()[at..].chars().next().unwrap();
            (
                text.raw_byte_at(at).map_or(c as u32, u32::from),
                c.len_utf8(),
            )
        });
        units.push((at, at + length, value));
        at += length;
    }
    // #TODO(agent): UNVERIFIED remaining quote/input-source and inherited producer intersections.
    let mut word = 0;
    let mut in_quote = false;
    let mut quoted_word = None;
    let mut index = 0;
    while let Some(&(at, end, c)) = units.get(index) {
        if c == u32::from(b'\\') && index + 1 < units.len() {
            index += 2;
            continue;
        }
        if c == u32::from(b'`') {
            if !in_quote {
                word = at;
                quoted_word = Some(end);
            }
            in_quote = !in_quote;
        } else if [b' ', b'\t', b'|', b'\n', b'"']
            .into_iter()
            .any(|v| u32::from(v) == c)
        {
            let mut next = index;
            while let Some(&(_, _, c)) = units.get(next) {
                if table.contains(c) || b"*?[{`'$]".iter().any(|v| u32::from(*v) == c) {
                    break;
                }
                next += 1;
            }
            let at = units.get(next).map_or(text.len(), |u| u.0);
            if in_quote {
                quoted_word = Some(at);
            } else {
                word = at;
            }
            index = if next == index { index + 1 } else { next };
            continue;
        }
        index += 1;
    }
    if in_quote {
        word = quoted_word.expect("open filename quote");
    }
    let pattern = text.slice(word..text.len());
    let bytes = pattern.to_bytes();
    let OptionValue::Str(setting) = editor.option("isident").expect("isident option") else {
        unreachable!("isident type")
    };
    let identifiers = IdentifierCharacters::parse(setting).expect("validated isident");
    // Vim tests each byte after the dollar against the current identifier table.
    // #TODO(agent): UNVERIFIED additional raw/control identifier and input-source intersections.
    if bytes.first() == Some(&b'$')
        && bytes[1..]
            .iter()
            .all(|b| identifiers.contains(u32::from(*b)))
    {
        return Context::Completion(CommandLineCompletion::EnvironmentNames {
            start: start + word + 1,
            pattern: pattern.slice(1..pattern.len()),
        });
    }
    if shell {
        return Context::Completion(CommandLineCompletion::ShellFiles {
            start: start + word,
            pattern: text.slice(word..text.len()),
            executables: word == 0,
        });
    }
    Context::Completion(CommandLineCompletion::Files {
        start: start + word,
        pattern: text.slice(word..text.len()),
    })
}
fn skip_prefix(text: &mut ByteText, start: &mut usize, end: usize) {
    let rest = text.as_str()[end..].trim_start_matches([' ', '\t']);
    let used = text.len() - rest.len();
    *text = text.slice(used..text.len());
    *start += used;
}
