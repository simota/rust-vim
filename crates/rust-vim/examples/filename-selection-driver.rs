use std::{os::unix::ffi::OsStrExt, path::PathBuf};
fn main() {
    let mut args = std::env::args_os().skip(1);
    let shell = PathBuf::from(args.next().unwrap());
    let cwd = PathBuf::from(args.next().unwrap());
    let values: Vec<_> = args
        .map(|pattern| {
            rust_vim::fileio::expand_filename_candidates(
                &PathBuf::from(pattern),
                &cwd,
                &shell,
                false,
                true,
            )
            .and_then(rust_vim::fileio::single_filename)
            .ok()
            .map(|path| path.as_os_str().as_bytes().to_vec())
        })
        .collect();
    println!("{}", serde_json::to_string(&values).unwrap());
}
