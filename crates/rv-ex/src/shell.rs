use rv_engine::Editor;
use std::{
    ffi::OsString,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::PathBuf,
};

pub(crate) enum Expansion {
    Ready(OsString),
    Modify(PathBuf, String),
}

pub(crate) fn expand(
    editor: &Editor,
    command: &str,
    resolved: &[PathBuf],
) -> Result<Expansion, String> {
    let bytes = command.as_bytes();
    let mut at = 0;
    let mut output = Vec::new();
    let mut resolved = resolved.iter();
    while at < bytes.len() {
        let token = match bytes[at] {
            b'%' | b'#' => Some((1, None)),
            b'<' => [
                "<cfile>", "<cword>", "<cWORD>", "<afile>", "<abuf>", "<amatch>", "<sfile>",
                "<slnum>", "<sflnum>", "<SID>",
            ]
            .iter()
            .find(|name| command[at..].starts_with(**name))
            .map(|name| (name.len(), Some(*name))),
            _ => None,
        };
        let Some((mut used, token)) = token else {
            output.push(bytes[at]);
            at += 1;
            continue;
        };
        if at > 0 && bytes[at - 1] == b'\\' {
            output.pop();
            output.extend_from_slice(&bytes[at..at + used]);
            at += used;
            continue;
        }
        let mut unnamed = false;
        let mut value = if let Some(name) = token {
            match name {
                "<cfile>" | "<cword>" | "<cWORD>" => cursor_token(editor, name)?,
                _ => return Err(format!("{name}を展開するコンテキストがありません")),
            }
        } else {
            let name = bytes[at] as char;
            if name == '#'
                && command[at + 1..].strip_prefix('<').is_some_and(|rest| {
                    rest.bytes()
                        .take_while(u8::is_ascii_digit)
                        .any(|byte| byte != b'0')
                })
            {
                return Err("参照するoldfilesの履歴がありません".into());
            }
            let buffer;
            let path = if name == '#' && bytes.get(at + used).is_some_and(u8::is_ascii_digit) {
                let mut number = 0u32;
                while let Some(&digit) = bytes.get(at + used).filter(|byte| byte.is_ascii_digit()) {
                    number = number
                        .checked_mul(10)
                        .and_then(|n| n.checked_add(u32::from(digit - b'0')))
                        .ok_or("バッファ番号が大きすぎます")?;
                    used += 1;
                }
                if number == 0 {
                    buffer = editor.ex_filename_buffer('#');
                    editor.ex_filename('#')
                } else {
                    buffer = editor.buffer_id_by_number(number);
                    editor.buffer_name_by_number(number)
                }
            } else {
                buffer = editor.ex_filename_buffer(name);
                editor.ex_filename(name)
            };
            if buffer.is_none() {
                return Err("展開するファイル名がありません".into());
            }
            unnamed = path.is_none();
            path.map_or_else(Vec::new, |path| path.as_os_str().as_bytes().to_vec())
        };
        let suffix = if matches!(token, Some("<cword>" | "<cWORD>")) {
            ""
        } else {
            &command[at + used..]
        };
        if suffix.starts_with('<') {
            let tail = value
                .iter()
                .rposition(|&byte| byte == b'/')
                .map_or(0, |n| n + 1);
            if let Some(dot) = value
                .iter()
                .rposition(|&byte| byte == b'.')
                .filter(|&dot| dot >= tail)
            {
                value.truncate(dot);
            }
            if unnamed || value.is_empty() {
                return Err("ファイル名の展開結果が空です".into());
            }
            append(&mut output, &value);
            at += used + 1;
            continue;
        }
        let mut io_used = usize::from(suffix.starts_with(":p")) * 2;
        while suffix
            .as_bytes()
            .get(io_used..io_used + 2)
            .is_some_and(|pair| pair[0] == b':' && b".~8".contains(&pair[1]))
        {
            io_used += 2;
        }
        if unnamed && !(suffix.starts_with(":p") && suffix[io_used..].starts_with(":h")) {
            return Err("無名バッファのファイル名には:p:hが必要です".into());
        }
        if io_used > 0 {
            let Some(path) = resolved.next() else {
                return Ok(Expansion::Modify(
                    OsString::from_vec(value).into(),
                    suffix[..io_used].into(),
                ));
            };
            value = path.as_os_str().as_bytes().to_vec();
        }
        let suffix = &suffix[io_used..];
        let (mut value, lexical_used) = crate::filename::lexical_modifiers_bytes(&value, suffix);
        let suffix = &suffix[lexical_used..];
        let quote_used = if suffix.starts_with(":S") {
            let mut quoted = vec![b'\''];
            for byte in value {
                if byte == b'\'' {
                    quoted.extend_from_slice(b"'\\''");
                } else {
                    quoted.push(byte);
                }
            }
            quoted.push(b'\'');
            value = quoted;
            2
        } else {
            0
        };
        if value.is_empty() {
            return Err("ファイル名の展開結果が空です".into());
        }
        append(&mut output, &value);
        at += used + io_used + lexical_used + quote_used;
    }
    Ok(Expansion::Ready(OsString::from_vec(output)))
}

fn append(output: &mut Vec<u8>, value: &[u8]) {
    for &byte in value {
        if byte == b'!' {
            output.push(b'\\');
        }
        output.push(byte);
    }
}

fn cursor_token(editor: &Editor, kind: &str) -> Result<Vec<u8>, String> {
    let (row, col) = editor.cursor();
    let line = editor.buffer().line_content(row).expect("cursor line");
    let chars: Vec<_> = line.char_indices().collect();
    let (start, end) = if kind == "<cfile>" {
        let file = |c: char| c.is_alphanumeric() || c as u32 >= 0x80 || "_/.-+~,#$%=".contains(c);
        let url = |at: usize| {
            chars.get(at).is_some_and(|item| item.1 == ':')
                && chars.get(at + 1).is_some_and(|item| item.1 == '/')
                && chars.get(at + 2).is_some_and(|item| item.1 == '/')
        };
        let at = chars
            .iter()
            .position(|&(byte, c)| byte >= col && file(c))
            .ok_or("カーソル位置に展開するファイル名がありません")?;
        let mut start = at;
        while start > 0 && (file(chars[start - 1].1) || url(start - 1)) {
            start -= 1;
        }
        let mut end = start;
        let mut in_type = true;
        let mut is_url = false;
        while let Some(&(_, c)) = chars.get(end) {
            let escaped_space = c == '\\' && chars.get(end + 1).is_some_and(|item| item.1 == ' ');
            if !(file(c) || escaped_space || url(end) || (is_url && ":?&=".contains(c))) {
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
            .ok_or("カーソル位置に展開する語がありません")?;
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
