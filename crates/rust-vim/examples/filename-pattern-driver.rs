use std::{os::unix::ffi::OsStrExt, path::PathBuf};
fn main() {
    let mut args = std::env::args_os().skip(1);
    let shell = PathBuf::from(args.next().unwrap());
    let cwd = PathBuf::from(args.next().unwrap());
    let values: Vec<_> = args
        .map(|pattern| {
            rust_vim::fileio::resolve_filename_pattern(
                &PathBuf::from(pattern),
                &cwd,
                &shell,
                |name| {
                    assert!(name.as_bytes().starts_with(b"RV_FILENAME_TEST"));
                    std::env::var_os(name)
                },
            )
            .ok()
            .map(|value| value.value.as_os_str().as_bytes().to_vec())
        })
        .collect();
    println!("{}", serde_json::to_string(&values).unwrap());
}
