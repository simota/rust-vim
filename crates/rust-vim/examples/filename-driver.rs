use std::{os::unix::ffi::OsStrExt, path::PathBuf};

fn main() {
    let mut args = std::env::args_os().skip(1);
    let cwd = PathBuf::from(args.next().expect("cwd"));
    let paths: Vec<_> = args
        .map(|path| {
            rust_vim::fileio::absolute_filename(&PathBuf::from(path), &cwd)
                .as_os_str()
                .as_bytes()
                .to_vec()
        })
        .collect();
    println!("{}", serde_json::to_string(&paths).unwrap());
}
