use rv_engine::ByteText;

use crate::cursor_text::{self, CursorText};

const CURSOR_TOKENS: [&str; 4] = ["<cfile>", "<cword>", "<cWORD>", "<cexpr>"];
const CONTEXT_TOKENS: [(&str, &str); 8] = [
    (
        "<sfile>",
        "E498: no :source file name to substitute for \"<sfile>\"",
    ),
    ("<slnum>", "E842: no line number to use for \"<slnum>\""),
    ("<sflnum>", "E961: no line number to use for \"<sflnum>\""),
    ("<SID>", "E81: Using <SID> not in a script context"),
    (
        "<stack>",
        "E489: no call stack to substitute for \"<stack>\"",
    ),
    (
        "<afile>",
        "E495: no autocommand file name to substitute for \"<afile>\"",
    ),
    (
        "<abuf>",
        "E496: no autocommand buffer number to substitute for \"<abuf>\"",
    ),
    (
        "<amatch>",
        "E497: no autocommand match name to substitute for \"<amatch>\"",
    ),
];

pub(crate) fn variable_at(text: &str) -> Option<&'static str> {
    CURSOR_TOKENS
        .into_iter()
        .chain(CONTEXT_TOKENS.into_iter().map(|(token, _)| token))
        .find(|token| text.starts_with(token))
}

pub(crate) fn is_cursor_text(token: &str) -> bool {
    matches!(token, "<cword>" | "<cWORD>" | "<cexpr>")
}

pub(crate) fn expand_variable(editor: &rv_engine::Editor, token: &str) -> Result<Vec<u8>, String> {
    use std::os::unix::ffi::OsStrExt;
    match token {
        "<cfile>" => return cursor_text::filename_under_cursor(editor),
        "<cword>" => return cursor_text::under_cursor(editor, CursorText::Word),
        "<cWORD>" => return cursor_text::under_cursor(editor, CursorText::NonWhite),
        "<cexpr>" => return cursor_text::under_cursor(editor, CursorText::Expression),
        _ => {}
    }
    let source = editor.active_startup_source();
    let value = match token {
        "<sfile>" => source.map(|(path, _)| path.as_os_str().as_bytes().to_vec()),
        "<slnum>" | "<sflnum>" => source.map(|(_, line)| line.to_string().into_bytes()),
        "<SID>" => editor
            .active_startup_script_id()
            .map(|id| format!("<SNR>{id}_").into_bytes()),
        "<stack>" => source.map(|(path, line)| {
            let mut value = path.as_os_str().as_bytes().to_vec();
            value.extend_from_slice(format!("[{line}]").as_bytes());
            value
        }),
        _ => None,
    };
    value.ok_or_else(|| {
        CONTEXT_TOKENS
            .iter()
            .find(|(name, _)| *name == token)
            .expect("recognized filename variable")
            .1
            .into()
    })
}

pub(crate) const EMPTY_FILENAME: &str = "E500: Evaluates to an empty string";
pub(crate) const MISSING_ALTERNATE_FILENAME: &str =
    "E194: No alternate file name to substitute for '#'";
pub(crate) const UNNAMED_FILENAME: &str =
    "E499: Empty file name for '%' or '#', only works with \":p:h\"";

pub(crate) fn report_expansion_error(editor: &mut rv_engine::Editor, error: &str) {
    if error.starts_with("E194:")
        || error.starts_with("E499:")
        || error.starts_with("E684: ")
        || CONTEXT_TOKENS
            .iter()
            .any(|(_, diagnostic)| *diagnostic == error)
        || matches!(
            error,
            EMPTY_FILENAME | "E446: No file name under cursor" | "E348: No string under cursor"
        )
    {
        crate::address::report_error(editor, error);
    }
}

pub(crate) fn argument_list(editor: &rv_engine::Editor) -> Result<Vec<u8>, String> {
    use std::os::unix::ffi::OsStrExt;
    let mut result = Vec::new();
    for argument in editor.startup_arguments() {
        if !result.is_empty() {
            result.push(b' ');
        }
        for &byte in argument.as_os_str().as_bytes() {
            if matches!(byte, b' ' | b'\\' | b'`') {
                result.push(b'\\');
            }
            result.push(byte);
        }
    }
    if result.is_empty() {
        return Err(EMPTY_FILENAME.into());
    }
    Ok(result)
}

pub(crate) fn expand_replacement_environment<'a>(
    value: Vec<u8>,
    resolved: &mut impl Iterator<Item = &'a std::path::PathBuf>,
) -> Result<Vec<u8>, std::path::PathBuf> {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    if !value.contains(&b'$')
        && !value.starts_with(b"~")
        && !value
            .windows(2)
            .any(|pair| matches!(pair, [b' ' | b'\t' | b',', b'~']))
    {
        return Ok(value);
    }
    match resolved.next() {
        Some(path) => Ok(path.as_os_str().as_bytes().to_vec()),
        None => Err(std::ffi::OsString::from_vec(value).into()),
    }
}

pub(crate) fn unquote_argument_list(value: Vec<u8>) -> Vec<u8> {
    let mut result = Vec::with_capacity(value.len());
    let mut bytes = value.into_iter();
    while let Some(byte) = bytes.next() {
        result.push(if byte == b'\\' {
            bytes.next().unwrap_or(byte)
        } else {
            byte
        });
    }
    result
}

pub(crate) fn filename_number(suffix: &str) -> (i32, usize) {
    let tail = suffix.trim_start_matches([' ', '\t', '\n', '\r', '\u{b}', '\u{c}']);
    let sign = usize::from(tail.starts_with(['+', '-']));
    let digits = tail[sign..].bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return (0, 0);
    }
    let number = tail[..sign + digits]
        .parse::<i64>()
        .unwrap_or(if tail.starts_with('-') {
            i64::MIN
        } else {
            i64::MAX
        });
    // Vim reads a long but narrows it to its signed buffer-number type.
    // The numeric conversion skips whitespace and accepts '+'. Vim's
    // token scanner advances only over an initial '-' and adjacent digits.
    let minus = usize::from(suffix.starts_with('-'));
    let used = minus
        + suffix[minus..]
            .bytes()
            .take_while(u8::is_ascii_digit)
            .count();
    (number as i32, used)
}

pub(crate) fn oldfile_reference(text: &str) -> Option<(i32, usize)> {
    let (index, used) = filename_number(text.strip_prefix("#<")?);
    (index != 0).then_some((index, 2 + used))
}

pub(crate) fn oldfile_name(editor: &rv_engine::Editor, index: i32) -> Result<&[u8], String> {
    use std::os::unix::ffi::OsStrExt;
    editor
        .oldfile(index)
        .map(|name| name.as_os_str().as_bytes())
        .ok_or_else(|| format!("E684: list index out of range: {index}"))
}

pub(crate) fn without_extension(mut value: Vec<u8>) -> Vec<u8> {
    let tail = value
        .iter()
        .rposition(|&byte| byte == b'/')
        .map_or(0, |at| at + 1);
    if let Some(dot) = value
        .iter()
        .rposition(|&byte| byte == b'.')
        .filter(|&dot| dot >= tail)
    {
        value.truncate(dot);
    }
    value
}
pub fn escape_completion_shell_filename(
    value: &rv_engine::ByteText,
    shell: &std::path::Path,
) -> rv_engine::ByteText {
    use std::os::unix::ffi::OsStrExt;
    let bytes = value.to_bytes();
    let mut escaped = Vec::with_capacity(bytes.len());
    if bytes.starts_with(b"+") || bytes.starts_with(b">") || bytes == b"-" {
        escaped.push(b'\\');
    }
    let csh = shell
        .file_name()
        .is_some_and(|name| name.as_bytes().windows(3).any(|w| w == b"csh"));
    for byte in bytes {
        if b" \t\n*?[{`$\\%#'\"|!<>();&".contains(&byte) {
            escaped.push(b'\\');
        }
        if csh && byte == b'!' {
            escaped.push(b'\\');
        }
        escaped.push(byte);
    }
    rv_engine::ByteText::from_bytes(&escaped)
}

pub fn escape_completion_filename(value: &rv_engine::ByteText) -> rv_engine::ByteText {
    let bytes = value.to_bytes();
    let mut escaped = Vec::with_capacity(bytes.len());
    if bytes.starts_with(b"+") || bytes.starts_with(b">") || bytes == b"-" {
        escaped.push(b'\\');
    }
    for byte in bytes {
        if b" \t\n*?[{`$\\%#'\"|!<".contains(&byte) {
            escaped.push(b'\\');
        }
        escaped.push(byte);
    }
    rv_engine::ByteText::from_bytes(&escaped)
}

/// Vimの順序制約に従い、文字列だけで解決できる修飾子を消費する。
pub(crate) fn lexical_modifiers_bytes(name: &[u8], modifiers: &str) -> (Vec<u8>, usize) {
    let mut name = name.to_vec();
    let mut used = 0;
    while modifiers[used..].starts_with(":h") {
        used += 2;
        name = match name.iter().rposition(|&b| b == b'/') {
            Some(at) => {
                let end = name[..at]
                    .iter()
                    .rposition(|&b| b != b'/')
                    .map_or(0, |n| n + 1);
                let head = &name[..end];
                if head.is_empty() {
                    b"/".to_vec()
                } else {
                    head.to_vec()
                }
            }
            None => b".".to_vec(),
        };
    }
    if modifiers[used..].starts_with(":8") {
        used += 2;
    }
    let tail = name.iter().rposition(|&b| b == b'/').map_or(0, |at| at + 1);
    let mut start = 0;
    let mut end = name.len();
    if modifiers[used..].starts_with(":t") {
        used += 2;
        start = tail;
    }
    while modifiers[used..].starts_with(":e") || modifiers[used..].starts_with(":r") {
        let extension = modifiers.as_bytes()[used + 1] == b'e';
        let search_end = if extension && start > tail {
            start - 1
        } else {
            end
        };
        let dot = name[..search_end]
            .iter()
            .rposition(|&b| b == b'.')
            .filter(|&at| at > tail);
        if extension {
            if let Some(dot) = dot {
                start = dot + 1;
            } else if start <= tail {
                end = start;
            }
        } else if let Some(dot) = dot.filter(|&at| at > start.max(tail)) {
            end = dot;
        }
        used += 2;
    }
    (name[start..end].to_vec(), used)
}

pub(crate) enum Modified {
    Ready(Vec<u8>, usize, Option<rv_engine::FilenameDiagnostic>),
    Io(std::path::PathBuf, String),
}
struct Substitution {
    pattern: ByteText,
    replacement: ByteText,
    global: bool,
    used_bytes: usize,
}
fn delimiter_at(source: &[u8], delimiter: u8) -> Option<usize> {
    if delimiter < 0x80 {
        return source
            .iter()
            .take_while(|byte| **byte != 0)
            .position(|byte| *byte == delimiter);
    }
    let text = ByteText::from_bytes(source);
    let mut at = 0;
    while at < text.len() {
        if let Some((value, width)) = text.raw_utf8_at(at) {
            if value == u32::from(delimiter) {
                return Some(text.native_offset(at));
            }
            at += width;
        } else {
            let c = text.as_str()[at..].chars().next().unwrap();
            if text.raw_byte_at(at).is_none() {
                if c == '\0' {
                    return None;
                }
                if u32::from(c) == u32::from(delimiter) {
                    return Some(text.native_offset(at));
                }
            }
            at += c.len_utf8();
        }
    }
    None
}
fn substitution(source: &[u8]) -> Option<Substitution> {
    let (global, start) = if source.starts_with(b":gs") {
        (true, 3)
    } else if source.starts_with(b":s") {
        (false, 2)
    } else {
        return None;
    };
    let &separator = source.get(start).filter(|byte| **byte != 0)?;
    let end_pattern = start + 1 + delimiter_at(&source[start + 1..], separator)?;
    let end_replacement = end_pattern + 1 + delimiter_at(&source[end_pattern + 1..], separator)?;
    Some(Substitution {
        pattern: ByteText::from_bytes(&source[start + 1..end_pattern]),
        replacement: ByteText::from_bytes(&source[end_pattern + 1..end_replacement]),
        global,
        used_bytes: end_replacement + 1,
    })
}
fn finish_modifiers(
    source: &ByteText,
    mut value: Vec<u8>,
    used_bytes: usize,
    diagnostic: Option<rv_engine::FilenameDiagnostic>,
) -> Modified {
    let mut native = 0;
    for (at, c) in source.as_str().char_indices() {
        if native == used_bytes {
            return Modified::Ready(value, at, diagnostic);
        }
        let width = c.len_utf8();
        let native_width = if source.raw_byte_at(at).is_some() {
            1
        } else {
            width
        };
        if native + native_width > used_bytes {
            value.extend_from_slice(
                &source.as_str().as_bytes()[at + used_bytes - native..at + width],
            );
            return Modified::Ready(value, at + width, diagnostic);
        }
        native += native_width;
    }
    Modified::Ready(value, source.len(), diagnostic)
}
fn path_prefix(suffix: &str) -> usize {
    let mut used = usize::from(suffix.starts_with(":p")) * 2;
    while suffix
        .as_bytes()
        .get(used..used + 2)
        .is_some_and(|pair| pair[0] == b':' && b".~8".contains(&pair[1]))
    {
        used += 2;
    }
    used
}
fn valid_unnamed(source: &ByteText) -> bool {
    let suffix = source.to_bytes();
    let mut used = 0;
    let mut path = false;
    let mut head = false;
    loop {
        let text = ByteText::from_bytes(&suffix[used..]);
        path |= text.as_str().starts_with(":p");
        used += path_prefix(text.as_str());
        head |= suffix[used..].starts_with(b":h");
        let text = ByteText::from_bytes(&suffix[used..]);
        let (_, lexical) = lexical_modifiers_bytes(b"", text.as_str());
        used += lexical;
        let Some(sub) = substitution(&suffix[used..]) else {
            return path && head;
        };
        used += sub.used_bytes;
    }
}
pub(crate) fn modify(
    editor: &rv_engine::Editor,
    name: &[u8],
    source: &ByteText,
    resolved: &mut std::slice::Iter<'_, std::path::PathBuf>,
    unnamed: bool,
) -> Result<Modified, String> {
    let Some(rv_engine::OptionValue::Str(shell)) = editor.option("shell") else {
        unreachable!("shell option type");
    };
    modify_with(
        name,
        source,
        resolved,
        unnamed,
        shell,
        |name, pattern, replacement, global| {
            rv_engine::Editor::substitute_filename_text(
                name,
                pattern,
                replacement,
                global,
                matches!(
                    editor.option("ignorecase"),
                    Some(rv_engine::OptionValue::Bool(true))
                ),
            )
        },
    )
}

pub(crate) fn modify_with(
    name: &[u8],
    source: &ByteText,
    resolved: &mut std::slice::Iter<'_, std::path::PathBuf>,
    unnamed: bool,
    shell: &std::ffi::OsStr,
    mut substitute: impl FnMut(
        &[u8],
        &ByteText,
        &ByteText,
        bool,
    ) -> Result<rv_engine::FilenameSubstitution, String>,
) -> Result<Modified, String> {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let suffix = source.to_bytes();
    if unnamed && !valid_unnamed(source) {
        return Err(UNNAMED_FILENAME.into());
    }
    let mut value = name.to_vec();
    let mut diagnostic = None;
    let mut used = 0;
    loop {
        let text = ByteText::from_bytes(&suffix[used..]);
        let io = path_prefix(text.as_str());
        if io > 0 {
            let Some(path) = resolved.next() else {
                return Ok(Modified::Io(
                    std::ffi::OsString::from_vec(value).into(),
                    text.as_str()[..io].into(),
                ));
            };
            value = path.as_os_str().as_bytes().to_vec();
            used += io;
        }
        let text = ByteText::from_bytes(&suffix[used..]);
        let (next, lexical) = lexical_modifiers_bytes(&value, text.as_str());
        value = next;
        used += lexical;
        let Some(sub) = substitution(&suffix[used..]) else {
            break;
        };
        let result = substitute(&value, &sub.pattern, &sub.replacement, sub.global)?;
        value = result.value;
        diagnostic = result
            .diagnostic
            .map(|message| rv_engine::FilenameDiagnostic {
                message,
                display: result.native_diagnostic,
            })
            .or(diagnostic);
        used += sub.used_bytes;
    }
    if suffix[used..].starts_with(b":S") {
        value = quote_for_shell(&value, shell);
        used += 2;
    }
    if value.is_empty() {
        return Err(EMPTY_FILENAME.into());
    }
    Ok(finish_modifiers(source, value, used, diagnostic))
}

fn quote_for_shell(value: &[u8], shell: &std::ffi::OsStr) -> Vec<u8> {
    let tail = shell
        .as_encoded_bytes()
        .rsplit(|&byte| byte == b'/')
        .next()
        .expect("shell option has a tail");
    let contains = |name: &[u8]| tail.windows(name.len()).any(|part| part == name);
    let (csh, fish, powershell) = (contains(b"csh"), contains(b"fish"), contains(b"pwsh"));
    let mut quoted = Vec::with_capacity(value.len() + 2);
    quoted.push(b'\'');
    for &byte in value {
        match byte {
            b'\'' if powershell => quoted.extend_from_slice(b"''"),
            b'\'' => quoted.extend_from_slice(b"'\\''"),
            _ => {
                if fish && byte == b'\\' || csh && matches!(byte, b'!' | b'\n') {
                    quoted.push(b'\\');
                }
                quoted.push(byte);
            }
        }
    }
    quoted.push(b'\'');
    quoted
}
