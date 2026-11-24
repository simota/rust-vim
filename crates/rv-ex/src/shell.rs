use rv_engine::Editor;
use std::{
    borrow::Cow,
    ffi::OsString,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::PathBuf,
};

pub(crate) enum Expansion {
    Ready(OsString, Option<String>),
    Modify(PathBuf, String),
    Environment(PathBuf),
}

pub(crate) fn expand(
    editor: &Editor,
    source: &rv_engine::ByteText,
    resolved: &[PathBuf],
) -> Result<Expansion, String> {
    let source = unquote_line_breaks(source);
    let source = source.as_ref();
    let command = source.as_str();
    let bytes = command.as_bytes();
    let mut at = 0;
    let mut output = Vec::new();
    let mut diagnostic = None;
    let mut resolved = resolved.iter();
    while at < bytes.len() {
        let token = match bytes[at] {
            b'%' | b'#' => Some((1, None)),
            b'<' => {
                crate::filename::variable_at(&command[at..]).map(|name| (name.len(), Some(name)))
            }
            _ => None,
        };
        let Some((mut used, token)) = token else {
            if let Some(raw) = source.raw_byte_at(at) {
                output.push(raw);
                at += command[at..].chars().next().unwrap().len_utf8();
            } else {
                output.push(bytes[at]);
                at += 1;
            }
            continue;
        };
        if at > 0 && bytes[at - 1] == b'\\' {
            output.pop();
            output.extend_from_slice(&bytes[at..at + used]);
            at += used;
            continue;
        }
        let argument_list = command[at..].starts_with("##");
        let mut unnamed = false;
        let value = if argument_list {
            used = 2;
            crate::filename::argument_list(editor)?
        } else if let Some((index, count)) = crate::filename::oldfile_reference(&command[at..]) {
            used = count;
            crate::filename::oldfile_name(editor, index)?.to_vec()
        } else if let Some(name) = token {
            crate::filename::expand_variable(editor, name)?
        } else {
            let name = bytes[at] as char;
            let buffer;
            let (number, digits) = if name == '#' {
                crate::filename::filename_number(&command[at + used..])
            } else {
                (0, 0)
            };
            used += digits;
            let path = if number == 0 {
                buffer = editor.ex_filename_buffer(name);
                editor.ex_filename(name)
            } else {
                buffer = editor.buffer_id_by_number(number as u32);
                editor.buffer_name_by_number(number as u32)
            };
            if buffer.is_none() {
                return Err(crate::filename::MISSING_ALTERNATE_FILENAME.into());
            }
            unnamed = path.is_none();
            path.map_or_else(Vec::new, |path| path.as_os_str().as_bytes().to_vec())
        };
        let suffix = if token.is_some_and(crate::filename::is_cursor_text) {
            ""
        } else {
            &command[at + used..]
        };
        let (value, modifiers_used) = if suffix.starts_with('<') {
            let value = crate::filename::without_extension(value);
            if unnamed {
                return Err(crate::filename::UNNAMED_FILENAME.into());
            }
            if value.is_empty() {
                return Err(crate::filename::EMPTY_FILENAME.into());
            }
            (value, 1)
        } else if argument_list {
            (value, 0)
        } else {
            match crate::filename::modify(
                editor,
                &value,
                &crate::text_part(source, suffix),
                &mut resolved,
                unnamed,
            )? {
                crate::filename::Modified::Ready(value, used, message) => {
                    diagnostic = message.map(|diagnostic| diagnostic.message).or(diagnostic);
                    (value, used)
                }
                crate::filename::Modified::Io(path, modifiers) => {
                    return Ok(Expansion::Modify(path, modifiers));
                }
            }
        };
        let value = match crate::filename::expand_replacement_environment(value, &mut resolved) {
            Ok(expanded) => expanded,
            Err(path) => return Ok(Expansion::Environment(path)),
        };
        append(&mut output, &value);
        at += used + modifiers_used;
    }
    Ok(Expansion::Ready(OsString::from_vec(output), diagnostic))
}

fn unquote_line_breaks(source: &rv_engine::ByteText) -> Cow<'_, rv_engine::ByteText> {
    let breaks = source.as_str().match_indices("\\\n");
    if breaks.clone().next().is_none() {
        return Cow::Borrowed(source);
    }
    let mut command = rv_engine::ByteText::default();
    let mut start = 0;
    for (slash, _) in breaks {
        command.push_text(&source.slice(start..slash));
        start = slash + 1;
    }
    command.push_text(&source.slice(start..source.len()));
    Cow::Owned(command)
}

fn append(output: &mut Vec<u8>, value: &[u8]) {
    for &byte in value {
        if byte == b'!' {
            output.push(b'\\');
        }
        output.push(byte);
    }
}

pub(crate) fn cursor_token(editor: &Editor, kind: &str) -> Result<Vec<u8>, String> {
    let (row, col) = editor.cursor();
    let line = editor.buffer().line_content(row).expect("cursor line");
    let chars: Vec<_> = line.char_indices().collect();
    let (start, end) = if kind == "<cfile>" {
        let Some(rv_engine::OptionValue::Str(value)) = editor.option("isfname") else {
            unreachable!("isfname option")
        };
        let filenames = rv_engine::FilenameCharacters::parse(value)?;
        let file = |byte, c: char| {
            filenames.contains(u32::from(
                line.raw_byte_at(byte)
                    .unwrap_or_else(|| c.encode_utf8(&mut [0; 4]).as_bytes()[0]),
            ))
        };
        let url = |at: usize| {
            chars.get(at).is_some_and(|item| item.1 == ':')
                && chars.get(at + 1).is_some_and(|item| item.1 == '/')
                && chars.get(at + 2).is_some_and(|item| item.1 == '/')
        };
        let at = chars
            .iter()
            .position(|&(byte, c)| byte >= col && file(byte, c))
            .ok_or("E446: No file name under cursor")?;
        let mut start = at;
        while start > 0 {
            let (byte, c) = chars[start - 1];
            if !(file(byte, c)
                || (c.len_utf8() > 1 && line.raw_byte_at(byte).is_none())
                || url(start - 1))
            {
                break;
            }
            start -= 1;
        }
        let mut end = start;
        let mut in_type = true;
        let mut is_url = false;
        while let Some(&(byte, c)) = chars.get(end) {
            let escaped_space = c == '\\' && chars.get(end + 1).is_some_and(|item| item.1 == ' ');
            if !(file(byte, c) || escaped_space || url(end) || (is_url && ":?&=".contains(c))) {
                break;
            }
            if c.is_ascii_alphabetic() {
                if in_type && url(end + 1) {
                    is_url = true;
                }
            } else {
                in_type = false;
            }
            end += 1 + usize::from(escaped_space);
        }
        (start, end)
    } else {
        let class = |at: usize| rv_engine::word_class(chars[at].1);
        let keyword = if kind == "<cword>" {
            chars
                .iter()
                .position(|&(byte, c)| byte >= col && rv_engine::word_class(c) >= 2)
        } else {
            None
        };
        let at = keyword
            .or_else(|| {
                chars
                    .iter()
                    .position(|&(byte, c)| byte >= col && rv_engine::word_class(c) != 0)
            })
            .ok_or("E348: No string under cursor")?;
        let mut start = at;
        let mut end = at + 1;
        let selected = class(at);
        while start > 0
            && if kind == "<cword>" {
                class(start - 1) == selected
            } else {
                class(start - 1) != 0
            }
        {
            start -= 1;
        }
        while end < chars.len()
            && if keyword.is_some() {
                class(end) == selected
            } else {
                class(end) != 0
            }
        {
            end += 1;
        }
        (start, end)
    };
    let mut value = Vec::new();
    for &(byte, c) in &chars[start..end] {
        if let Some(raw) = line.raw_byte_at(byte) {
            value.push(raw);
        } else {
            value.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
        }
    }
    if kind == "<cfile>"
        && value.len() > 2
        && value.last().is_some_and(|byte| b".,:;!".contains(byte))
        && value[value.len() - 2] != b'.'
    {
        value.pop();
    }
    Ok(value)
}
