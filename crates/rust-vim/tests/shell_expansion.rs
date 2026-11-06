use rust_vim::fileio::shell_expand_paths;
use std::{
    fs,
    path::{Path, PathBuf},
};
#[test]
fn posix_expansion_preserves_spaces_and_filters_missing_paths() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join("with space"), b"").unwrap();
    fs::write(temp.path().join("a"), b"").unwrap();
    assert_eq!(
        shell_expand_paths(
            Path::new("with space"),
            temp.path(),
            Path::new("/bin/sh"),
            false
        )
        .unwrap(),
        vec![PathBuf::from("with space")]
    );
    assert!(
        shell_expand_paths(
            Path::new("missing*"),
            temp.path(),
            Path::new("/bin/sh"),
            false
        )
        .unwrap()
        .is_empty()
    );
    assert_eq!(
        shell_expand_paths(
            Path::new("a;touch injected"),
            temp.path(),
            Path::new("/bin/sh"),
            false
        )
        .unwrap(),
        Vec::<PathBuf>::new()
    );
    assert!(!temp.path().join("injected").exists());
}
#[test]
fn shell_errors_are_reported() {
    let temp = tempfile::tempdir().unwrap();
    assert!(
        shell_expand_paths(
            Path::new("*"),
            temp.path(),
            Path::new("/missing/shell"),
            false
        )
        .unwrap()
        .is_empty()
    );
    assert!(
        shell_expand_paths(
            Path::new("{a,b}"),
            temp.path(),
            Path::new("/missing/shell"),
            false
        )
        .is_err()
    );
}

#[test]
fn shell_special_characters_do_not_turn_paths_into_commands() {
    let temp = tempfile::tempdir().unwrap();
    assert!(
        shell_expand_paths(
            Path::new("{a,b};touch injected"),
            temp.path(),
            Path::new("/bin/sh"),
            false
        )
        .unwrap()
        .is_empty()
    );
    assert!(!temp.path().join("injected").exists());
}

#[test]
fn new_paths_preserve_unmatched_patterns_and_unescape_literals() {
    use rust_vim::fileio::expand_filename_candidates;
    let temp = tempfile::tempdir().unwrap();
    for (pattern, expected) in [("missing*", "missing*"), (r"new\ file", "new file")] {
        assert_eq!(
            expand_filename_candidates(
                Path::new(pattern),
                temp.path(),
                Path::new("/bin/sh"),
                false,
                true
            )
            .unwrap(),
            vec![PathBuf::from(expected)]
        );
    }
}
#[test]
fn single_filename_selection_rejects_duplicates_and_empty_values() {
    use rust_vim::fileio::single_filename;
    assert_eq!(
        single_filename(vec!["a".into()]).unwrap(),
        PathBuf::from("a")
    );
    assert!(single_filename(vec!["a".into(), "a".into()]).is_err());
    assert!(single_filename(Vec::new()).is_err());
    assert!(single_filename(vec![PathBuf::new()]).is_err());
}

#[test]
fn output_terminator_is_not_an_extra_empty_candidate() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join("a"), b"").unwrap();
    assert_eq!(
        rust_vim::fileio::expand_filename_candidates(
            Path::new("`printf 'a\\n'`"),
            temp.path(),
            Path::new("/bin/sh"),
            false,
            true
        )
        .unwrap(),
        vec![PathBuf::from("a")]
    );
}
