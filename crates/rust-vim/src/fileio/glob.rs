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
        named: Vec<String>,
    },
}

/// 単一パス要素のglob。再帰globとbrace展開は別段階へ委ねる。
pub fn glob_component_matches(pattern: &OsStr, name: &OsStr) -> Result<bool, rv_core::IoError> {
    glob_component_matches_checked(pattern, name, &mut || Ok(()))
}

fn glob_component_matches_checked(
    pattern: &OsStr,
    name: &OsStr,
    check: &mut impl FnMut() -> Result<(), rv_core::IoError>,
) -> Result<bool, rv_core::IoError> {
    check()?;
    let pattern = symbols(pattern);
    let name = symbols(name);
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < pattern.len() {
        check()?;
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
                    if pattern.get(end..end + 2) == Some(&[91, 58]) {
                        let close = (end + 2..pattern.len().saturating_sub(1))
                            .find(|&i| pattern[i..i + 2] == [58, 93])
                            .ok_or_else(|| rv_core::IoError("文字クラスが閉じていません".into()))?;
                        end = close + 2;
                        continue;
                    }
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
                let mut ranges = Vec::new();
                let mut values = Vec::new();
                let mut named = Vec::new();
                while at < end {
                    if pattern.get(at..at + 2) == Some(&[91, 58]) {
                        let close = (at + 2..end)
                            .find(|&i| pattern.get(i..i + 2) == Some(&[58, 93]))
                            .ok_or_else(|| rv_core::IoError("文字クラスが閉じていません".into()))?;
                        let class: String = pattern[at + 2..close]
                            .iter()
                            .filter_map(|&c| char::from_u32(c))
                            .collect();
                        if ![
                            "alnum", "alpha", "blank", "cntrl", "digit", "graph", "lower", "print",
                            "punct", "space", "upper", "xdigit",
                        ]
                        .contains(&class.as_str())
                        {
                            return Err(rv_core::IoError("未対応の名前付き文字クラスです".into()));
                        }
                        add_ranges(&mut ranges, &values);
                        values.clear();
                        named.push(class);
                        at = close + 2;
                        continue;
                    }
                    let escaped = pattern[at] == 92 && at + 1 < end;
                    if escaped {
                        at += 1;
                    }
                    values.push((pattern[at], escaped));
                    at += 1;
                }
                add_ranges(&mut ranges, &values);
                tokens.push(Token::Class {
                    negate,
                    ranges,
                    named,
                });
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
        check()?;
        let mut next = vec![false; name.len() + 1];
        for end in 0..=name.len() {
            if end % 1024 == 0 {
                check()?;
            }
            if matches!(token, Token::Star) {
                next[end] = matches[end] || (end > 0 && next[end - 1]);
            } else if end > 0 && matches[end - 1] {
                let c = name[end - 1];
                next[end] = match &token {
                    Token::Any => true,
                    Token::Literal(value) => c == *value,
                    Token::Class {
                        negate,
                        ranges,
                        named,
                    } => {
                        (ranges.iter().any(|&(low, high)| low <= c && c <= high)
                            || named.iter().any(|class| named_class_matches(class, c)))
                            != *negate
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
    glob_paths_controlled(pattern, cwd, super::process::ExpansionControl::default())
}

pub fn glob_paths_controlled(
    pattern: &std::path::Path,
    cwd: &std::path::Path,
    control: super::process::ExpansionControl<'_>,
) -> Result<Vec<std::path::PathBuf>, rv_core::IoError> {
    let deadline = control.start();
    glob_paths_checked(pattern, cwd, &mut || deadline.check())
}

fn glob_paths_checked(
    pattern: &std::path::Path,
    cwd: &std::path::Path,
    check: &mut impl FnMut() -> Result<(), rv_core::IoError>,
) -> Result<Vec<std::path::PathBuf>, rv_core::IoError> {
    check()?;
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
        check()?;
        if index == 0 && absolute {
            continue;
        }
        if part.is_empty() {
            let mut directories = Vec::new();
            for path in paths {
                check()?;
                if cwd.join(&path).is_dir() {
                    directories.push(path);
                }
            }
            paths = directories;
            for path in &mut paths {
                path.as_mut_os_string().push("/");
            }
            continue;
        }
        let part = OsStr::from_bytes(part);
        glob_component_matches_checked(part, OsStr::new(""), check)?;
        let mut next = Vec::new();
        for parent in paths {
            check()?;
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
                check()?;
                names.push(
                    entry
                        .map_err(|error| rv_core::IoError(error.to_string()))?
                        .file_name(),
                );
            }
            for name in names {
                check()?;
                if glob_component_matches_checked(part, &name, check)? {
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
    check()?;
    paths.sort_by(|a, b| a.as_os_str().as_bytes().cmp(b.as_os_str().as_bytes()));
    paths.dedup();
    check()?;
    Ok(paths)
}

fn named_class_matches(class: &str, symbol: u32) -> bool {
    let c = if symbol >= 0x110000 {
        symbol - 0x110000
    } else {
        symbol
    };
    let ascii = u8::try_from(c).ok().filter(u8::is_ascii);
    match class {
        "alnum" => ascii.is_some_and(|c| c.is_ascii_alphanumeric()),
        "alpha" => ascii.is_some_and(|c| c.is_ascii_alphabetic()),
        "blank" => matches!(c, 9 | 32),
        "cntrl" => (1..32).contains(&c) || c == 127,
        "digit" => ascii.is_some_and(|c| c.is_ascii_digit()),
        "graph" => (33..=126).contains(&c),
        "lower" => c != 170 && c != 186 && char::from_u32(c).is_some_and(char::is_lowercase),
        "upper" => char::from_u32(c).is_some_and(char::is_uppercase),
        "print" => {
            (32..=126).contains(&c)
                || (c >= 160
                    && ![
                        (0x070f, 0x070f),
                        (0x180b, 0x180e),
                        (0x200b, 0x200f),
                        (0x202a, 0x202e),
                        (0x2060, 0x206f),
                        (0xd800, 0xdfff),
                        (0xfeff, 0xfeff),
                        (0xfff9, 0xfffb),
                        (0xfffe, 0xffff),
                    ]
                    .iter()
                    .any(|&(low, high)| low <= c && c <= high))
        }
        "punct" => ascii.is_some_and(|c| c.is_ascii_punctuation()),
        "space" => (9..=13).contains(&c) || c == 32,
        "xdigit" => ascii.is_some_and(|c| c.is_ascii_hexdigit()),
        _ => unreachable!("validated class"),
    }
}

fn add_ranges(ranges: &mut Vec<(u32, u32)>, values: &[(u32, bool)]) {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interruption_during_directory_enumeration_discards_candidates() {
        let temp = tempfile::tempdir().unwrap();
        for index in 0..100 {
            std::fs::write(temp.path().join(format!("file{index}")), b"").unwrap();
        }
        let mut checks = 0;
        let error = glob_paths_checked(std::path::Path::new("*"), temp.path(), &mut || {
            checks += 1;
            if checks >= 32 {
                Err(rv_core::IoError("interrupted during traversal".into()))
            } else {
                Ok(())
            }
        })
        .unwrap_err();
        assert_eq!(error.0, "interrupted during traversal");
    }

    #[test]
    fn interruption_during_component_matching_is_propagated() {
        let name = "x".repeat(20_000);
        let mut checks = 0;
        let error = glob_component_matches_checked(OsStr::new("*"), OsStr::new(&name), &mut || {
            checks += 1;
            if checks >= 10 {
                Err(rv_core::IoError("interrupted during matching".into()))
            } else {
                Ok(())
            }
        })
        .unwrap_err();
        assert_eq!(error.0, "interrupted during matching");
    }
}
