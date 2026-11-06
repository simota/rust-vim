use std::{os::unix::ffi::OsStrExt, path::PathBuf};
fn main() {
    let mut args = std::env::args_os().skip(1);
    let cwd = PathBuf::from(args.next().expect("cwd"));
    let values: Vec<_> = args
        .map(|pattern| {
            rust_vim::fileio::glob_paths(&PathBuf::from(pattern), &cwd)
                .unwrap()
                .iter()
                .map(|path| path.as_os_str().as_bytes().to_vec())
                .collect::<Vec<_>>()
        })
        .collect();
    println!("{}", serde_json::to_string(&values).unwrap());
}
