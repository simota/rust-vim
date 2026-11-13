use rv_engine::CommandLineCompletion;

pub(super) fn complete(
    command: &str,
    force: bool,
    mut text: &str,
    mut start: usize,
) -> CommandLineCompletion {
    while text.starts_with("++") {
        let end = crate::file_option_word_end(text);
        if end == text.len() {
            return CommandLineCompletion::Unavailable;
        }
        let rest = text[end..].trim_start_matches([' ', '\t']);
        start += text.len() - rest.len();
        text = rest;
    }
    if (command == "read" && force)
        || (matches!(command, "write" | "read") && text.starts_with('!'))
    {
        return CommandLineCompletion::Unavailable;
    }
    if command == "write" && text.starts_with('>') {
        let end = if text.starts_with(">>") { 2 } else { 1 };
        let rest = text[end..].trim_start_matches([' ', '\t']);
        start += text.len() - rest.len();
        text = rest;
    }
    if command == "edit" && text.starts_with('+') {
        let end = crate::file_option_word_end(text);
        if end == text.len() {
            return CommandLineCompletion::Unavailable;
        }
        let rest = text[end..].trim_start_matches([' ', '\t']);
        start += text.len() - rest.len();
        text = rest;
    }
    // #TODO(agent): UNVERIFIED isfname-dependent delimiter skips and remaining +command/backtick contexts.
    let mut word = 0;
    let mut in_quote = false;
    let mut quoted_word = None;
    let mut chars = text.char_indices();
    while let Some((at, c)) = chars.next() {
        if c == '\\' && !chars.as_str().is_empty() {
            chars.next();
        } else if c == '`' {
            if !in_quote {
                word = at;
                quoted_word = Some(at + 1);
            }
            in_quote = !in_quote;
        } else if matches!(c, ' ' | '\t' | '|' | '\n' | '"') {
            if in_quote {
                quoted_word = Some(at + c.len_utf8());
            } else {
                word = at + c.len_utf8();
            }
        }
    }
    if in_quote {
        word = quoted_word.expect("open filename quote");
    }
    CommandLineCompletion::Files {
        start: start + word,
        pattern: text[word..].into(),
    }
}
