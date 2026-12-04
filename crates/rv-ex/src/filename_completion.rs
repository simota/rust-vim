use rv_engine::{ByteText, Editor, FilenameCompletionExpression};
use std::{
    ffi::OsStr,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

/// [`expand_completion_filename_pattern_with_shell`] with `sh` quoting rules.
/// The editor passes its `shell` option to the `_with_shell` form instead.
pub fn expand_completion_filename_pattern(
    pattern: &ByteText,
    expression: Option<&FilenameCompletionExpression>,
    ignore_case: bool,
    resolve: impl FnMut(&Path, &str) -> Result<PathBuf, String>,
) -> Vec<u8> {
    expand_completion_filename_pattern_with_shell(
        pattern,
        expression,
        ignore_case,
        OsStr::new("sh"),
        resolve,
    )
}

pub fn expand_completion_filename_pattern_with_shell(
    pattern: &ByteText,
    expression: Option<&FilenameCompletionExpression>,
    ignore_case: bool,
    shell: &OsStr,
    mut resolve: impl FnMut(&Path, &str) -> Result<PathBuf, String>,
) -> Vec<u8> {
    let Some(expression) = expression else {
        return pattern.to_bytes();
    };
    let suffix = pattern.slice(expression.used..pattern.len());
    let mut value = expression.value.to_bytes();
    if !expression.allow_modifiers {
        value.extend(suffix.to_bytes());
        return value;
    }
    if suffix.as_str().starts_with('<') {
        value = crate::filename::without_extension(value);
        if expression.unnamed || value.is_empty() {
            return pattern.to_bytes();
        }
        value.extend(suffix.slice(1..suffix.len()).to_bytes());
        return value;
    }
    let mut resolved = Vec::new();
    loop {
        match crate::filename::modify_with(
            &value,
            &suffix,
            &mut resolved.iter(),
            expression.unnamed,
            shell,
            |name, pattern, replacement, global| {
                Editor::substitute_filename_text(name, pattern, replacement, global, ignore_case)
            },
        ) {
            Ok(crate::filename::Modified::Ready(mut value, used, _)) => {
                value.extend(suffix.slice(used..suffix.len()).to_bytes());
                return value;
            }
            Ok(crate::filename::Modified::Io(path, modifiers)) => {
                match resolve(&path, &modifiers) {
                    Ok(path) => resolved.push(path),
                    Err(_) => return pattern.to_bytes(),
                }
            }
            Err(_) => return pattern.to_bytes(),
        }
    }
}

pub(crate) fn expression(
    editor: &Editor,
    pattern: &ByteText,
) -> Option<FilenameCompletionExpression> {
    let text = pattern.as_str();
    if let Some(suffix) = text.strip_prefix("##") {
        let mut value = crate::filename::argument_list(editor).ok()?;
        let mut used = 2;
        if suffix.starts_with('<') {
            value = crate::filename::without_extension(value);
            if value.is_empty() {
                return None;
            }
            used += 1;
        }
        return Some(FilenameCompletionExpression {
            value: ByteText::from_bytes(&value),
            used,
            unnamed: false,
            allow_modifiers: false,
        });
    }
    if let Some(token) = crate::filename::variable_at(text) {
        return Some(FilenameCompletionExpression {
            value: ByteText::from_bytes(&crate::filename::expand_variable(editor, token).ok()?),
            used: token.len(),
            unnamed: false,
            allow_modifiers: !crate::filename::is_cursor_text(token),
        });
    }
    if let Some((index, used)) = crate::filename::oldfile_reference(text) {
        return Some(FilenameCompletionExpression {
            value: ByteText::from_bytes(crate::filename::oldfile_name(editor, index).ok()?),
            used,
            unnamed: false,
            allow_modifiers: true,
        });
    }
    let first = *text.as_bytes().first()?;
    let (path, used) = match first {
        b'%' => (editor.ex_filename('%'), 1),
        b'#' => {
            let (number, digits) = crate::filename::filename_number(&text[1..]);
            let used = 1 + digits;
            if number == 0 {
                editor.ex_filename_buffer('#')?;
                (editor.ex_filename('#'), used)
            } else {
                editor.buffer_id_by_number(number as u32)?;
                (editor.buffer_name_by_number(number as u32), used)
            }
        }
        _ => return None,
    };
    Some(FilenameCompletionExpression {
        value: ByteText::from_bytes(
            path.map_or(b"".as_slice(), |path| path.as_os_str().as_bytes()),
        ),
        used,
        unnamed: path.is_none(),
        allow_modifiers: true,
    })
}
