use rust_vim::fileio::absolute_filename;
use std::{fs, path::Path};

#[test]
fn absolute_names_follow_existing_parents_but_preserve_missing_components() {
    let temp = tempfile::tempdir().unwrap();
    let cwd = temp.path();
    fs::create_dir_all(cwd.join("real/inner")).unwrap();
    std::os::unix::fs::symlink("real/inner", cwd.join("link")).unwrap();
    for (input, expected) in [
        ("file", "file"),
        ("real/file", "real/file"),
        ("missing/file", "missing/file"),
        ("real/../file", "file"),
        ("missing/../file", "missing/../file"),
        ("link/file", "real/inner/file"),
        ("link/../file", "real/file"),
        ("./file", "file"),
        ("real", "real/"),
        ("real/", "real/"),
    ] {
        assert_eq!(
            absolute_filename(Path::new(input), cwd),
            cwd.join(expected),
            "{input}"
        );
    }
    let absolute_link = cwd.join("link/file");
    assert_eq!(absolute_filename(&absolute_link, cwd), absolute_link);
    assert_eq!(
        absolute_filename(&cwd.join("link/../file"), cwd),
        cwd.join("real/file")
    );
}

#[test]
fn filename_resolution_preserves_non_utf8_bytes_and_does_not_change_cwd() {
    use std::os::unix::ffi::OsStrExt;
    let temp = tempfile::tempdir().unwrap();
    let before = std::env::current_dir().unwrap();
    let name = Path::new(std::ffi::OsStr::from_bytes(b"raw-\xff"));
    assert_eq!(absolute_filename(name, temp.path()), temp.path().join(name));
    assert_eq!(std::env::current_dir().unwrap(), before);
}
