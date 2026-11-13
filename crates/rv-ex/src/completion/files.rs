use rv_engine::{ByteText, CommandLineCompletion, Editor, FilenameCharacters, OptionValue};

pub(super) fn complete(
    editor: &Editor,
    command: &str,
    force: bool,
    mut text: ByteText,
    mut start: usize,
) -> CommandLineCompletion {
    if text.as_str().starts_with("++") {
        let end = text
            .as_str()
            .find(|c: char| matches!(c, '\t'..='\r' | ' '))
            .unwrap_or(text.len());
        skip_prefix(&mut text, &mut start, end);
    }
    if (command == "read" && force)
        || (matches!(command, "write" | "read") && text.as_str().starts_with('!'))
    {
        return CommandLineCompletion::Unavailable;
    }
    if command == "write" && text.as_str().starts_with('>') {
        let end = if text.as_str().starts_with(">>") {
            2
        } else {
            1
        };
        skip_prefix(&mut text, &mut start, end);
    }
    if command == "edit" && text.as_str().starts_with('+') {
        let end = crate::file_option_word_end(text.as_str());
        if end == text.len() {
            return CommandLineCompletion::Unavailable;
        }
        skip_prefix(&mut text, &mut start, end);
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
    // #TODO(agent): UNVERIFIED completion inside +command and remaining quote/input-source intersections.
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
    CommandLineCompletion::Files {
        start: start + word,
        pattern: text.slice(word..text.len()),
    }
}
fn skip_prefix(text: &mut ByteText, start: &mut usize, end: usize) {
    let rest = text.as_str()[end..].trim_start_matches([' ', '\t']);
    let used = text.len() - rest.len();
    *text = text.slice(used..text.len());
    *start += used;
}
