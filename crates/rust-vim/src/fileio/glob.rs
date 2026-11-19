use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

pub(super) fn symbols(value: &OsStr) -> Vec<u32> {
    let text = rv_core::ByteText::from_bytes(value.as_bytes());
    let mut result = Vec::new();
    let mut at = 0;
    while at < text.len() {
        if let Some((value, length)) = text.raw_utf8_at(at) {
            result.push(value);
            at += length;
        } else {
            let c = text.as_str()[at..].chars().next().unwrap();
            result.push(c as u32);
            at += c.len_utf8();
        }
    }
    result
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
    glob_component_matches_checked(pattern, name, false, &mut || Ok(()))
}

fn glob_component_matches_checked(
    pattern: &OsStr,
    name: &OsStr,
    recursive: bool,
    check: &mut impl FnMut() -> Result<(), rv_core::IoError>,
) -> Result<bool, rv_core::IoError> {
    glob_match_with_policy(pattern, name, recursive, MatchPolicy::default(), check)
}

#[derive(Clone, Copy, Default)]
pub(super) struct MatchPolicy {
    pub ignore_case: bool,
    pub allow_hidden: bool,
}

pub(super) fn glob_match_with_policy(
    pattern: &OsStr,
    name: &OsStr,
    recursive: bool,
    policy: MatchPolicy,
    check: &mut impl FnMut() -> Result<(), rv_core::IoError>,
) -> Result<bool, rv_core::IoError> {
    check()?;
    if !policy.ignore_case
        && let Some(literal) = literal_component(pattern, check)?
    {
        return Ok(literal == name.as_bytes());
    }
    let pattern = symbols(pattern);
    let hidden = name.as_bytes().first() == Some(&b'.');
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
                if !recursive && pattern.get(at) == Some(&42) {
                    return Err(rv_core::IoError(
                        "再帰globはこの要素照合では処理できません".into(),
                    ));
                }
                while recursive && pattern.get(at) == Some(&42) {
                    at += 1;
                }
                tokens.push(Token::Star);
            }
            63 => tokens.push(Token::Any),
            123 => {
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
    if !policy.allow_hidden && hidden && !matches!(tokens.first(), Some(Token::Literal(46))) {
        return Ok(false);
    }
    // Vim's regex start scan looks for ASCII literals by byte.
    if policy.ignore_case
        && let Some(Token::Literal(first)) =
            tokens.iter().find(|token| !matches!(token, Token::Star))
        && *first < 128
        && !name
            .iter()
            .any(|&c| u8::try_from(c).is_ok_and(|c| c.eq_ignore_ascii_case(&(*first as u8))))
    {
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
                    Token::Literal(value) => symbol_matches(c, policy.ignore_case, |c| c == *value),
                    Token::Class {
                        negate,
                        ranges,
                        named,
                    } => {
                        symbol_matches(c, policy.ignore_case, |c| {
                            ranges.iter().any(|&(low, high)| low <= c && c <= high)
                                || named.iter().any(|class| named_class_matches(class, c))
                        }) != *negate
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
    glob_paths_with_case_checked(pattern, cwd, FilenameCase::default(), check)
}

#[derive(Clone, Copy, Default)]
pub(super) struct FilenameCase {
    pub wildignorecase: bool,
    pub fileignorecase: bool,
}

pub(super) fn glob_paths_with_case_checked(
    pattern: &std::path::Path,
    cwd: &std::path::Path,
    case: FilenameCase,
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
    struct WalkState {
        parent: PathBuf,
        index: usize,
        depth: usize,
        descendants: bool,
        didstar: bool,
    }
    let parts: Vec<_> = bytes.split(|&byte| byte == b'/').collect();
    let mut pending = vec![WalkState {
        parent: if absolute {
            PathBuf::from("/")
        } else {
            PathBuf::new()
        },
        index: usize::from(absolute),
        depth: 0,
        descendants: false,
        didstar: false,
    }];
    let mut paths = Vec::new();
    while let Some(state) = pending.pop() {
        check()?;
        let WalkState {
            mut parent,
            index,
            depth,
            descendants,
            didstar,
        } = state;
        if index == parts.len() {
            if !parent.as_os_str().is_empty() && cwd.join(&parent).exists() {
                paths.push(parent);
            }
            continue;
        }
        let part = if descendants {
            b"**".as_slice()
        } else {
            parts[index]
        };
        if part.is_empty() {
            if cwd.join(&parent).is_dir() {
                parent.as_mut_os_string().push("/");
                pending.push(WalkState {
                    parent,
                    index: index + 1,
                    depth,
                    descendants: false,
                    didstar: false,
                });
            }
            continue;
        }
        let starstar = part.windows(2).any(|pair| pair == b"**");
        if starstar
            && part == b"**"
            && !didstar
            && depth < 100
            && parts[index + 1..].iter().any(|part| !part.is_empty())
        {
            pending.push(WalkState {
                parent: parent.clone(),
                index: index + 1,
                depth: depth + 1,
                descendants: false,
                didstar: true,
            });
        }
        let part = OsStr::from_bytes(part);
        let ignore_case = if case.fileignorecase {
            has_wildcard(part, check)?
        } else {
            case.wildignorecase
        };
        let policy = MatchPolicy {
            ignore_case,
            allow_hidden: false,
        };
        let regexp = if glob_uses_regexp(part, case.wildignorecase && !case.fileignorecase, check)?
        {
            use super::completion_ignore::{CompiledPattern, compile_pattern};
            match compile_pattern(part.as_bytes(), ignore_case, check)? {
                CompiledPattern::Invalid {
                    message,
                    conversion_failed: true,
                } => {
                    return Err(rv_core::IoError(message));
                }
                compiled => Some(compiled),
            }
        } else {
            glob_match_with_policy(part, OsStr::new(""), true, policy, check)?;
            None
        };
        let entries = match std::fs::read_dir(cwd.join(&parent)) {
            Ok(entries) => entries,
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound
                        | std::io::ErrorKind::NotADirectory
                        | std::io::ErrorKind::PermissionDenied
                ) || error.raw_os_error() == Some(rustix::io::Errno::LOOP.raw_os_error())
                    || error.raw_os_error()
                        == Some(rustix::io::Errno::NAMETOOLONG.raw_os_error()) =>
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
        for name in names.into_iter().rev() {
            check()?;
            let matched = if let Some(regexp) = &regexp {
                let name = name.as_bytes();
                (!name.starts_with(b".") || part.as_bytes().starts_with(b"."))
                    && regexp.matches_name(name, check)?
            } else {
                glob_match_with_policy(part, &name, true, policy, check)?
            };
            if !matched {
                continue;
            }
            let mut path = parent.as_os_str().as_bytes().to_vec();
            if !path.is_empty() && (!path.ends_with(b"/") || path.iter().any(|&b| b != b'/')) {
                path.push(b'/');
            }
            path.extend_from_slice(name.as_bytes());
            let path = PathBuf::from(OsString::from_vec(path));
            if starstar && depth < 100 && cwd.join(&path).is_dir() {
                pending.push(WalkState {
                    parent: path.clone(),
                    index,
                    depth: depth + 1,
                    descendants: true,
                    didstar: true,
                });
            }
            pending.push(WalkState {
                parent: path,
                index: index + 1,
                depth,
                descendants: false,
                didstar: false,
            });
        }
    }
    check()?;
    paths.sort_by_cached_key(|path| {
        native_path_sort_key(path.as_os_str().as_bytes(), case.fileignorecase)
    });
    check()?;
    Ok(paths)
}

fn glob_uses_regexp(
    pattern: &OsStr,
    scan_letters: bool,
    check: &mut impl FnMut() -> Result<(), rv_core::IoError>,
) -> Result<bool, rv_core::IoError> {
    let mut bytes = pattern.as_bytes();
    let mut escaped_regexp = false;
    let mut unescaped_letter = false;
    while let Some((&byte, rest)) = bytes.split_first() {
        bytes = rest;
        if byte == b'\\'
            && let Some((&escaped, rest)) = bytes.split_first()
        {
            // The filename-to-regexp conversion preserves these escapes.
            // It also recognizes three backslashes before a counted repeat.
            escaped_regexp |= escaped.is_ascii_alphanumeric()
                || b"()|+=<>@&_".contains(&escaped)
                || (escaped == b'\\' && rest.starts_with(b"\\{"));
            bytes = rest;
        } else {
            unescaped_letter |= byte.is_ascii_alphabetic();
        }
    }
    Ok(escaped_regexp && (scan_letters && unescaped_letter || has_wildcard(pattern, check)?))
}

pub(super) fn has_wildcard(
    pattern: &OsStr,
    check: &mut impl FnMut() -> Result<(), rv_core::IoError>,
) -> Result<bool, rv_core::IoError> {
    Ok(literal_component(pattern, check)?.is_none())
}

fn literal_component(
    pattern: &OsStr,
    check: &mut impl FnMut() -> Result<(), rv_core::IoError>,
) -> Result<Option<Vec<u8>>, rv_core::IoError> {
    let bytes = pattern.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        check()?;
        if bytes[at] == b'\\' && at + 1 < bytes.len() {
            at += 2;
        } else if b"*?[{}'".contains(&bytes[at]) {
            return Ok(None);
        } else {
            at += 1;
        }
    }
    Ok(Some(
        super::shell::literal_pattern(std::path::Path::new(pattern))
            .as_os_str()
            .as_bytes()
            .to_vec(),
    ))
}

fn filename_upper(symbol: u32) -> u32 {
    let Some(character) = char::from_u32(symbol) else {
        return symbol;
    };
    let mut uppercase = character.to_uppercase();
    match (uppercase.next(), uppercase.next()) {
        (Some(upper), None) => upper as u32,
        _ => symbol,
    }
}

pub(super) fn native_path_sort_key(bytes: &[u8], ignore_case: bool) -> Vec<u32> {
    let mut key = symbols(OsStr::from_bytes(bytes));
    if key.len() > 1 && key.last() == Some(&47) && key[key.len() - 2] != 47 {
        key.pop();
    }
    for symbol in &mut key {
        *symbol = match *symbol {
            47 => 0,
            c if ignore_case => filename_upper(c) + 1,
            c => c + 1,
        };
    }
    key
}

pub(super) fn filename_ends_with(name: &[u8], suffix: &[u8], ignore_case: bool) -> bool {
    if !ignore_case {
        return name.ends_with(suffix);
    }
    let Some(start) = name.len().checked_sub(suffix.len()) else {
        return false;
    };
    rv_engine::filename_bytes_eq_ignore_case(&name[start..], suffix)
}

fn named_class_matches(class: &str, symbol: u32) -> bool {
    let c = symbol;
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

fn symbol_matches(symbol: u32, ignore_case: bool, contains: impl Fn(u32) -> bool) -> bool {
    if !ignore_case {
        return contains(symbol);
    }
    char::from_u32(symbol).map_or_else(
        || contains(symbol),
        |c| rv_regex::case_fold_equivalents(c).any(|c| contains(c as u32)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_globs_accept_vim_regexp_operators() {
        use std::path::{Path, PathBuf};
        for (pattern, matching, literal) in [
            (r"foo\+?.txt", "fooooX.txt", "foo+X.txt"),
            (r"\(foo\)?.txt", "fooX.txt", "(foo)X.txt"),
            (r"foo\=?.txt", "foX.txt", "foo=X.txt"),
            (r"item\d?.txt", "item4X.txt", "itemdX.txt"),
            (r"\cfoo?.txt", "FooX.txt", "cfooX.txt"),
            (r"fo\(o\)\1?.txt", "foooX.txt", "fo(o)1X.txt"),
            (r"ab\\\{2\}?.txt", "abbX.txt", r"ab\{2}X.txt"),
        ] {
            let root = tempfile::tempdir().unwrap();
            for name in [matching, literal] {
                std::fs::write(root.path().join(name), b"").unwrap();
            }
            assert_eq!(
                glob_paths_checked(Path::new(pattern), root.path(), &mut || Ok(())).unwrap(),
                [PathBuf::from(matching)],
                "{pattern}"
            );
        }
        let root = tempfile::tempdir().unwrap();
        let error = glob_paths_checked(Path::new(r"ab\\\{2}?.txt"), root.path(), &mut || Ok(()))
            .unwrap_err();
        assert_eq!(error.0, "E219: Missing {.");
    }

    #[test]
    fn escaped_pipe_in_a_wildcard_component_uses_vim_regex_anchors() {
        let root = tempfile::tempdir().unwrap();
        for name in [
            "a-unrelated.dat",
            "b1.txt",
            "xa1.txt",
            "xb1.txt",
            "b1.txt.bak",
        ] {
            std::fs::write(root.path().join(name), b"").unwrap();
        }
        let paths = |pattern| {
            glob_paths_checked(std::path::Path::new(pattern), root.path(), &mut || Ok(())).unwrap()
        };
        use std::path::PathBuf;
        assert_eq!(
            paths(r"a\|b[1]*.txt"),
            ["a-unrelated.dat", "b1.txt", "xb1.txt"].map(PathBuf::from)
        );
        let literal = root.path().join("a|b");
        std::fs::create_dir(&literal).unwrap();
        std::fs::write(literal.join("x.txt"), b"").unwrap();
        assert_eq!(paths(r"a\|b/*.txt"), [PathBuf::from("a|b/x.txt")]);
    }

    #[test]
    fn completion_case_policy_preserves_ranges_and_native_byte_character_equivalence() {
        let policy = MatchPolicy {
            ignore_case: true,
            allow_hidden: false,
        };
        for (pattern, name, expected) in [
            (b"[A-z]".as_slice(), b"[".as_slice(), true),
            (b"[A-Z]", b"[", false),
            (b"[A-Z]", b"a", true),
            (b"[^A-Z]", b"a", false),
            (b"*", b".hidden", false),
            (b"bad\xff", b"bad\xff", true),
            (b"bad\xff", "badÿ".as_bytes(), true),
            ("badÿ".as_bytes(), b"bad\xff", true),
            (b"bad?", b"bad\xe0\x8e\xb1", true),
        ] {
            assert_eq!(
                glob_match_with_policy(
                    OsStr::from_bytes(pattern),
                    OsStr::from_bytes(name),
                    true,
                    policy,
                    &mut || Ok(())
                )
                .unwrap(),
                expected
            );
        }
        assert!(
            glob_match_with_policy(
                OsStr::new("*"),
                OsStr::new(".hidden"),
                true,
                MatchPolicy {
                    allow_hidden: true,
                    ..policy
                },
                &mut || Ok(())
            )
            .unwrap()
        );
        assert!(!glob_component_matches(OsStr::new("A*"), OsStr::new("alpha")).unwrap());
    }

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
        let error =
            glob_component_matches_checked(OsStr::new("*"), OsStr::new(&name), false, &mut || {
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
