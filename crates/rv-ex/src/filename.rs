use rv_engine::ByteText;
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
    used: usize,
}
fn substitution(source: &ByteText) -> Result<Option<Substitution>, String> {
    let suffix = source.as_str();
    let (global, start) = if suffix.starts_with(":gs") {
        (true, 3)
    } else if suffix.starts_with(":s") {
        (false, 2)
    } else {
        return Ok(None);
    };
    if source.raw_byte_at(start).is_some() {
        return Err("filename修飾子の区切りの原バイト処理は未対応です".into());
    }
    let Some(&separator) = suffix.as_bytes().get(start).filter(|byte| **byte != 0) else {
        return Ok(None);
    };
    let delimiter = char::from(separator);
    let Some(end_pattern) = suffix
        .char_indices()
        .find(|(at, c)| *at > start && *c == delimiter)
        .map(|(at, _)| at)
    else {
        return Ok(None);
    };
    let Some(end_replacement) = suffix
        .char_indices()
        .find(|(at, c)| *at > end_pattern && *c == delimiter)
        .map(|(at, _)| at)
    else {
        return Ok(None);
    };
    if ![start + 1, end_pattern + 1, end_replacement + 1]
        .iter()
        .all(|at| suffix.is_char_boundary(*at))
    {
        return Err("UTF-8の途中を区切るfilename置換は未対応です".into());
    }
    Ok(Some(Substitution {
        pattern: source.slice(start + 1..end_pattern),
        replacement: source.slice(end_pattern + 1..end_replacement),
        global,
        used: end_replacement + 1,
    }))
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
fn valid_unnamed(source: &ByteText) -> Result<bool, String> {
    let mut suffix = source.clone();
    let mut path = false;
    let mut head = false;
    loop {
        path |= suffix.as_str().starts_with(":p");
        let io = path_prefix(suffix.as_str());
        suffix = suffix.slice(io..suffix.len());
        head |= suffix.as_str().starts_with(":h");
        let (_, used) = lexical_modifiers_bytes(b"", suffix.as_str());
        suffix = suffix.slice(used..suffix.len());
        let Some(sub) = substitution(&suffix)? else {
            return Ok(path && head);
        };
        suffix = suffix.slice(sub.used..suffix.len());
    }
}
pub(crate) fn modify(
    editor: &rv_engine::Editor,
    name: &[u8],
    source: &ByteText,
    resolved: &mut std::slice::Iter<'_, std::path::PathBuf>,
    unnamed: bool,
) -> Result<Modified, String> {
    modify_with(
        name,
        source,
        resolved,
        unnamed,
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
    mut substitute: impl FnMut(
        &[u8],
        &ByteText,
        &ByteText,
        bool,
    ) -> Result<rv_engine::FilenameSubstitution, String>,
) -> Result<Modified, String> {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let suffix = source.as_str();
    if unnamed && !valid_unnamed(source)? {
        return Err("無名バッファのファイル名には:p:hが必要です".into());
    }
    let mut value = name.to_vec();
    let mut diagnostic = None;
    let mut used = 0;
    loop {
        let io = path_prefix(&suffix[used..]);
        if io > 0 {
            let Some(path) = resolved.next() else {
                return Ok(Modified::Io(
                    std::ffi::OsString::from_vec(value).into(),
                    suffix[used..used + io].into(),
                ));
            };
            value = path.as_os_str().as_bytes().to_vec();
            used += io;
        }
        let (next, lexical) = lexical_modifiers_bytes(&value, &suffix[used..]);
        value = next;
        used += lexical;
        let Some(sub) = substitution(&source.slice(used..source.len()))? else {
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
        used += sub.used;
    }
    if suffix[used..].starts_with(":S") {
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
        used += 2;
    }
    if value.is_empty() {
        return Err("ファイル名の展開結果が空です".into());
    }
    Ok(Modified::Ready(value, used, diagnostic))
}
