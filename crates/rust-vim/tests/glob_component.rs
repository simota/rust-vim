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
