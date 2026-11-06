use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

fn symbols(value: &OsStr) -> Vec<u32> {
    let text = rv_core::ByteText::from_bytes(value.as_bytes());
    text.as_str()
        .char_indices()
        .map(|(at, c)| {
            text.raw_byte_at(at)
                .map_or(c as u32, |byte| 0x110000 + u32::from(byte))
        })
        .collect()
}

enum Token {
    Star,
    Any,
    Literal(u32),
    Class {
        negate: bool,
        ranges: Vec<(u32, u32)>,
    },
}

/// 単一パス要素のglob。再帰globとbrace展開は別段階へ委ねる。
pub fn glob_component_matches(pattern: &OsStr, name: &OsStr) -> Result<bool, rv_core::IoError> {
    let pattern = symbols(pattern);
    let name = symbols(name);
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < pattern.len() {
        let c = pattern[at];
        at += 1;
        match c {
            92 if at < pattern.len() => {
                tokens.push(Token::Literal(pattern[at]));
                at += 1;
            }
            42 => {
                if pattern.get(at) == Some(&42) {
                    return Err(rv_core::IoError(
                        "再帰globはこの要素照合では処理できません".into(),
                    ));
                }
                tokens.push(Token::Star);
            }
            63 => tokens.push(Token::Any),
            123 | 125 => {
                return Err(rv_core::IoError(
                    "brace展開はこの要素照合では処理できません".into(),
                ));
            }
            91 => {
                let mut end = at + usize::from(pattern.get(at) == Some(&94));
                if pattern.get(end) == Some(&93) {
                    end += 1;
                }
                while end < pattern.len() && pattern[end] != 93 {
                    if pattern[end] == 92 && end + 1 < pattern.len() {
                        end += 1;
                    }
                    end += 1;
                }
                if end == pattern.len() {
                    tokens.push(Token::Literal(91));
                    continue;
                }
                let negate = pattern.get(at) == Some(&94);
                at += usize::from(negate);
                let mut values = Vec::new();
                while at < end {
                    let escaped = pattern[at] == 92 && at + 1 < end;
                    if escaped {
                        at += 1;
                    }
                    values.push((pattern[at], escaped));
                    at += 1;
                }
                let mut ranges = Vec::new();
                let mut i = 0;
                while i < values.len() {
                    if i + 2 < values.len() && values[i + 1] == (45, false) {
                        ranges.push((values[i].0, values[i + 2].0));
                        i += 3;
                    } else {
                        ranges.push((values[i].0, values[i].0));
                        i += 1;
                    }
                }
                tokens.push(Token::Class { negate, ranges });
                at = end + 1;
            }
            _ => tokens.push(Token::Literal(c)),
        }
    }
    if name.first() == Some(&46) && !matches!(tokens.first(), Some(Token::Literal(46))) {
        return Ok(false);
    }
    let mut matches = vec![false; name.len() + 1];
    matches[0] = true;
    for token in tokens {
        let mut next = vec![false; name.len() + 1];
        for end in 0..=name.len() {
            if matches!(token, Token::Star) {
                next[end] = matches[end] || (end > 0 && next[end - 1]);
            } else if end > 0 && matches[end - 1] {
                let c = name[end - 1];
                next[end] = match &token {
                    Token::Any => true,
                    Token::Literal(value) => c == *value,
                    Token::Class { negate, ranges } => {
                        ranges.iter().any(|&(low, high)| low <= c && c <= high) != *negate
                    }
                    Token::Star => unreachable!(),
                };
            }
        }
        matches = next;
    }
    Ok(matches[name.len()])
}

/// 通常globの一致パスを列挙する。該当なしは空配列で返す。
pub fn glob_paths(
    pattern: &std::path::Path,
    cwd: &std::path::Path,
) -> Result<Vec<std::path::PathBuf>, rv_core::IoError> {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::PathBuf};
    let bytes = pattern.as_os_str().as_bytes();
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    if bytes == b"/" {
        return Ok(vec![PathBuf::from("/")]);
    }
    let absolute = bytes.starts_with(b"/");
    let mut paths = vec![if absolute {
        PathBuf::from("/")
    } else {
        PathBuf::new()
    }];
    for (index, part) in bytes.split(|&byte| byte == b'/').enumerate() {
        if index == 0 && absolute {
            continue;
        }
        if part.is_empty() {
            paths.retain(|path| cwd.join(path).is_dir());
            for path in &mut paths {
                path.as_mut_os_string().push("/");
            }
            continue;
        }
        let part = OsStr::from_bytes(part);
        glob_component_matches(part, OsStr::new(""))?;
        let mut next = Vec::new();
        for parent in paths {
            let entries = match std::fs::read_dir(cwd.join(&parent)) {
                Ok(entries) => entries,
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::NotFound
                            | std::io::ErrorKind::NotADirectory
                            | std::io::ErrorKind::PermissionDenied
                    ) =>
                {
                    continue;
                }
                Err(error) => return Err(rv_core::IoError(error.to_string())),
            };
            let mut names = vec![OsString::from("."), OsString::from("..")];
            for entry in entries {
                names.push(
                    entry
                        .map_err(|error| rv_core::IoError(error.to_string()))?
                        .file_name(),
                );
            }
            for name in names {
                if glob_component_matches(part, &name)? {
                    let mut path = parent.as_os_str().as_bytes().to_vec();
                    if !path.is_empty()
                        && (!path.ends_with(b"/") || path.iter().any(|&b| b != b'/'))
                    {
                        path.push(b'/');
                    }
                    path.extend_from_slice(name.as_bytes());
                    let path = PathBuf::from(OsString::from_vec(path));
                    if cwd.join(&path).exists() {
                        next.push(path);
                    }
                }
            }
        }
        paths = next;
    }
    paths.sort_by(|a, b| a.as_os_str().as_bytes().cmp(b.as_os_str().as_bytes()));
    paths.dedup();
    Ok(paths)
}
