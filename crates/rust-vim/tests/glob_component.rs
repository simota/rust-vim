#[path = "support/readdir_ties.rs"]
mod readdir_ties;
use rust_vim::fileio::glob_component_matches;
use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
#[test]
fn component_globs_match_native_character_and_dot_rules() {
    for (pattern, name, expected) in [
        ("*", "日本", true),
        ("?", "日本", false),
        ("??", "日本", true),
        ("?", "é", true),
        ("[!a]", "a", true),
        ("[!a]", "b", false),
        ("[^a]", "b", true),
        ("[a-c]", "b", true),
        (r"[a\-c]", "b", false),
        (r"[a\-c]", "-", true),
        ("*", ".hidden", false),
        ("[.]hidden", ".hidden", false),
        (r"\.hidden", ".hidden", true),
        ("[", "[", true),
        (r"star\*", "star*", true),
    ] {
        assert_eq!(
            glob_component_matches(OsStr::new(pattern), OsStr::new(name)).unwrap(),
            expected,
            "{pattern} {name}"
        );
    }
    assert!(glob_component_matches(OsStr::new("**"), OsStr::new("x")).is_err());
    assert!(glob_component_matches(OsStr::new("{a,b}"), OsStr::new("a")).is_err());
}
#[test]
fn raw_bytes_are_distinct_from_unicode_in_globs() {
    assert!(
        glob_component_matches(OsStr::from_bytes(b"\xff"), OsStr::from_bytes(b"\xff")).unwrap()
    );
    assert!(!glob_component_matches(OsStr::new("ÿ"), OsStr::from_bytes(b"\xff")).unwrap());
    assert!(glob_component_matches(OsStr::new("?"), OsStr::from_bytes(b"\xff")).unwrap());
}

#[test]
fn path_globs_walk_directories_sort_results_and_filter_trailing_slashes() {
    use std::{
        fs,
        path::{Path, PathBuf},
    };
    let temp = tempfile::tempdir().unwrap();
    fs::create_dir_all(temp.path().join("dir/sub")).unwrap();
    for path in ["dir/b.rs", "dir/a.rs", "dir/sub/c.rs", "dir/.hidden"] {
        fs::write(temp.path().join(path), b"").unwrap();
    }
    assert_eq!(
        rust_vim::fileio::glob_paths(Path::new("dir/*.rs"), temp.path()).unwrap(),
        vec![PathBuf::from("dir/a.rs"), PathBuf::from("dir/b.rs")]
    );
    assert_eq!(
        rust_vim::fileio::glob_paths(Path::new("dir/*/"), temp.path()).unwrap(),
        vec![PathBuf::from("dir/sub/")]
    );
    assert!(
        rust_vim::fileio::glob_paths(Path::new("missing/*"), temp.path())
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        rust_vim::fileio::glob_paths(Path::new("dir/*/*.rs"), temp.path()).unwrap(),
        vec![PathBuf::from("dir/sub/c.rs")]
    );
}

#[test]
fn path_globs_exclude_broken_links() {
    use std::path::Path;
    let temp = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink("missing", temp.path().join("broken")).unwrap();
    assert!(
        rust_vim::fileio::glob_paths(Path::new("*"), temp.path())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn path_globs_preserve_repeated_separators_in_results() {
    use std::{fs, path::Path};
    let temp = tempfile::tempdir().unwrap();
    fs::create_dir(temp.path().join("dir")).unwrap();
    fs::write(temp.path().join("dir/a"), b"").unwrap();
    let paths = rust_vim::fileio::glob_paths(Path::new("dir//*"), temp.path()).unwrap();
    assert_eq!(paths[0].as_os_str().as_bytes(), b"dir//a");
}

#[test]
fn named_classes_follow_native_ascii_and_unicode_rules() {
    for (pattern, name, expected) in [
        ("[[:alpha:]]", "a", true),
        ("[[:alpha:]]", "é", false),
        ("[[:lower:]]", "é", true),
        ("[[:lower:]]", "α", true),
        ("[[:lower:]]", "ª", false),
        ("[[:digit:]]", "١", false),
        ("[[:print:]]", "日", true),
        ("[[:print:]]", "\u{200b}", false),
        ("[[:blank:]]", "\t", true),
        ("[^[:digit:]a]", "a", false),
        ("[[:digit:]a]", "a", true),
    ] {
        assert_eq!(
            glob_component_matches(OsStr::new(pattern), OsStr::new(name)).unwrap(),
            expected,
            "{pattern} {name}"
        );
    }
}

#[test]
fn recursive_paths_include_zero_levels_and_preserve_duplicate_routes() {
    use std::{
        fs,
        path::{Path, PathBuf},
    };
    let temp = tempfile::tempdir().unwrap();
    fs::create_dir_all(temp.path().join("dir/sub")).unwrap();
    fs::write(temp.path().join("root.rs"), b"").unwrap();
    fs::write(temp.path().join("dir/sub/leaf.rs"), b"").unwrap();
    let paths = rust_vim::fileio::glob_paths(Path::new("**/*.rs"), temp.path()).unwrap();
    assert_eq!(
        paths,
        vec![PathBuf::from("dir/sub/leaf.rs"), PathBuf::from("root.rs")]
    );
    let paths = rust_vim::fileio::glob_paths(Path::new("**/**/leaf.rs"), temp.path()).unwrap();
    assert_eq!(paths, vec![PathBuf::from("dir/sub/leaf.rs"); 3]);
}

#[test]
fn recursive_globs_preserve_raw_names_and_skip_hidden_directories() {
    use std::{fs, path::Path};
    let temp = tempfile::tempdir().unwrap();
    let raw = Path::new(OsStr::from_bytes(b"raw-\xff"));
    fs::create_dir_all(temp.path().join(raw)).unwrap();
    fs::create_dir_all(temp.path().join(".hidden")).unwrap();
    fs::write(temp.path().join(raw).join("leaf"), b"").unwrap();
    fs::write(temp.path().join(".hidden/leaf"), b"").unwrap();
    assert_eq!(
        rust_vim::fileio::glob_paths(Path::new("**/leaf"), temp.path()).unwrap(),
        vec![raw.join("leaf")]
    );
}

#[test]
fn recursive_globs_use_the_native_depth_limit() {
    use std::{
        fs,
        path::{Path, PathBuf},
    };
    let temp = tempfile::tempdir().unwrap();
    let mut current = PathBuf::new();
    let mut expected = Vec::new();
    for depth in 1..=104 {
        current.push("d");
        fs::create_dir(temp.path().join(&current)).unwrap();
        if [100, 101, 102, 104].contains(&depth) {
            fs::write(temp.path().join(&current).join("leaf"), b"").unwrap();
            if depth <= 101 {
                expected.push(current.join("leaf"));
            }
        }
    }
    expected.sort();
    assert_eq!(
        rust_vim::fileio::glob_paths(Path::new("**/leaf"), temp.path()).unwrap(),
        expected
    );
}

#[test]
fn native_literal_paths_and_wildcard_components_use_different_byte_rules() {
    use std::os::unix::ffi::OsStringExt;
    let cwd = tempfile::tempdir().unwrap();
    for profile in ["raw", "both"] {
        std::fs::create_dir(cwd.path().join(profile)).unwrap();
        for name in [b"\xff".as_slice(), b"bad\xff"] {
            std::fs::write(
                cwd.path()
                    .join(profile)
                    .join(std::ffi::OsString::from_vec(name.to_vec())),
                b"fixture",
            )
            .unwrap();
        }
        if profile == "both" {
            for name in ["ÿ", "badÿ"] {
                std::fs::write(cwd.path().join(profile).join(name), b"fixture").unwrap();
            }
        }
    }
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/literal_glob_bytes.json")).unwrap();
    assert_eq!(cases.as_array().unwrap().len(), 14);
    let bytes = |v: &serde_json::Value| {
        v.as_array()
            .unwrap()
            .iter()
            .map(|b| b.as_u64().unwrap() as u8)
            .collect::<Vec<_>>()
    };
    use readdir_ties::order_readdir_ties;
    for case in cases.as_array().unwrap() {
        assert_eq!(case["error"], "");
        let pattern =
            std::path::PathBuf::from(std::ffi::OsString::from_vec(bytes(&case["pattern_bytes"])));
        let actual = rust_vim::fileio::glob_paths(&pattern, cwd.path())
            .unwrap()
            .into_iter()
            .map(|path| path.as_os_str().as_bytes().to_vec())
            .collect::<Vec<_>>();
        let expected = case["bytes"]
            .as_array()
            .unwrap()
            .iter()
            .map(bytes)
            .collect::<Vec<_>>();
        assert_eq!(
            order_readdir_ties(actual),
            order_readdir_ties(expected),
            "Native literal/glob case {}",
            case["case"]
        );
    }
}
