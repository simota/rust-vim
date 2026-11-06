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
